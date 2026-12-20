# Записи 1963001–1964000

[По модулям](README.md) · [Предыдущий том](symbols-1963.md) · [Следующий том](symbols-1965.md)

<a id="sym-1963001"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63435 · function

```
std::tuple<StructureType const &,const void * const &,FenceCreateFlags const &> VULKAN_HPP_NAMESPACE::FenceCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63435–63438

```
63437 Возвращает std::tie( sType, pNext, flags )
```

<a id="sym-1963002"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63442 · prototype

```
auto VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator <=>(FenceCreateInfo const &) const
```

Явное объявление · строки 63442–63442

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963003"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63444 · function

```
bool VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator ==(FenceCreateInfo const & rhs) const
```

AST · строки 63444–63451

```
63446 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
63447   Возвращает this->reflect() == rhs.reflect()
63448   Ветка препроцессора — # else
63449     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags )
```

<a id="sym-1963004"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63453 · function

```
bool VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator !=(FenceCreateInfo const & rhs) const
```

AST · строки 63453–63456

```
63455 Возвращает !operator==( rhs )
```

<a id="sym-1963005"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::FenceGetFdInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63488 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::FenceGetFdInfoKHR(Fence fence_={},ExternalFenceHandleTypeFlagBits handleType_=ExternalFenceHandleTypeFlagBits::eOpaqueFd,const void * pNext_=nullptr)
```

Границы Ctags · строки 63488–63495

```
63494 Пустое тело функции.
```

<a id="sym-1963006"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::FenceGetFdInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63497 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::FenceGetFdInfoKHR(FenceGetFdInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963007"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::FenceGetFdInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63499 · function

```
VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::FenceGetFdInfoKHR(VkFenceGetFdInfoKHR const & rhs)
```

AST · строки 63499–63499

```
63499 Инициализирует — : FenceGetFdInfoKHR( *reinterpret_cast<FenceGetFdInfoKHR const *>( &rhs ) )
63499 Пустое тело функции.
```

<a id="sym-1963008"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63501 · prototype

```
FenceGetFdInfoKHR & VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator =(FenceGetFdInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963009"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63504 · function

```
FenceGetFdInfoKHR & VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator =(VkFenceGetFdInfoKHR const & rhs)
```

Границы Ctags · строки 63504–63508

```
63506 Записывает в *this значение *reinterpret_cast<FenceGetFdInfoKHR const *>( &rhs )
63507 Возвращает *this
```

<a id="sym-1963010"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63511 · function

```
VULKAN_HPP_CONSTEXPR_14 FenceGetFdInfoKHR & VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 63511–63515

```
63513 Записывает в pNext значение pNext_
63514 Возвращает *this
```

<a id="sym-1963011"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63517 · function

```
VULKAN_HPP_CONSTEXPR_14 FenceGetFdInfoKHR && VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 63517–63521

```
63519 Записывает в pNext значение pNext_
63520 Возвращает std::move( *this )
```

<a id="sym-1963012"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::setFence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63523 · function

```
VULKAN_HPP_CONSTEXPR_14 FenceGetFdInfoKHR & VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::setFence(Fence fence_)
```

Границы Ctags · строки 63523–63527

```
63525 Записывает в fence значение fence_
63526 Возвращает *this
```

<a id="sym-1963013"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::setFence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63529 · function

```
VULKAN_HPP_CONSTEXPR_14 FenceGetFdInfoKHR && VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::setFence(Fence fence_)
```

Границы Ctags · строки 63529–63533

```
63531 Записывает в fence значение fence_
63532 Возвращает std::move( *this )
```

<a id="sym-1963014"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63535 · function

```
VULKAN_HPP_CONSTEXPR_14 FenceGetFdInfoKHR & VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::setHandleType(ExternalFenceHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 63535–63539

```
63537 Записывает в handleType значение handleType_
63538 Возвращает *this
```

<a id="sym-1963015"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63541 · function

```
VULKAN_HPP_CONSTEXPR_14 FenceGetFdInfoKHR && VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::setHandleType(ExternalFenceHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 63541–63545

```
63543 Записывает в handleType значение handleType_
63544 Возвращает std::move( *this )
```

<a id="sym-1963016"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator VkFenceGetFdInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63548 · function

```
VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator VkFenceGetFdInfoKHR const&() const
```

Границы Ctags · строки 63548–63551

```
63550 Возвращает *reinterpret_cast<const VkFenceGetFdInfoKHR *>( this )
```

<a id="sym-1963017"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator VkFenceGetFdInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63553 · function

```
VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator VkFenceGetFdInfoKHR&()
```

Границы Ctags · строки 63553–63556

```
63555 Возвращает *reinterpret_cast<VkFenceGetFdInfoKHR *>( this )
```

<a id="sym-1963018"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator VkFenceGetFdInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63558 · function

```
VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator VkFenceGetFdInfoKHR const*() const
```

Границы Ctags · строки 63558–63561

```
63560 Возвращает reinterpret_cast<const VkFenceGetFdInfoKHR *>( this )
```

<a id="sym-1963019"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator VkFenceGetFdInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63563 · function

```
VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator VkFenceGetFdInfoKHR*()
```

Границы Ctags · строки 63563–63566

```
63565 Возвращает reinterpret_cast<VkFenceGetFdInfoKHR *>( this )
```

<a id="sym-1963020"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63569 · function

```
std::tuple<StructureType const &,const void * const &,Fence const &,ExternalFenceHandleTypeFlagBits const &> VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, fence, handleType . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63569–63572

```
63571 Возвращает std::tie( sType, pNext, fence, handleType )
```

<a id="sym-1963021"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63576 · prototype

```
auto VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator <=>(FenceGetFdInfoKHR const &) const
```

Явное объявление · строки 63576–63576

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963022"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63578 · function

```
bool VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator ==(FenceGetFdInfoKHR const & rhs) const
```

AST · строки 63578–63585

```
63580 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
63581   Возвращает this->reflect() == rhs.reflect()
63582   Ветка препроцессора — # else
63583     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( fence == rhs.fence ) && ( handleType == rhs.handleType )
```

<a id="sym-1963023"></a>

## VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63587 · function

```
bool VULKAN_HPP_NAMESPACE::FenceGetFdInfoKHR::operator !=(FenceGetFdInfoKHR const & rhs) const
```

AST · строки 63587–63590

```
63589 Возвращает !operator==( rhs )
```

<a id="sym-1963024"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::FenceGetWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63624 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::FenceGetWin32HandleInfoKHR(Fence fence_={},ExternalFenceHandleTypeFlagBits handleType_=ExternalFenceHandleTypeFlagBits::eOpaqueFd,const void * pNext_=nullptr)
```

Границы Ctags · строки 63624–63631

```
63630 Пустое тело функции.
```

<a id="sym-1963025"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::FenceGetWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63633 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::FenceGetWin32HandleInfoKHR(FenceGetWin32HandleInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963026"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::FenceGetWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63635 · function

```
VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::FenceGetWin32HandleInfoKHR(VkFenceGetWin32HandleInfoKHR const & rhs)
```

AST · строки 63635–63638

```
63636 Инициализирует — : FenceGetWin32HandleInfoKHR( *reinterpret_cast<FenceGetWin32HandleInfoKHR const *>( &rhs ) )
63637 Пустое тело функции.
```

<a id="sym-1963027"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63640 · prototype

```
FenceGetWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator =(FenceGetWin32HandleInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963028"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63643 · function

```
FenceGetWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator =(VkFenceGetWin32HandleInfoKHR const & rhs)
```

Границы Ctags · строки 63643–63647

```
63645 Записывает в *this значение *reinterpret_cast<FenceGetWin32HandleInfoKHR const *>( &rhs )
63646 Возвращает *this
```

<a id="sym-1963029"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63650 · function

```
VULKAN_HPP_CONSTEXPR_14 FenceGetWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 63650–63654

```
63652 Записывает в pNext значение pNext_
63653 Возвращает *this
```

<a id="sym-1963030"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63656 · function

```
VULKAN_HPP_CONSTEXPR_14 FenceGetWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 63656–63660

```
63658 Записывает в pNext значение pNext_
63659 Возвращает std::move( *this )
```

<a id="sym-1963031"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::setFence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63662 · function

```
VULKAN_HPP_CONSTEXPR_14 FenceGetWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::setFence(Fence fence_)
```

Границы Ctags · строки 63662–63666

```
63664 Записывает в fence значение fence_
63665 Возвращает *this
```

<a id="sym-1963032"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::setFence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63668 · function

```
VULKAN_HPP_CONSTEXPR_14 FenceGetWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::setFence(Fence fence_)
```

Границы Ctags · строки 63668–63672

```
63670 Записывает в fence значение fence_
63671 Возвращает std::move( *this )
```

<a id="sym-1963033"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63674 · function

```
VULKAN_HPP_CONSTEXPR_14 FenceGetWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::setHandleType(ExternalFenceHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 63674–63678

```
63676 Записывает в handleType значение handleType_
63677 Возвращает *this
```

<a id="sym-1963034"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63680 · function

```
VULKAN_HPP_CONSTEXPR_14 FenceGetWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::setHandleType(ExternalFenceHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 63680–63684

```
63682 Записывает в handleType значение handleType_
63683 Возвращает std::move( *this )
```

<a id="sym-1963035"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator VkFenceGetWin32HandleInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63687 · function

```
VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator VkFenceGetWin32HandleInfoKHR const&() const
```

Границы Ctags · строки 63687–63690

```
63689 Возвращает *reinterpret_cast<const VkFenceGetWin32HandleInfoKHR *>( this )
```

<a id="sym-1963036"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator VkFenceGetWin32HandleInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63692 · function

```
VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator VkFenceGetWin32HandleInfoKHR&()
```

Границы Ctags · строки 63692–63695

```
63694 Возвращает *reinterpret_cast<VkFenceGetWin32HandleInfoKHR *>( this )
```

<a id="sym-1963037"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator VkFenceGetWin32HandleInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63697 · function

```
VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator VkFenceGetWin32HandleInfoKHR const*() const
```

Границы Ctags · строки 63697–63700

```
63699 Возвращает reinterpret_cast<const VkFenceGetWin32HandleInfoKHR *>( this )
```

<a id="sym-1963038"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator VkFenceGetWin32HandleInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63702 · function

```
VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator VkFenceGetWin32HandleInfoKHR*()
```

Границы Ctags · строки 63702–63705

```
63704 Возвращает reinterpret_cast<VkFenceGetWin32HandleInfoKHR *>( this )
```

<a id="sym-1963039"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63708 · function

```
std::tuple<StructureType const &,const void * const &,Fence const &,ExternalFenceHandleTypeFlagBits const &> VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, fence, handleType . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63708–63711

```
63710 Возвращает std::tie( sType, pNext, fence, handleType )
```

<a id="sym-1963040"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63715 · prototype

```
auto VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator <=>(FenceGetWin32HandleInfoKHR const &) const
```

Явное объявление · строки 63715–63715

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963041"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63717 · function

```
bool VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator ==(FenceGetWin32HandleInfoKHR const & rhs) const
```

AST · строки 63717–63724

```
63719 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
63720   Возвращает this->reflect() == rhs.reflect()
63721   Ветка препроцессора — # else
63722     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( fence == rhs.fence ) && ( handleType == rhs.handleType )
```

<a id="sym-1963042"></a>

## VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63726 · function

```
bool VULKAN_HPP_NAMESPACE::FenceGetWin32HandleInfoKHR::operator !=(FenceGetWin32HandleInfoKHR const & rhs) const
```

AST · строки 63726–63729

```
63728 Возвращает !operator==( rhs )
```

<a id="sym-1963043"></a>

## VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::FilterCubicImageViewImageFormatPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63765 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::FilterCubicImageViewImageFormatPropertiesEXT(Bool32 filterCubic_={},Bool32 filterCubicMinmax_={},void * pNext_=nullptr)
```

AST · строки 63765–63770

```
63766 Инициализирует — : pNext{ pNext_ } , filterCubic{ filterCubic_ } , filterCubicMinmax{ filterCubicMinmax_ }
63769 Пустое тело функции.
```

<a id="sym-1963044"></a>

## VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::FilterCubicImageViewImageFormatPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63772 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::FilterCubicImageViewImageFormatPropertiesEXT(FilterCubicImageViewImageFormatPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963045"></a>

## VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::FilterCubicImageViewImageFormatPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63774 · function

```
VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::FilterCubicImageViewImageFormatPropertiesEXT(VkFilterCubicImageViewImageFormatPropertiesEXT const & rhs)
```

AST · строки 63774–63777

```
63775 Инициализирует — : FilterCubicImageViewImageFormatPropertiesEXT( *reinterpret_cast<FilterCubicImageViewImageFormatPropertiesEXT const *>( &rhs ) )
63776 Пустое тело функции.
```

<a id="sym-1963046"></a>

## VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63779 · prototype

```
FilterCubicImageViewImageFormatPropertiesEXT & VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator =(FilterCubicImageViewImageFormatPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963047"></a>

## VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63782 · function

```
FilterCubicImageViewImageFormatPropertiesEXT & VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator =(VkFilterCubicImageViewImageFormatPropertiesEXT const & rhs)
```

Границы Ctags · строки 63782–63786

```
63784 Записывает в *this значение *reinterpret_cast<FilterCubicImageViewImageFormatPropertiesEXT const *>( &rhs )
63785 Возвращает *this
```

<a id="sym-1963048"></a>

## VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator VkFilterCubicImageViewImageFormatPropertiesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63788 · function

```
VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator VkFilterCubicImageViewImageFormatPropertiesEXT const&() const
```

Границы Ctags · строки 63788–63791

```
63790 Возвращает *reinterpret_cast<const VkFilterCubicImageViewImageFormatPropertiesEXT *>( this )
```

<a id="sym-1963049"></a>

## VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator VkFilterCubicImageViewImageFormatPropertiesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63793 · function

```
VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator VkFilterCubicImageViewImageFormatPropertiesEXT&()
```

Границы Ctags · строки 63793–63796

```
63795 Возвращает *reinterpret_cast<VkFilterCubicImageViewImageFormatPropertiesEXT *>( this )
```

<a id="sym-1963050"></a>

## VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator VkFilterCubicImageViewImageFormatPropertiesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63798 · function

```
VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator VkFilterCubicImageViewImageFormatPropertiesEXT const*() const
```

Границы Ctags · строки 63798–63801

```
63800 Возвращает reinterpret_cast<const VkFilterCubicImageViewImageFormatPropertiesEXT *>( this )
```

<a id="sym-1963051"></a>

## VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator VkFilterCubicImageViewImageFormatPropertiesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63803 · function

```
VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator VkFilterCubicImageViewImageFormatPropertiesEXT*()
```

Границы Ctags · строки 63803–63806

```
63805 Возвращает reinterpret_cast<VkFilterCubicImageViewImageFormatPropertiesEXT *>( this )
```

<a id="sym-1963052"></a>

## VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63809 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, filterCubic, filterCubicMinmax . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63809–63812

```
63811 Возвращает std::tie( sType, pNext, filterCubic, filterCubicMinmax )
```

<a id="sym-1963053"></a>

## VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63816 · prototype

```
auto VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator <=>(FilterCubicImageViewImageFormatPropertiesEXT const &) const
```

Явное объявление · строки 63816–63816

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963054"></a>

## VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63818 · function

```
bool VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator ==(FilterCubicImageViewImageFormatPropertiesEXT const & rhs) const
```

AST · строки 63818–63825

```
63820 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
63821   Возвращает this->reflect() == rhs.reflect()
63822   Ветка препроцессора — # else
63823     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( filterCubic == rhs.filterCubic ) && ( filterCubicMinmax == rhs.filterCubicMinmax )
```

<a id="sym-1963055"></a>

## VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63827 · function

```
bool VULKAN_HPP_NAMESPACE::FilterCubicImageViewImageFormatPropertiesEXT::operator !=(FilterCubicImageViewImageFormatPropertiesEXT const & rhs) const
```

AST · строки 63827–63830

```
63829 Возвращает !operator==( rhs )
```

<a id="sym-1963056"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties::FormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63860 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FormatProperties::FormatProperties(FormatFeatureFlags linearTilingFeatures_={},FormatFeatureFlags optimalTilingFeatures_={},FormatFeatureFlags bufferFeatures_={} )
```

Границы Ctags · строки 63860–63867

```
63866 Пустое тело функции.
```

<a id="sym-1963057"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties::FormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63869 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FormatProperties::FormatProperties(FormatProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963058"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties::FormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63871 · function

```
VULKAN_HPP_NAMESPACE::FormatProperties::FormatProperties(VkFormatProperties const & rhs)
```

AST · строки 63871–63871

```
63871 Инициализирует — : FormatProperties( *reinterpret_cast<FormatProperties const *>( &rhs ) )
63871 Пустое тело функции.
```

<a id="sym-1963059"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63873 · prototype

```
FormatProperties & VULKAN_HPP_NAMESPACE::FormatProperties::operator =(FormatProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963060"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63876 · function

```
FormatProperties & VULKAN_HPP_NAMESPACE::FormatProperties::operator =(VkFormatProperties const & rhs)
```

Границы Ctags · строки 63876–63880

```
63878 Записывает в *this значение *reinterpret_cast<FormatProperties const *>( &rhs )
63879 Возвращает *this
```

<a id="sym-1963061"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties::operator VkFormatProperties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63882 · function

```
VULKAN_HPP_NAMESPACE::FormatProperties::operator VkFormatProperties const&() const
```

Границы Ctags · строки 63882–63885

```
63884 Возвращает *reinterpret_cast<const VkFormatProperties *>( this )
```

<a id="sym-1963062"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties::operator VkFormatProperties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63887 · function

```
VULKAN_HPP_NAMESPACE::FormatProperties::operator VkFormatProperties&()
```

Границы Ctags · строки 63887–63890

```
63889 Возвращает *reinterpret_cast<VkFormatProperties *>( this )
```

<a id="sym-1963063"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties::operator VkFormatProperties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63892 · function

```
VULKAN_HPP_NAMESPACE::FormatProperties::operator VkFormatProperties const*() const
```

Границы Ctags · строки 63892–63895

```
63894 Возвращает reinterpret_cast<const VkFormatProperties *>( this )
```

<a id="sym-1963064"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties::operator VkFormatProperties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63897 · function

```
VULKAN_HPP_NAMESPACE::FormatProperties::operator VkFormatProperties*()
```

Границы Ctags · строки 63897–63900

```
63899 Возвращает reinterpret_cast<VkFormatProperties *>( this )
```

<a id="sym-1963065"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63903 · function

```
std::tuple<FormatFeatureFlags const &,FormatFeatureFlags const &,FormatFeatureFlags const &> VULKAN_HPP_NAMESPACE::FormatProperties::reflect() const
```

Возвращает результат std::tie с аргументами  linearTilingFeatures, optimalTilingFeatures, bufferFeatures . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63903–63906

```
63905 Возвращает std::tie( linearTilingFeatures, optimalTilingFeatures, bufferFeatures )
```

<a id="sym-1963066"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63910 · prototype

```
auto VULKAN_HPP_NAMESPACE::FormatProperties::operator <=>(FormatProperties const &) const
```

Явное объявление · строки 63910–63910

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963067"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63912 · function

```
bool VULKAN_HPP_NAMESPACE::FormatProperties::operator ==(FormatProperties const & rhs) const
```

AST · строки 63912–63920

```
63914 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
63915   Возвращает this->reflect() == rhs.reflect()
63916   Ветка препроцессора — # else
63917     Возвращает ( linearTilingFeatures == rhs.linearTilingFeatures ) && ( optimalTilingFeatures == rhs.optimalTilingFeatures ) && ( bufferFeatures == rhs.bufferFeatures )
```

<a id="sym-1963068"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63922 · function

```
bool VULKAN_HPP_NAMESPACE::FormatProperties::operator !=(FormatProperties const & rhs) const
```

AST · строки 63922–63925

```
63924 Возвращает !operator==( rhs )
```

<a id="sym-1963069"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties2::FormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63951 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FormatProperties2::FormatProperties2(FormatProperties formatProperties_={},void * pNext_=nullptr)
```

Границы Ctags · строки 63951–63955

```
63954 Пустое тело функции.
```

<a id="sym-1963070"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties2::FormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63957 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FormatProperties2::FormatProperties2(FormatProperties2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963071"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties2::FormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63959 · function

```
VULKAN_HPP_NAMESPACE::FormatProperties2::FormatProperties2(VkFormatProperties2 const & rhs)
```

AST · строки 63959–63959

```
63959 Инициализирует — : FormatProperties2( *reinterpret_cast<FormatProperties2 const *>( &rhs ) )
63959 Пустое тело функции.
```

<a id="sym-1963072"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63961 · prototype

```
FormatProperties2 & VULKAN_HPP_NAMESPACE::FormatProperties2::operator =(FormatProperties2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963073"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63964 · function

```
FormatProperties2 & VULKAN_HPP_NAMESPACE::FormatProperties2::operator =(VkFormatProperties2 const & rhs)
```

Границы Ctags · строки 63964–63968

```
63966 Записывает в *this значение *reinterpret_cast<FormatProperties2 const *>( &rhs )
63967 Возвращает *this
```

<a id="sym-1963074"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties2::operator VkFormatProperties2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63970 · function

```
VULKAN_HPP_NAMESPACE::FormatProperties2::operator VkFormatProperties2 const&() const
```

Границы Ctags · строки 63970–63973

```
63972 Возвращает *reinterpret_cast<const VkFormatProperties2 *>( this )
```

<a id="sym-1963075"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties2::operator VkFormatProperties2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63975 · function

```
VULKAN_HPP_NAMESPACE::FormatProperties2::operator VkFormatProperties2&()
```

Границы Ctags · строки 63975–63978

```
63977 Возвращает *reinterpret_cast<VkFormatProperties2 *>( this )
```

<a id="sym-1963076"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties2::operator VkFormatProperties2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63980 · function

```
VULKAN_HPP_NAMESPACE::FormatProperties2::operator VkFormatProperties2 const*() const
```

Границы Ctags · строки 63980–63983

```
63982 Возвращает reinterpret_cast<const VkFormatProperties2 *>( this )
```

<a id="sym-1963077"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties2::operator VkFormatProperties2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63985 · function

```
VULKAN_HPP_NAMESPACE::FormatProperties2::operator VkFormatProperties2*()
```

Границы Ctags · строки 63985–63988

```
63987 Возвращает reinterpret_cast<VkFormatProperties2 *>( this )
```

<a id="sym-1963078"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63991 · function

```
std::tuple<StructureType const &,void * const &,FormatProperties const &> VULKAN_HPP_NAMESPACE::FormatProperties2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, formatProperties . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63991–63994

```
63993 Возвращает std::tie( sType, pNext, formatProperties )
```

<a id="sym-1963079"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63998 · prototype

```
auto VULKAN_HPP_NAMESPACE::FormatProperties2::operator <=>(FormatProperties2 const &) const
```

Явное объявление · строки 63998–63998

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963080"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64000 · function

```
bool VULKAN_HPP_NAMESPACE::FormatProperties2::operator ==(FormatProperties2 const & rhs) const
```

AST · строки 64000–64007

```
64002 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
64003   Возвращает this->reflect() == rhs.reflect()
64004   Ветка препроцессора — # else
64005     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( formatProperties == rhs.formatProperties )
```

<a id="sym-1963081"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64009 · function

```
bool VULKAN_HPP_NAMESPACE::FormatProperties2::operator !=(FormatProperties2 const & rhs) const
```

AST · строки 64009–64012

```
64011 Возвращает !operator==( rhs )
```

<a id="sym-1963082"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties3::FormatProperties3

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64046 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FormatProperties3::FormatProperties3(FormatFeatureFlags2 linearTilingFeatures_={},FormatFeatureFlags2 optimalTilingFeatures_={},FormatFeatureFlags2 bufferFeatures_={},void * pNext_=nullptr)
```

Границы Ctags · строки 64046–64055

```
64054 Пустое тело функции.
```

<a id="sym-1963083"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties3::FormatProperties3

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64057 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FormatProperties3::FormatProperties3(FormatProperties3 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963084"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties3::FormatProperties3

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64059 · function

```
VULKAN_HPP_NAMESPACE::FormatProperties3::FormatProperties3(VkFormatProperties3 const & rhs)
```

AST · строки 64059–64059

```
64059 Инициализирует — : FormatProperties3( *reinterpret_cast<FormatProperties3 const *>( &rhs ) )
64059 Пустое тело функции.
```

<a id="sym-1963085"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties3::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64061 · prototype

```
FormatProperties3 & VULKAN_HPP_NAMESPACE::FormatProperties3::operator =(FormatProperties3 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963086"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties3::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64064 · function

```
FormatProperties3 & VULKAN_HPP_NAMESPACE::FormatProperties3::operator =(VkFormatProperties3 const & rhs)
```

Границы Ctags · строки 64064–64068

```
64066 Записывает в *this значение *reinterpret_cast<FormatProperties3 const *>( &rhs )
64067 Возвращает *this
```

<a id="sym-1963087"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties3::operator VkFormatProperties3 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64070 · function

```
VULKAN_HPP_NAMESPACE::FormatProperties3::operator VkFormatProperties3 const&() const
```

Границы Ctags · строки 64070–64073

```
64072 Возвращает *reinterpret_cast<const VkFormatProperties3 *>( this )
```

<a id="sym-1963088"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties3::operator VkFormatProperties3&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64075 · function

```
VULKAN_HPP_NAMESPACE::FormatProperties3::operator VkFormatProperties3&()
```

Границы Ctags · строки 64075–64078

```
64077 Возвращает *reinterpret_cast<VkFormatProperties3 *>( this )
```

<a id="sym-1963089"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties3::operator VkFormatProperties3 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64080 · function

```
VULKAN_HPP_NAMESPACE::FormatProperties3::operator VkFormatProperties3 const*() const
```

Границы Ctags · строки 64080–64083

```
64082 Возвращает reinterpret_cast<const VkFormatProperties3 *>( this )
```

<a id="sym-1963090"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties3::operator VkFormatProperties3*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64085 · function

```
VULKAN_HPP_NAMESPACE::FormatProperties3::operator VkFormatProperties3*()
```

Границы Ctags · строки 64085–64088

```
64087 Возвращает reinterpret_cast<VkFormatProperties3 *>( this )
```

<a id="sym-1963091"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties3::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64092 · function

```
std::tuple<StructureType const &,void * const &,FormatFeatureFlags2 const &,FormatFeatureFlags2 const &,FormatFeatureFlags2 const &> VULKAN_HPP_NAMESPACE::FormatProperties3::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, linearTilingFeatures, optimalTilingFeatures, bufferFeatures . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64092–64095

```
64094 Возвращает std::tie( sType, pNext, linearTilingFeatures, optimalTilingFeatures, bufferFeatures )
```

<a id="sym-1963092"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties3::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64099 · prototype

```
auto VULKAN_HPP_NAMESPACE::FormatProperties3::operator <=>(FormatProperties3 const &) const
```

Явное объявление · строки 64099–64099

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963093"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties3::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64101 · function

```
bool VULKAN_HPP_NAMESPACE::FormatProperties3::operator ==(FormatProperties3 const & rhs) const
```

AST · строки 64101–64109

```
64103 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
64104   Возвращает this->reflect() == rhs.reflect()
64105   Ветка препроцессора — # else
64106     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( linearTilingFeatures == rhs.linearTilingFeatures ) && ( optimalTilingFeatures == rhs.optimalTilingFeatures ) && ( bufferFeatures == rhs.bufferFeatures )
```

<a id="sym-1963094"></a>

## VULKAN_HPP_NAMESPACE::FormatProperties3::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64111 · function

```
bool VULKAN_HPP_NAMESPACE::FormatProperties3::operator !=(FormatProperties3 const & rhs) const
```

AST · строки 64111–64114

```
64113 Возвращает !operator==( rhs )
```

<a id="sym-1963095"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::FragmentShadingRateAttachmentInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64151 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::FragmentShadingRateAttachmentInfoKHR(const AttachmentReference2 * pFragmentShadingRateAttachment_={},Extent2D shadingRateAttachmentTexelSize_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 64151–64158

```
64157 Пустое тело функции.
```

<a id="sym-1963096"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::FragmentShadingRateAttachmentInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64160 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::FragmentShadingRateAttachmentInfoKHR(FragmentShadingRateAttachmentInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963097"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::FragmentShadingRateAttachmentInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64162 · function

```
VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::FragmentShadingRateAttachmentInfoKHR(VkFragmentShadingRateAttachmentInfoKHR const & rhs)
```

AST · строки 64162–64165

```
64163 Инициализирует — : FragmentShadingRateAttachmentInfoKHR( *reinterpret_cast<FragmentShadingRateAttachmentInfoKHR const *>( &rhs ) )
64164 Пустое тело функции.
```

<a id="sym-1963098"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64167 · prototype

```
FragmentShadingRateAttachmentInfoKHR & VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator =(FragmentShadingRateAttachmentInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963099"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64170 · function

```
FragmentShadingRateAttachmentInfoKHR & VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator =(VkFragmentShadingRateAttachmentInfoKHR const & rhs)
```

Границы Ctags · строки 64170–64174

```
64172 Записывает в *this значение *reinterpret_cast<FragmentShadingRateAttachmentInfoKHR const *>( &rhs )
64173 Возвращает *this
```

<a id="sym-1963100"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64177 · function

```
VULKAN_HPP_CONSTEXPR_14 FragmentShadingRateAttachmentInfoKHR & VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 64177–64181

```
64179 Записывает в pNext значение pNext_
64180 Возвращает *this
```

<a id="sym-1963101"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64183 · function

```
VULKAN_HPP_CONSTEXPR_14 FragmentShadingRateAttachmentInfoKHR && VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 64183–64187

```
64185 Записывает в pNext значение pNext_
64186 Возвращает std::move( *this )
```

<a id="sym-1963102"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::setPFragmentShadingRateAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64190 · function

```
VULKAN_HPP_CONSTEXPR_14 FragmentShadingRateAttachmentInfoKHR & VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::setPFragmentShadingRateAttachment(const AttachmentReference2 * pFragmentShadingRateAttachment_)
```

AST · строки 64190–64195

```
64193 Записывает в pFragmentShadingRateAttachment значение pFragmentShadingRateAttachment_
64194 Возвращает *this
```

<a id="sym-1963103"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::setPFragmentShadingRateAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64198 · function

```
VULKAN_HPP_CONSTEXPR_14 FragmentShadingRateAttachmentInfoKHR && VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::setPFragmentShadingRateAttachment(const AttachmentReference2 * pFragmentShadingRateAttachment_)
```

AST · строки 64198–64203

```
64201 Записывает в pFragmentShadingRateAttachment значение pFragmentShadingRateAttachment_
64202 Возвращает std::move( *this )
```

<a id="sym-1963104"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::setShadingRateAttachmentTexelSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64205 · function

```
VULKAN_HPP_CONSTEXPR_14 FragmentShadingRateAttachmentInfoKHR & VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::setShadingRateAttachmentTexelSize(Extent2D const & shadingRateAttachmentTexelSize_)
```

Границы Ctags · строки 64205–64210

```
64208 Записывает в shadingRateAttachmentTexelSize значение shadingRateAttachmentTexelSize_
64209 Возвращает *this
```

<a id="sym-1963105"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::setShadingRateAttachmentTexelSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64212 · function

```
VULKAN_HPP_CONSTEXPR_14 FragmentShadingRateAttachmentInfoKHR && VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::setShadingRateAttachmentTexelSize(Extent2D const & shadingRateAttachmentTexelSize_)
```

Границы Ctags · строки 64212–64217

```
64215 Записывает в shadingRateAttachmentTexelSize значение shadingRateAttachmentTexelSize_
64216 Возвращает std::move( *this )
```

<a id="sym-1963106"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator VkFragmentShadingRateAttachmentInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64220 · function

```
VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator VkFragmentShadingRateAttachmentInfoKHR const&() const
```

Границы Ctags · строки 64220–64223

```
64222 Возвращает *reinterpret_cast<const VkFragmentShadingRateAttachmentInfoKHR *>( this )
```

<a id="sym-1963107"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator VkFragmentShadingRateAttachmentInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64225 · function

```
VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator VkFragmentShadingRateAttachmentInfoKHR&()
```

Границы Ctags · строки 64225–64228

```
64227 Возвращает *reinterpret_cast<VkFragmentShadingRateAttachmentInfoKHR *>( this )
```

<a id="sym-1963108"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator VkFragmentShadingRateAttachmentInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64230 · function

```
VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator VkFragmentShadingRateAttachmentInfoKHR const*() const
```

Границы Ctags · строки 64230–64233

```
64232 Возвращает reinterpret_cast<const VkFragmentShadingRateAttachmentInfoKHR *>( this )
```

<a id="sym-1963109"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator VkFragmentShadingRateAttachmentInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64235 · function

```
VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator VkFragmentShadingRateAttachmentInfoKHR*()
```

Границы Ctags · строки 64235–64238

```
64237 Возвращает reinterpret_cast<VkFragmentShadingRateAttachmentInfoKHR *>( this )
```

<a id="sym-1963110"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64241 · function

```
std::tuple<StructureType const &,const void * const &,const AttachmentReference2 * const &,Extent2D const &> VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pFragmentShadingRateAttachment, shadingRateAttachmentTexelSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64241–64244

```
64243 Возвращает std::tie( sType, pNext, pFragmentShadingRateAttachment, shadingRateAttachmentTexelSize )
```

<a id="sym-1963111"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64248 · prototype

```
auto VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator <=>(FragmentShadingRateAttachmentInfoKHR const &) const
```

Явное объявление · строки 64248–64248

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963112"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64250 · function

```
bool VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator ==(FragmentShadingRateAttachmentInfoKHR const & rhs) const
```

AST · строки 64250–64258

```
64252 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
64253   Возвращает this->reflect() == rhs.reflect()
64254   Ветка препроцессора — # else
64255     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pFragmentShadingRateAttachment == rhs.pFragmentShadingRateAttachment ) && ( shadingRateAttachmentTexelSize == rhs.shadingRateAttachmentTexelSize )
```

<a id="sym-1963113"></a>

## VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64260 · function

```
bool VULKAN_HPP_NAMESPACE::FragmentShadingRateAttachmentInfoKHR::operator !=(FragmentShadingRateAttachmentInfoKHR const & rhs) const
```

AST · строки 64260–64263

```
64262 Возвращает !operator==( rhs )
```

<a id="sym-1963114"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::FrameBoundaryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64296 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::FrameBoundaryEXT(FrameBoundaryFlagsEXT flags_={},uint64_t frameID_={},uint32_t imageCount_={},const Image * pImages_={},uint32_t bufferCount_={},const Buffer * pBuffers_={},uint64_t tagName_={},size_t tagSize_={},const void * pTag_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 64296–64317

```
64316 Пустое тело функции.
```

<a id="sym-1963115"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::FrameBoundaryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64319 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::FrameBoundaryEXT(FrameBoundaryEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963116"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::FrameBoundaryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64321 · function

```
VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::FrameBoundaryEXT(VkFrameBoundaryEXT const & rhs)
```

AST · строки 64321–64321

```
64321 Инициализирует — : FrameBoundaryEXT( *reinterpret_cast<FrameBoundaryEXT const *>( &rhs ) )
64321 Пустое тело функции.
```

<a id="sym-1963117"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::FrameBoundaryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64325 · function

```
VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::FrameBoundaryEXT(FrameBoundaryFlagsEXT flags_,uint64_t frameID_,ArrayProxyNoTemporaries<const Image> const & images_,ArrayProxyNoTemporaries<const Buffer> const & buffers_={},uint64_t tagName_={},ArrayProxyNoTemporaries<const T> const & tag_={},const void * pNext_=nullptr)
```

AST · строки 64325–64343

```
64332 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , frameID( frameID_ ) , imageCount( static_cast<uint32_t>( images_.size() ) ) , pImages( images_.data() ) , bufferCount( static_cast<uint32_t>( buffers_.size() ) ) , pBuffers( buffers_.data() ) , tagName( tagName_ ) , tagSize( tag_.size() * sizeof( T ) ) , pTag( tag_.data() )
64342 Пустое тело функции.
```

<a id="sym-1963118"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64346 · prototype

```
FrameBoundaryEXT & VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator =(FrameBoundaryEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963119"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64349 · function

```
FrameBoundaryEXT & VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator =(VkFrameBoundaryEXT const & rhs)
```

Границы Ctags · строки 64349–64353

```
64351 Записывает в *this значение *reinterpret_cast<FrameBoundaryEXT const *>( &rhs )
64352 Возвращает *this
```

<a id="sym-1963120"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64356 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT & VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 64356–64360

```
64358 Записывает в pNext значение pNext_
64359 Возвращает *this
```

<a id="sym-1963121"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64362 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT && VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 64362–64366

```
64364 Записывает в pNext значение pNext_
64365 Возвращает std::move( *this )
```

<a id="sym-1963122"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64368 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT & VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setFlags(FrameBoundaryFlagsEXT flags_)
```

Границы Ctags · строки 64368–64372

```
64370 Записывает в flags значение flags_
64371 Возвращает *this
```

<a id="sym-1963123"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64374 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT && VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setFlags(FrameBoundaryFlagsEXT flags_)
```

Границы Ctags · строки 64374–64378

```
64376 Записывает в flags значение flags_
64377 Возвращает std::move( *this )
```

<a id="sym-1963124"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setFrameID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64380 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT & VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setFrameID(uint64_t frameID_)
```

Границы Ctags · строки 64380–64384

```
64382 Записывает в frameID значение frameID_
64383 Возвращает *this
```

<a id="sym-1963125"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setFrameID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64386 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT && VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setFrameID(uint64_t frameID_)
```

Границы Ctags · строки 64386–64390

```
64388 Записывает в frameID значение frameID_
64389 Возвращает std::move( *this )
```

<a id="sym-1963126"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setImageCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64392 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT & VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setImageCount(uint32_t imageCount_)
```

Границы Ctags · строки 64392–64396

```
64394 Записывает в imageCount значение imageCount_
64395 Возвращает *this
```

<a id="sym-1963127"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setImageCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64398 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT && VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setImageCount(uint32_t imageCount_)
```

Границы Ctags · строки 64398–64402

```
64400 Записывает в imageCount значение imageCount_
64401 Возвращает std::move( *this )
```

<a id="sym-1963128"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setPImages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64404 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT & VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setPImages(const Image * pImages_)
```

Границы Ctags · строки 64404–64408

```
64406 Записывает в pImages значение pImages_
64407 Возвращает *this
```

<a id="sym-1963129"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setPImages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64410 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT && VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setPImages(const Image * pImages_)
```

Границы Ctags · строки 64410–64414

```
64412 Записывает в pImages значение pImages_
64413 Возвращает std::move( *this )
```

<a id="sym-1963130"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setImages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64417 · function

```
FrameBoundaryEXT & VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setImages(ArrayProxyNoTemporaries<const Image> const & images_)
```

Границы Ctags · строки 64417–64422

```
64419 Записывает в imageCount значение static_cast<uint32_t>( images_.size() )
64420 Записывает в pImages значение images_.data()
64421 Возвращает *this
```

<a id="sym-1963131"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setBufferCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64425 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT & VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setBufferCount(uint32_t bufferCount_)
```

Границы Ctags · строки 64425–64429

```
64427 Записывает в bufferCount значение bufferCount_
64428 Возвращает *this
```

<a id="sym-1963132"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setBufferCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64431 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT && VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setBufferCount(uint32_t bufferCount_)
```

Границы Ctags · строки 64431–64435

```
64433 Записывает в bufferCount значение bufferCount_
64434 Возвращает std::move( *this )
```

<a id="sym-1963133"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setPBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64437 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT & VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setPBuffers(const Buffer * pBuffers_)
```

Границы Ctags · строки 64437–64441

```
64439 Записывает в pBuffers значение pBuffers_
64440 Возвращает *this
```

<a id="sym-1963134"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setPBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64443 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT && VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setPBuffers(const Buffer * pBuffers_)
```

Границы Ctags · строки 64443–64447

```
64445 Записывает в pBuffers значение pBuffers_
64446 Возвращает std::move( *this )
```

<a id="sym-1963135"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64450 · function

```
FrameBoundaryEXT & VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setBuffers(ArrayProxyNoTemporaries<const Buffer> const & buffers_)
```

Границы Ctags · строки 64450–64455

```
64452 Записывает в bufferCount значение static_cast<uint32_t>( buffers_.size() )
64453 Записывает в pBuffers значение buffers_.data()
64454 Возвращает *this
```

<a id="sym-1963136"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setTagName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64458 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT & VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setTagName(uint64_t tagName_)
```

Границы Ctags · строки 64458–64462

```
64460 Записывает в tagName значение tagName_
64461 Возвращает *this
```

<a id="sym-1963137"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setTagName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64464 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT && VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setTagName(uint64_t tagName_)
```

Границы Ctags · строки 64464–64468

```
64466 Записывает в tagName значение tagName_
64467 Возвращает std::move( *this )
```

<a id="sym-1963138"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setTagSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64470 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT & VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setTagSize(size_t tagSize_)
```

Границы Ctags · строки 64470–64474

```
64472 Записывает в tagSize значение tagSize_
64473 Возвращает *this
```

<a id="sym-1963139"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setTagSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64476 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT && VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setTagSize(size_t tagSize_)
```

Границы Ctags · строки 64476–64480

```
64478 Записывает в tagSize значение tagSize_
64479 Возвращает std::move( *this )
```

<a id="sym-1963140"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setPTag

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64482 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT & VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setPTag(const void * pTag_)
```

Границы Ctags · строки 64482–64486

```
64484 Записывает в pTag значение pTag_
64485 Возвращает *this
```

<a id="sym-1963141"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setPTag

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64488 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryEXT && VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setPTag(const void * pTag_)
```

Границы Ctags · строки 64488–64492

```
64490 Записывает в pTag значение pTag_
64491 Возвращает std::move( *this )
```

<a id="sym-1963142"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setTag

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64496 · function

```
FrameBoundaryEXT & VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::setTag(ArrayProxyNoTemporaries<const T> const & tag_)
```

Границы Ctags · строки 64496–64501

```
64498 Записывает в tagSize значение tag_.size() * sizeof( T )
64499 Записывает в pTag значение tag_.data()
64500 Возвращает *this
```

<a id="sym-1963143"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator VkFrameBoundaryEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64505 · function

```
VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator VkFrameBoundaryEXT const&() const
```

Границы Ctags · строки 64505–64508

```
64507 Возвращает *reinterpret_cast<const VkFrameBoundaryEXT *>( this )
```

<a id="sym-1963144"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator VkFrameBoundaryEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64510 · function

```
VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator VkFrameBoundaryEXT&()
```

Границы Ctags · строки 64510–64513

```
64512 Возвращает *reinterpret_cast<VkFrameBoundaryEXT *>( this )
```

<a id="sym-1963145"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator VkFrameBoundaryEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64515 · function

```
VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator VkFrameBoundaryEXT const*() const
```

Границы Ctags · строки 64515–64518

```
64517 Возвращает reinterpret_cast<const VkFrameBoundaryEXT *>( this )
```

<a id="sym-1963146"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator VkFrameBoundaryEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64520 · function

```
VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator VkFrameBoundaryEXT*()
```

Границы Ctags · строки 64520–64523

```
64522 Возвращает reinterpret_cast<VkFrameBoundaryEXT *>( this )
```

<a id="sym-1963147"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64537 · function

```
VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, frameID, imageCount, pImages, bufferCount, pBuffers, tagName, tagSize, pTag . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64537–64540

```
64539 Возвращает std::tie( sType, pNext, flags, frameID, imageCount, pImages, bufferCount, pBuffers, tagName, tagSize, pTag )
```

<a id="sym-1963148"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64544 · prototype

```
auto VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator <=>(FrameBoundaryEXT const &) const
```

Явное объявление · строки 64544–64544

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963149"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64546 · function

```
bool VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator ==(FrameBoundaryEXT const & rhs) const
```

AST · строки 64546–64555

```
64548 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
64549   Возвращает this->reflect() == rhs.reflect()
64550   Ветка препроцессора — # else
64551     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( frameID == rhs.frameID ) && ( imageCount == rhs.imageCount ) && ( pImages == rhs.pImages ) && ( bufferCount == rhs.bufferCount ) && ( pBuffers == rhs.pBuffers ) && ( tagName == rhs.tagName ) && ( tagSize == rhs.tagSize ) && ( pTag == rhs.pTag )
```

<a id="sym-1963150"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64557 · function

```
bool VULKAN_HPP_NAMESPACE::FrameBoundaryEXT::operator !=(FrameBoundaryEXT const & rhs) const
```

AST · строки 64557–64560

```
64559 Возвращает !operator==( rhs )
```

<a id="sym-1963151"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::FrameBoundaryTensorsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64601 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::FrameBoundaryTensorsARM(uint32_t tensorCount_={},const TensorARM * pTensors_={},const void * pNext_=nullptr)
```

AST · строки 64601–64606

```
64602 Инициализирует — : pNext{ pNext_ } , tensorCount{ tensorCount_ } , pTensors{ pTensors_ }
64605 Пустое тело функции.
```

<a id="sym-1963152"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::FrameBoundaryTensorsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64608 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::FrameBoundaryTensorsARM(FrameBoundaryTensorsARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963153"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::FrameBoundaryTensorsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64610 · function

```
VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::FrameBoundaryTensorsARM(VkFrameBoundaryTensorsARM const & rhs)
```

AST · строки 64610–64613

```
64611 Инициализирует — : FrameBoundaryTensorsARM( *reinterpret_cast<FrameBoundaryTensorsARM const *>( &rhs ) )
64612 Пустое тело функции.
```

<a id="sym-1963154"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::FrameBoundaryTensorsARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64616 · function

```
VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::FrameBoundaryTensorsARM(ArrayProxyNoTemporaries<const TensorARM> const & tensors_,const void * pNext_=nullptr)
```

AST · строки 64616–64619

```
64617 Инициализирует — : pNext( pNext_ ), tensorCount( static_cast<uint32_t>( tensors_.size() ) ), pTensors( tensors_.data() )
64618 Пустое тело функции.
```

<a id="sym-1963155"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64622 · prototype

```
FrameBoundaryTensorsARM & VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator =(FrameBoundaryTensorsARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963156"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64625 · function

```
FrameBoundaryTensorsARM & VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator =(VkFrameBoundaryTensorsARM const & rhs)
```

Границы Ctags · строки 64625–64629

```
64627 Записывает в *this значение *reinterpret_cast<FrameBoundaryTensorsARM const *>( &rhs )
64628 Возвращает *this
```

<a id="sym-1963157"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64632 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryTensorsARM & VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 64632–64636

```
64634 Записывает в pNext значение pNext_
64635 Возвращает *this
```

<a id="sym-1963158"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64638 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryTensorsARM && VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 64638–64642

```
64640 Записывает в pNext значение pNext_
64641 Возвращает std::move( *this )
```

<a id="sym-1963159"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::setTensorCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64644 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryTensorsARM & VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::setTensorCount(uint32_t tensorCount_)
```

Границы Ctags · строки 64644–64648

```
64646 Записывает в tensorCount значение tensorCount_
64647 Возвращает *this
```

<a id="sym-1963160"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::setTensorCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64650 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryTensorsARM && VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::setTensorCount(uint32_t tensorCount_)
```

Границы Ctags · строки 64650–64654

```
64652 Записывает в tensorCount значение tensorCount_
64653 Возвращает std::move( *this )
```

<a id="sym-1963161"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::setPTensors

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64656 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryTensorsARM & VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::setPTensors(const TensorARM * pTensors_)
```

Границы Ctags · строки 64656–64660

```
64658 Записывает в pTensors значение pTensors_
64659 Возвращает *this
```

<a id="sym-1963162"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::setPTensors

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64662 · function

```
VULKAN_HPP_CONSTEXPR_14 FrameBoundaryTensorsARM && VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::setPTensors(const TensorARM * pTensors_)
```

Границы Ctags · строки 64662–64666

```
64664 Записывает в pTensors значение pTensors_
64665 Возвращает std::move( *this )
```

<a id="sym-1963163"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::setTensors

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64669 · function

```
FrameBoundaryTensorsARM & VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::setTensors(ArrayProxyNoTemporaries<const TensorARM> const & tensors_)
```

Границы Ctags · строки 64669–64674

```
64671 Записывает в tensorCount значение static_cast<uint32_t>( tensors_.size() )
64672 Записывает в pTensors значение tensors_.data()
64673 Возвращает *this
```

<a id="sym-1963164"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator VkFrameBoundaryTensorsARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64678 · function

```
VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator VkFrameBoundaryTensorsARM const&() const
```

Границы Ctags · строки 64678–64681

```
64680 Возвращает *reinterpret_cast<const VkFrameBoundaryTensorsARM *>( this )
```

<a id="sym-1963165"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator VkFrameBoundaryTensorsARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64683 · function

```
VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator VkFrameBoundaryTensorsARM&()
```

Границы Ctags · строки 64683–64686

```
64685 Возвращает *reinterpret_cast<VkFrameBoundaryTensorsARM *>( this )
```

<a id="sym-1963166"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator VkFrameBoundaryTensorsARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64688 · function

```
VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator VkFrameBoundaryTensorsARM const*() const
```

Границы Ctags · строки 64688–64691

```
64690 Возвращает reinterpret_cast<const VkFrameBoundaryTensorsARM *>( this )
```

<a id="sym-1963167"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator VkFrameBoundaryTensorsARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64693 · function

```
VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator VkFrameBoundaryTensorsARM*()
```

Границы Ctags · строки 64693–64696

```
64695 Возвращает reinterpret_cast<VkFrameBoundaryTensorsARM *>( this )
```

<a id="sym-1963168"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64699 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const TensorARM * const &> VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, tensorCount, pTensors . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64699–64702

```
64701 Возвращает std::tie( sType, pNext, tensorCount, pTensors )
```

<a id="sym-1963169"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64706 · prototype

```
auto VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator <=>(FrameBoundaryTensorsARM const &) const
```

Явное объявление · строки 64706–64706

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963170"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64708 · function

```
bool VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator ==(FrameBoundaryTensorsARM const & rhs) const
```

AST · строки 64708–64715

```
64710 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
64711   Возвращает this->reflect() == rhs.reflect()
64712   Ветка препроцессора — # else
64713     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( tensorCount == rhs.tensorCount ) && ( pTensors == rhs.pTensors )
```

<a id="sym-1963171"></a>

## VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64717 · function

```
bool VULKAN_HPP_NAMESPACE::FrameBoundaryTensorsARM::operator !=(FrameBoundaryTensorsARM const & rhs) const
```

AST · строки 64717–64720

```
64719 Возвращает !operator==( rhs )
```

<a id="sym-1963172"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::FramebufferAttachmentImageInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64754 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::FramebufferAttachmentImageInfo(ImageCreateFlags flags_={},ImageUsageFlags usage_={},uint32_t width_={},uint32_t height_={},uint32_t layerCount_={},uint32_t viewFormatCount_={},const Format * pViewFormats_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 64754–64771

```
64770 Пустое тело функции.
```

<a id="sym-1963173"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::FramebufferAttachmentImageInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64773 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::FramebufferAttachmentImageInfo(FramebufferAttachmentImageInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963174"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::FramebufferAttachmentImageInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64775 · function

```
VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::FramebufferAttachmentImageInfo(VkFramebufferAttachmentImageInfo const & rhs)
```

AST · строки 64775–64778

```
64776 Инициализирует — : FramebufferAttachmentImageInfo( *reinterpret_cast<FramebufferAttachmentImageInfo const *>( &rhs ) )
64777 Пустое тело функции.
```

<a id="sym-1963175"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::FramebufferAttachmentImageInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64781 · function

```
VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::FramebufferAttachmentImageInfo(ImageCreateFlags flags_,ImageUsageFlags usage_,uint32_t width_,uint32_t height_,uint32_t layerCount_,ArrayProxyNoTemporaries<const Format> const & viewFormats_,const void * pNext_=nullptr)
```

AST · строки 64781–64797

```
64788 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , usage( usage_ ) , width( width_ ) , height( height_ ) , layerCount( layerCount_ ) , viewFormatCount( static_cast<uint32_t>( viewFormats_.size() ) ) , pViewFormats( viewFormats_.data() )
64796 Пустое тело функции.
```

<a id="sym-1963176"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64800 · prototype

```
FramebufferAttachmentImageInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator =(FramebufferAttachmentImageInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963177"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64803 · function

```
FramebufferAttachmentImageInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator =(VkFramebufferAttachmentImageInfo const & rhs)
```

Границы Ctags · строки 64803–64807

```
64805 Записывает в *this значение *reinterpret_cast<FramebufferAttachmentImageInfo const *>( &rhs )
64806 Возвращает *this
```

<a id="sym-1963178"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64810 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentImageInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 64810–64814

```
64812 Записывает в pNext значение pNext_
64813 Возвращает *this
```

<a id="sym-1963179"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64816 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentImageInfo && VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 64816–64820

```
64818 Записывает в pNext значение pNext_
64819 Возвращает std::move( *this )
```

<a id="sym-1963180"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64822 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentImageInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setFlags(ImageCreateFlags flags_)
```

Границы Ctags · строки 64822–64826

```
64824 Записывает в flags значение flags_
64825 Возвращает *this
```

<a id="sym-1963181"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64828 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentImageInfo && VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setFlags(ImageCreateFlags flags_)
```

Границы Ctags · строки 64828–64832

```
64830 Записывает в flags значение flags_
64831 Возвращает std::move( *this )
```

<a id="sym-1963182"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setUsage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64834 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentImageInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setUsage(ImageUsageFlags usage_)
```

Границы Ctags · строки 64834–64838

```
64836 Записывает в usage значение usage_
64837 Возвращает *this
```

<a id="sym-1963183"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setUsage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64840 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentImageInfo && VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setUsage(ImageUsageFlags usage_)
```

Границы Ctags · строки 64840–64844

```
64842 Записывает в usage значение usage_
64843 Возвращает std::move( *this )
```

<a id="sym-1963184"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64846 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentImageInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setWidth(uint32_t width_)
```

Границы Ctags · строки 64846–64850

```
64848 Записывает в width значение width_
64849 Возвращает *this
```

<a id="sym-1963185"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64852 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentImageInfo && VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setWidth(uint32_t width_)
```

Границы Ctags · строки 64852–64856

```
64854 Записывает в width значение width_
64855 Возвращает std::move( *this )
```

<a id="sym-1963186"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64858 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentImageInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setHeight(uint32_t height_)
```

Границы Ctags · строки 64858–64862

```
64860 Записывает в height значение height_
64861 Возвращает *this
```

<a id="sym-1963187"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64864 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentImageInfo && VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setHeight(uint32_t height_)
```

Границы Ctags · строки 64864–64868

```
64866 Записывает в height значение height_
64867 Возвращает std::move( *this )
```

<a id="sym-1963188"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setLayerCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64870 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentImageInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setLayerCount(uint32_t layerCount_)
```

Границы Ctags · строки 64870–64874

```
64872 Записывает в layerCount значение layerCount_
64873 Возвращает *this
```

<a id="sym-1963189"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setLayerCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64876 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentImageInfo && VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setLayerCount(uint32_t layerCount_)
```

Границы Ctags · строки 64876–64880

```
64878 Записывает в layerCount значение layerCount_
64879 Возвращает std::move( *this )
```

<a id="sym-1963190"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setViewFormatCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64882 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentImageInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setViewFormatCount(uint32_t viewFormatCount_)
```

Границы Ctags · строки 64882–64886

```
64884 Записывает в viewFormatCount значение viewFormatCount_
64885 Возвращает *this
```

<a id="sym-1963191"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setViewFormatCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64888 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentImageInfo && VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setViewFormatCount(uint32_t viewFormatCount_)
```

Границы Ctags · строки 64888–64892

```
64890 Записывает в viewFormatCount значение viewFormatCount_
64891 Возвращает std::move( *this )
```

<a id="sym-1963192"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setPViewFormats

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64894 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentImageInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setPViewFormats(const Format * pViewFormats_)
```

Границы Ctags · строки 64894–64898

```
64896 Записывает в pViewFormats значение pViewFormats_
64897 Возвращает *this
```

<a id="sym-1963193"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setPViewFormats

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64900 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentImageInfo && VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setPViewFormats(const Format * pViewFormats_)
```

Границы Ctags · строки 64900–64904

```
64902 Записывает в pViewFormats значение pViewFormats_
64903 Возвращает std::move( *this )
```

<a id="sym-1963194"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setViewFormats

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64907 · function

```
FramebufferAttachmentImageInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::setViewFormats(ArrayProxyNoTemporaries<const Format> const & viewFormats_)
```

Границы Ctags · строки 64907–64912

```
64909 Записывает в viewFormatCount значение static_cast<uint32_t>( viewFormats_.size() )
64910 Записывает в pViewFormats значение viewFormats_.data()
64911 Возвращает *this
```

<a id="sym-1963195"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator VkFramebufferAttachmentImageInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64916 · function

```
VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator VkFramebufferAttachmentImageInfo const&() const
```

Границы Ctags · строки 64916–64919

```
64918 Возвращает *reinterpret_cast<const VkFramebufferAttachmentImageInfo *>( this )
```

<a id="sym-1963196"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator VkFramebufferAttachmentImageInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64921 · function

```
VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator VkFramebufferAttachmentImageInfo&()
```

Границы Ctags · строки 64921–64924

```
64923 Возвращает *reinterpret_cast<VkFramebufferAttachmentImageInfo *>( this )
```

<a id="sym-1963197"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator VkFramebufferAttachmentImageInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64926 · function

```
VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator VkFramebufferAttachmentImageInfo const*() const
```

Границы Ctags · строки 64926–64929

```
64928 Возвращает reinterpret_cast<const VkFramebufferAttachmentImageInfo *>( this )
```

<a id="sym-1963198"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator VkFramebufferAttachmentImageInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64931 · function

```
VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator VkFramebufferAttachmentImageInfo*()
```

Границы Ctags · строки 64931–64934

```
64933 Возвращает reinterpret_cast<VkFramebufferAttachmentImageInfo *>( this )
```

<a id="sym-1963199"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64946 · function

```
VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, usage, width, height, layerCount, viewFormatCount, pViewFormats . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64946–64949

```
64948 Возвращает std::tie( sType, pNext, flags, usage, width, height, layerCount, viewFormatCount, pViewFormats )
```

<a id="sym-1963200"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64953 · prototype

```
auto VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator <=>(FramebufferAttachmentImageInfo const &) const
```

Явное объявление · строки 64953–64953

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963201"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64955 · function

```
bool VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator ==(FramebufferAttachmentImageInfo const & rhs) const
```

AST · строки 64955–64963

```
64957 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
64958   Возвращает this->reflect() == rhs.reflect()
64959   Ветка препроцессора — # else
64960     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( usage == rhs.usage ) && ( width == rhs.width ) && ( height == rhs.height ) && ( layerCount == rhs.layerCount ) && ( viewFormatCount == rhs.viewFormatCount ) && ( pViewFormats == rhs.pViewFormats )
```

<a id="sym-1963202"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 64965 · function

```
bool VULKAN_HPP_NAMESPACE::FramebufferAttachmentImageInfo::operator !=(FramebufferAttachmentImageInfo const & rhs) const
```

AST · строки 64965–64968

```
64967 Возвращает !operator==( rhs )
```

<a id="sym-1963203"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::FramebufferAttachmentsCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65009 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::FramebufferAttachmentsCreateInfo(uint32_t attachmentImageInfoCount_={},const FramebufferAttachmentImageInfo * pAttachmentImageInfos_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 65009–65016

```
65015 Пустое тело функции.
```

<a id="sym-1963204"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::FramebufferAttachmentsCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65018 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::FramebufferAttachmentsCreateInfo(FramebufferAttachmentsCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963205"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::FramebufferAttachmentsCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65020 · function

```
VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::FramebufferAttachmentsCreateInfo(VkFramebufferAttachmentsCreateInfo const & rhs)
```

AST · строки 65020–65023

```
65021 Инициализирует — : FramebufferAttachmentsCreateInfo( *reinterpret_cast<FramebufferAttachmentsCreateInfo const *>( &rhs ) )
65022 Пустое тело функции.
```

<a id="sym-1963206"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::FramebufferAttachmentsCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65026 · function

```
VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::FramebufferAttachmentsCreateInfo(ArrayProxyNoTemporaries<const FramebufferAttachmentImageInfo> const & attachmentImageInfos_,const void * pNext_=nullptr)
```

AST · строки 65026–65032

```
65028 Инициализирует — : pNext( pNext_ ) , attachmentImageInfoCount( static_cast<uint32_t>( attachmentImageInfos_.size() ) ) , pAttachmentImageInfos( attachmentImageInfos_.data() )
65031 Пустое тело функции.
```

<a id="sym-1963207"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65035 · prototype

```
FramebufferAttachmentsCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator =(FramebufferAttachmentsCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963208"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65038 · function

```
FramebufferAttachmentsCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator =(VkFramebufferAttachmentsCreateInfo const & rhs)
```

Границы Ctags · строки 65038–65042

```
65040 Записывает в *this значение *reinterpret_cast<FramebufferAttachmentsCreateInfo const *>( &rhs )
65041 Возвращает *this
```

<a id="sym-1963209"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65045 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentsCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 65045–65049

```
65047 Записывает в pNext значение pNext_
65048 Возвращает *this
```

<a id="sym-1963210"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65051 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentsCreateInfo && VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 65051–65055

```
65053 Записывает в pNext значение pNext_
65054 Возвращает std::move( *this )
```

<a id="sym-1963211"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::setAttachmentImageInfoCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65057 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentsCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::setAttachmentImageInfoCount(uint32_t attachmentImageInfoCount_)
```

Границы Ctags · строки 65057–65061

```
65059 Записывает в attachmentImageInfoCount значение attachmentImageInfoCount_
65060 Возвращает *this
```

<a id="sym-1963212"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::setAttachmentImageInfoCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65063 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentsCreateInfo && VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::setAttachmentImageInfoCount(uint32_t attachmentImageInfoCount_)
```

Границы Ctags · строки 65063–65067

```
65065 Записывает в attachmentImageInfoCount значение attachmentImageInfoCount_
65066 Возвращает std::move( *this )
```

<a id="sym-1963213"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::setPAttachmentImageInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65069 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentsCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::setPAttachmentImageInfos(const FramebufferAttachmentImageInfo * pAttachmentImageInfos_)
```

Границы Ctags · строки 65069–65074

```
65072 Записывает в pAttachmentImageInfos значение pAttachmentImageInfos_
65073 Возвращает *this
```

<a id="sym-1963214"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::setPAttachmentImageInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65076 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferAttachmentsCreateInfo && VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::setPAttachmentImageInfos(const FramebufferAttachmentImageInfo * pAttachmentImageInfos_)
```

Границы Ctags · строки 65076–65081

```
65079 Записывает в pAttachmentImageInfos значение pAttachmentImageInfos_
65080 Возвращает std::move( *this )
```

<a id="sym-1963215"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::setAttachmentImageInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65085 · function

```
FramebufferAttachmentsCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::setAttachmentImageInfos(ArrayProxyNoTemporaries<const FramebufferAttachmentImageInfo> const & attachmentImageInfos_)
```

AST · строки 65085–65090

```
65087 Записывает в attachmentImageInfoCount значение static_cast<uint32_t>( attachmentImageInfos_.size() )
65088 Записывает в pAttachmentImageInfos значение attachmentImageInfos_.data()
65089 Возвращает *this
```

<a id="sym-1963216"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator VkFramebufferAttachmentsCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65094 · function

```
VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator VkFramebufferAttachmentsCreateInfo const&() const
```

Границы Ctags · строки 65094–65097

```
65096 Возвращает *reinterpret_cast<const VkFramebufferAttachmentsCreateInfo *>( this )
```

<a id="sym-1963217"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator VkFramebufferAttachmentsCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65099 · function

```
VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator VkFramebufferAttachmentsCreateInfo&()
```

Границы Ctags · строки 65099–65102

```
65101 Возвращает *reinterpret_cast<VkFramebufferAttachmentsCreateInfo *>( this )
```

<a id="sym-1963218"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator VkFramebufferAttachmentsCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65104 · function

```
VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator VkFramebufferAttachmentsCreateInfo const*() const
```

Границы Ctags · строки 65104–65107

```
65106 Возвращает reinterpret_cast<const VkFramebufferAttachmentsCreateInfo *>( this )
```

<a id="sym-1963219"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator VkFramebufferAttachmentsCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65109 · function

```
VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator VkFramebufferAttachmentsCreateInfo*()
```

Границы Ctags · строки 65109–65112

```
65111 Возвращает reinterpret_cast<VkFramebufferAttachmentsCreateInfo *>( this )
```

<a id="sym-1963220"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65116 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const FramebufferAttachmentImageInfo * const &> VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, attachmentImageInfoCount, pAttachmentImageInfos . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65116–65119

```
65118 Возвращает std::tie( sType, pNext, attachmentImageInfoCount, pAttachmentImageInfos )
```

<a id="sym-1963221"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65123 · prototype

```
auto VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator <=>(FramebufferAttachmentsCreateInfo const &) const
```

Явное объявление · строки 65123–65123

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963222"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65125 · function

```
bool VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator ==(FramebufferAttachmentsCreateInfo const & rhs) const
```

AST · строки 65125–65133

```
65127 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
65128   Возвращает this->reflect() == rhs.reflect()
65129   Ветка препроцессора — # else
65130     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( attachmentImageInfoCount == rhs.attachmentImageInfoCount ) && ( pAttachmentImageInfos == rhs.pAttachmentImageInfos )
```

<a id="sym-1963223"></a>

## VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65135 · function

```
bool VULKAN_HPP_NAMESPACE::FramebufferAttachmentsCreateInfo::operator !=(FramebufferAttachmentsCreateInfo const & rhs) const
```

AST · строки 65135–65138

```
65137 Возвращает !operator==( rhs )
```

<a id="sym-1963224"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::FramebufferCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65173 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::FramebufferCreateInfo(FramebufferCreateFlags flags_={},RenderPass renderPass_={},uint32_t attachmentCount_={},const ImageView * pAttachments_={},uint32_t width_={},uint32_t height_={},uint32_t layers_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 65173–65190

```
65189 Пустое тело функции.
```

<a id="sym-1963225"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::FramebufferCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65192 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::FramebufferCreateInfo(FramebufferCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963226"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::FramebufferCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65194 · function

```
VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::FramebufferCreateInfo(VkFramebufferCreateInfo const & rhs)
```

AST · строки 65194–65197

```
65195 Инициализирует — : FramebufferCreateInfo( *reinterpret_cast<FramebufferCreateInfo const *>( &rhs ) )
65196 Пустое тело функции.
```

<a id="sym-1963227"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::FramebufferCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65200 · function

```
VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::FramebufferCreateInfo(FramebufferCreateFlags flags_,RenderPass renderPass_,ArrayProxyNoTemporaries<const ImageView> const & attachments_,uint32_t width_={},uint32_t height_={},uint32_t layers_={},const void * pNext_=nullptr)
```

AST · строки 65200–65216

```
65207 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , renderPass( renderPass_ ) , attachmentCount( static_cast<uint32_t>( attachments_.size() ) ) , pAttachments( attachments_.data() ) , width( width_ ) , height( height_ ) , layers( layers_ )
65215 Пустое тело функции.
```

<a id="sym-1963228"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65219 · prototype

```
FramebufferCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator =(FramebufferCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963229"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65222 · function

```
FramebufferCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator =(VkFramebufferCreateInfo const & rhs)
```

Границы Ctags · строки 65222–65226

```
65224 Записывает в *this значение *reinterpret_cast<FramebufferCreateInfo const *>( &rhs )
65225 Возвращает *this
```

<a id="sym-1963230"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65229 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 65229–65233

```
65231 Записывает в pNext значение pNext_
65232 Возвращает *this
```

<a id="sym-1963231"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65235 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferCreateInfo && VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 65235–65239

```
65237 Записывает в pNext значение pNext_
65238 Возвращает std::move( *this )
```

<a id="sym-1963232"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65241 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setFlags(FramebufferCreateFlags flags_)
```

Границы Ctags · строки 65241–65245

```
65243 Записывает в flags значение flags_
65244 Возвращает *this
```

<a id="sym-1963233"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65247 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferCreateInfo && VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setFlags(FramebufferCreateFlags flags_)
```

Границы Ctags · строки 65247–65251

```
65249 Записывает в flags значение flags_
65250 Возвращает std::move( *this )
```

<a id="sym-1963234"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65253 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setRenderPass(RenderPass renderPass_)
```

Границы Ctags · строки 65253–65257

```
65255 Записывает в renderPass значение renderPass_
65256 Возвращает *this
```

<a id="sym-1963235"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65259 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferCreateInfo && VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setRenderPass(RenderPass renderPass_)
```

Границы Ctags · строки 65259–65263

```
65261 Записывает в renderPass значение renderPass_
65262 Возвращает std::move( *this )
```

<a id="sym-1963236"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65265 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setAttachmentCount(uint32_t attachmentCount_)
```

Границы Ctags · строки 65265–65269

```
65267 Записывает в attachmentCount значение attachmentCount_
65268 Возвращает *this
```

<a id="sym-1963237"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65271 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferCreateInfo && VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setAttachmentCount(uint32_t attachmentCount_)
```

Границы Ctags · строки 65271–65275

```
65273 Записывает в attachmentCount значение attachmentCount_
65274 Возвращает std::move( *this )
```

<a id="sym-1963238"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setPAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65277 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setPAttachments(const ImageView * pAttachments_)
```

Границы Ctags · строки 65277–65281

```
65279 Записывает в pAttachments значение pAttachments_
65280 Возвращает *this
```

<a id="sym-1963239"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setPAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65283 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferCreateInfo && VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setPAttachments(const ImageView * pAttachments_)
```

Границы Ctags · строки 65283–65287

```
65285 Записывает в pAttachments значение pAttachments_
65286 Возвращает std::move( *this )
```

<a id="sym-1963240"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65290 · function

```
FramebufferCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setAttachments(ArrayProxyNoTemporaries<const ImageView> const & attachments_)
```

Границы Ctags · строки 65290–65295

```
65292 Записывает в attachmentCount значение static_cast<uint32_t>( attachments_.size() )
65293 Записывает в pAttachments значение attachments_.data()
65294 Возвращает *this
```

<a id="sym-1963241"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65298 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setWidth(uint32_t width_)
```

Границы Ctags · строки 65298–65302

```
65300 Записывает в width значение width_
65301 Возвращает *this
```

<a id="sym-1963242"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65304 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferCreateInfo && VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setWidth(uint32_t width_)
```

Границы Ctags · строки 65304–65308

```
65306 Записывает в width значение width_
65307 Возвращает std::move( *this )
```

<a id="sym-1963243"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65310 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setHeight(uint32_t height_)
```

Границы Ctags · строки 65310–65314

```
65312 Записывает в height значение height_
65313 Возвращает *this
```

<a id="sym-1963244"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65316 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferCreateInfo && VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setHeight(uint32_t height_)
```

Границы Ctags · строки 65316–65320

```
65318 Записывает в height значение height_
65319 Возвращает std::move( *this )
```

<a id="sym-1963245"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setLayers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65322 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferCreateInfo & VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setLayers(uint32_t layers_)
```

Границы Ctags · строки 65322–65326

```
65324 Записывает в layers значение layers_
65325 Возвращает *this
```

<a id="sym-1963246"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setLayers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65328 · function

```
VULKAN_HPP_CONSTEXPR_14 FramebufferCreateInfo && VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::setLayers(uint32_t layers_)
```

Границы Ctags · строки 65328–65332

```
65330 Записывает в layers значение layers_
65331 Возвращает std::move( *this )
```

<a id="sym-1963247"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator VkFramebufferCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65335 · function

```
VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator VkFramebufferCreateInfo const&() const
```

Границы Ctags · строки 65335–65338

```
65337 Возвращает *reinterpret_cast<const VkFramebufferCreateInfo *>( this )
```

<a id="sym-1963248"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator VkFramebufferCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65340 · function

```
VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator VkFramebufferCreateInfo&()
```

Границы Ctags · строки 65340–65343

```
65342 Возвращает *reinterpret_cast<VkFramebufferCreateInfo *>( this )
```

<a id="sym-1963249"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator VkFramebufferCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65345 · function

```
VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator VkFramebufferCreateInfo const*() const
```

Границы Ctags · строки 65345–65348

```
65347 Возвращает reinterpret_cast<const VkFramebufferCreateInfo *>( this )
```

<a id="sym-1963250"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator VkFramebufferCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65350 · function

```
VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator VkFramebufferCreateInfo*()
```

Границы Ctags · строки 65350–65353

```
65352 Возвращает reinterpret_cast<VkFramebufferCreateInfo *>( this )
```

<a id="sym-1963251"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65365 · function

```
VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, renderPass, attachmentCount, pAttachments, width, height, layers . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65365–65368

```
65367 Возвращает std::tie( sType, pNext, flags, renderPass, attachmentCount, pAttachments, width, height, layers )
```

<a id="sym-1963252"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65372 · prototype

```
auto VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator <=>(FramebufferCreateInfo const &) const
```

Явное объявление · строки 65372–65372

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963253"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65374 · function

```
bool VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator ==(FramebufferCreateInfo const & rhs) const
```

AST · строки 65374–65383

```
65376 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
65377   Возвращает this->reflect() == rhs.reflect()
65378   Ветка препроцессора — # else
65379     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( renderPass == rhs.renderPass ) && ( attachmentCount == rhs.attachmentCount ) && ( pAttachments == rhs.pAttachments ) && ( width == rhs.width ) && ( height == rhs.height ) && ( layers == rhs.layers )
```

<a id="sym-1963254"></a>

## VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65385 · function

```
bool VULKAN_HPP_NAMESPACE::FramebufferCreateInfo::operator !=(FramebufferCreateInfo const & rhs) const
```

AST · строки 65385–65388

```
65387 Возвращает !operator==( rhs )
```

<a id="sym-1963255"></a>

## VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::FramebufferMixedSamplesCombinationNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65427 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::FramebufferMixedSamplesCombinationNV(CoverageReductionModeNV coverageReductionMode_=CoverageReductionModeNV::eMerge,SampleCountFlagBits rasterizationSamples_=SampleCountFlagBits::e1,SampleCountFlags depthStencilSamples_={},SampleCountFlags colorSamples_={},void * pNext_=nullptr)
```

Границы Ctags · строки 65427–65438

```
65437 Пустое тело функции.
```

<a id="sym-1963256"></a>

## VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::FramebufferMixedSamplesCombinationNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65440 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::FramebufferMixedSamplesCombinationNV(FramebufferMixedSamplesCombinationNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963257"></a>

## VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::FramebufferMixedSamplesCombinationNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65442 · function

```
VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::FramebufferMixedSamplesCombinationNV(VkFramebufferMixedSamplesCombinationNV const & rhs)
```

AST · строки 65442–65445

```
65443 Инициализирует — : FramebufferMixedSamplesCombinationNV( *reinterpret_cast<FramebufferMixedSamplesCombinationNV const *>( &rhs ) )
65444 Пустое тело функции.
```

<a id="sym-1963258"></a>

## VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65447 · prototype

```
FramebufferMixedSamplesCombinationNV & VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator =(FramebufferMixedSamplesCombinationNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963259"></a>

## VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65450 · function

```
FramebufferMixedSamplesCombinationNV & VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator =(VkFramebufferMixedSamplesCombinationNV const & rhs)
```

Границы Ctags · строки 65450–65454

```
65452 Записывает в *this значение *reinterpret_cast<FramebufferMixedSamplesCombinationNV const *>( &rhs )
65453 Возвращает *this
```

<a id="sym-1963260"></a>

## VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator VkFramebufferMixedSamplesCombinationNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65456 · function

```
VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator VkFramebufferMixedSamplesCombinationNV const&() const
```

Границы Ctags · строки 65456–65459

```
65458 Возвращает *reinterpret_cast<const VkFramebufferMixedSamplesCombinationNV *>( this )
```

<a id="sym-1963261"></a>

## VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator VkFramebufferMixedSamplesCombinationNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65461 · function

```
VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator VkFramebufferMixedSamplesCombinationNV&()
```

Границы Ctags · строки 65461–65464

```
65463 Возвращает *reinterpret_cast<VkFramebufferMixedSamplesCombinationNV *>( this )
```

<a id="sym-1963262"></a>

## VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator VkFramebufferMixedSamplesCombinationNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65466 · function

```
VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator VkFramebufferMixedSamplesCombinationNV const*() const
```

Границы Ctags · строки 65466–65469

```
65468 Возвращает reinterpret_cast<const VkFramebufferMixedSamplesCombinationNV *>( this )
```

<a id="sym-1963263"></a>

## VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator VkFramebufferMixedSamplesCombinationNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65471 · function

```
VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator VkFramebufferMixedSamplesCombinationNV*()
```

Границы Ctags · строки 65471–65474

```
65473 Возвращает reinterpret_cast<VkFramebufferMixedSamplesCombinationNV *>( this )
```

<a id="sym-1963264"></a>

## VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65483 · function

```
std::tuple<StructureType const &,void * const &,CoverageReductionModeNV const &,SampleCountFlagBits const &,SampleCountFlags const &,SampleCountFlags const &> VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, coverageReductionMode, rasterizationSamples, depthStencilSamples, colorSamples . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65483–65486

```
65485 Возвращает std::tie( sType, pNext, coverageReductionMode, rasterizationSamples, depthStencilSamples, colorSamples )
```

<a id="sym-1963265"></a>

## VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65490 · prototype

```
auto VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator <=>(FramebufferMixedSamplesCombinationNV const &) const
```

Явное объявление · строки 65490–65490

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963266"></a>

## VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65492 · function

```
bool VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator ==(FramebufferMixedSamplesCombinationNV const & rhs) const
```

AST · строки 65492–65500

```
65494 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
65495   Возвращает this->reflect() == rhs.reflect()
65496   Ветка препроцессора — # else
65497     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( coverageReductionMode == rhs.coverageReductionMode ) && ( rasterizationSamples == rhs.rasterizationSamples ) && ( depthStencilSamples == rhs.depthStencilSamples ) && ( colorSamples == rhs.colorSamples )
```

<a id="sym-1963267"></a>

## VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65502 · function

```
bool VULKAN_HPP_NAMESPACE::FramebufferMixedSamplesCombinationNV::operator !=(FramebufferMixedSamplesCombinationNV const & rhs) const
```

AST · строки 65502–65505

```
65504 Возвращает !operator==( rhs )
```

<a id="sym-1963268"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::GeneratedCommandsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65540 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::GeneratedCommandsInfoEXT(ShaderStageFlags shaderStages_={},IndirectExecutionSetEXT indirectExecutionSet_={},IndirectCommandsLayoutEXT indirectCommandsLayout_={},DeviceAddress indirectAddress_={},DeviceSize indirectAddressSize_={},DeviceAddress preprocessAddress_={},DeviceSize preprocessSize_={},uint32_t maxSequenceCount_={},DeviceAddress sequenceCountAddress_={},uint32_t maxDrawCount_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 65540–65563

```
65562 Пустое тело функции.
```

<a id="sym-1963269"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::GeneratedCommandsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65565 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::GeneratedCommandsInfoEXT(GeneratedCommandsInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963270"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::GeneratedCommandsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65567 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::GeneratedCommandsInfoEXT(VkGeneratedCommandsInfoEXT const & rhs)
```

AST · строки 65567–65570

```
65568 Инициализирует — : GeneratedCommandsInfoEXT( *reinterpret_cast<GeneratedCommandsInfoEXT const *>( &rhs ) )
65569 Пустое тело функции.
```

<a id="sym-1963271"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65572 · prototype

```
GeneratedCommandsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator =(GeneratedCommandsInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963272"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65575 · function

```
GeneratedCommandsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator =(VkGeneratedCommandsInfoEXT const & rhs)
```

Границы Ctags · строки 65575–65579

```
65577 Записывает в *this значение *reinterpret_cast<GeneratedCommandsInfoEXT const *>( &rhs )
65578 Возвращает *this
```

<a id="sym-1963273"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65582 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 65582–65586

```
65584 Записывает в pNext значение pNext_
65585 Возвращает *this
```

<a id="sym-1963274"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65588 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 65588–65592

```
65590 Записывает в pNext значение pNext_
65591 Возвращает std::move( *this )
```

<a id="sym-1963275"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setShaderStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65594 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setShaderStages(ShaderStageFlags shaderStages_)
```

Границы Ctags · строки 65594–65598

```
65596 Записывает в shaderStages значение shaderStages_
65597 Возвращает *this
```

<a id="sym-1963276"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setShaderStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65600 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setShaderStages(ShaderStageFlags shaderStages_)
```

Границы Ctags · строки 65600–65604

```
65602 Записывает в shaderStages значение shaderStages_
65603 Возвращает std::move( *this )
```

<a id="sym-1963277"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setIndirectExecutionSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65606 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setIndirectExecutionSet(IndirectExecutionSetEXT indirectExecutionSet_)
```

Границы Ctags · строки 65606–65610

```
65608 Записывает в indirectExecutionSet значение indirectExecutionSet_
65609 Возвращает *this
```

<a id="sym-1963278"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setIndirectExecutionSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65612 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setIndirectExecutionSet(IndirectExecutionSetEXT indirectExecutionSet_)
```

Границы Ctags · строки 65612–65616

```
65614 Записывает в indirectExecutionSet значение indirectExecutionSet_
65615 Возвращает std::move( *this )
```

<a id="sym-1963279"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setIndirectCommandsLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65618 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setIndirectCommandsLayout(IndirectCommandsLayoutEXT indirectCommandsLayout_)
```

Границы Ctags · строки 65618–65622

```
65620 Записывает в indirectCommandsLayout значение indirectCommandsLayout_
65621 Возвращает *this
```

<a id="sym-1963280"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setIndirectCommandsLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65624 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setIndirectCommandsLayout(IndirectCommandsLayoutEXT indirectCommandsLayout_)
```

Границы Ctags · строки 65624–65628

```
65626 Записывает в indirectCommandsLayout значение indirectCommandsLayout_
65627 Возвращает std::move( *this )
```

<a id="sym-1963281"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setIndirectAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65630 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setIndirectAddress(DeviceAddress indirectAddress_)
```

Границы Ctags · строки 65630–65634

```
65632 Записывает в indirectAddress значение indirectAddress_
65633 Возвращает *this
```

<a id="sym-1963282"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setIndirectAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65636 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setIndirectAddress(DeviceAddress indirectAddress_)
```

Границы Ctags · строки 65636–65640

```
65638 Записывает в indirectAddress значение indirectAddress_
65639 Возвращает std::move( *this )
```

<a id="sym-1963283"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setIndirectAddressSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65642 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setIndirectAddressSize(DeviceSize indirectAddressSize_)
```

Границы Ctags · строки 65642–65646

```
65644 Записывает в indirectAddressSize значение indirectAddressSize_
65645 Возвращает *this
```

<a id="sym-1963284"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setIndirectAddressSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65648 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setIndirectAddressSize(DeviceSize indirectAddressSize_)
```

Границы Ctags · строки 65648–65652

```
65650 Записывает в indirectAddressSize значение indirectAddressSize_
65651 Возвращает std::move( *this )
```

<a id="sym-1963285"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setPreprocessAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65654 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setPreprocessAddress(DeviceAddress preprocessAddress_)
```

Границы Ctags · строки 65654–65658

```
65656 Записывает в preprocessAddress значение preprocessAddress_
65657 Возвращает *this
```

<a id="sym-1963286"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setPreprocessAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65660 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setPreprocessAddress(DeviceAddress preprocessAddress_)
```

Границы Ctags · строки 65660–65664

```
65662 Записывает в preprocessAddress значение preprocessAddress_
65663 Возвращает std::move( *this )
```

<a id="sym-1963287"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setPreprocessSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65666 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setPreprocessSize(DeviceSize preprocessSize_)
```

Границы Ctags · строки 65666–65670

```
65668 Записывает в preprocessSize значение preprocessSize_
65669 Возвращает *this
```

<a id="sym-1963288"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setPreprocessSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65672 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setPreprocessSize(DeviceSize preprocessSize_)
```

Границы Ctags · строки 65672–65676

```
65674 Записывает в preprocessSize значение preprocessSize_
65675 Возвращает std::move( *this )
```

<a id="sym-1963289"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setMaxSequenceCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65678 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setMaxSequenceCount(uint32_t maxSequenceCount_)
```

Границы Ctags · строки 65678–65682

```
65680 Записывает в maxSequenceCount значение maxSequenceCount_
65681 Возвращает *this
```

<a id="sym-1963290"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setMaxSequenceCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65684 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setMaxSequenceCount(uint32_t maxSequenceCount_)
```

Границы Ctags · строки 65684–65688

```
65686 Записывает в maxSequenceCount значение maxSequenceCount_
65687 Возвращает std::move( *this )
```

<a id="sym-1963291"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setSequenceCountAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65690 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setSequenceCountAddress(DeviceAddress sequenceCountAddress_)
```

Границы Ctags · строки 65690–65694

```
65692 Записывает в sequenceCountAddress значение sequenceCountAddress_
65693 Возвращает *this
```

<a id="sym-1963292"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setSequenceCountAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65696 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setSequenceCountAddress(DeviceAddress sequenceCountAddress_)
```

Границы Ctags · строки 65696–65700

```
65698 Записывает в sequenceCountAddress значение sequenceCountAddress_
65699 Возвращает std::move( *this )
```

<a id="sym-1963293"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setMaxDrawCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65702 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setMaxDrawCount(uint32_t maxDrawCount_)
```

Границы Ctags · строки 65702–65706

```
65704 Записывает в maxDrawCount значение maxDrawCount_
65705 Возвращает *this
```

<a id="sym-1963294"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setMaxDrawCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65708 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::setMaxDrawCount(uint32_t maxDrawCount_)
```

Границы Ctags · строки 65708–65712

```
65710 Записывает в maxDrawCount значение maxDrawCount_
65711 Возвращает std::move( *this )
```

<a id="sym-1963295"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator VkGeneratedCommandsInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65715 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator VkGeneratedCommandsInfoEXT const&() const
```

Границы Ctags · строки 65715–65718

```
65717 Возвращает *reinterpret_cast<const VkGeneratedCommandsInfoEXT *>( this )
```

<a id="sym-1963296"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator VkGeneratedCommandsInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65720 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator VkGeneratedCommandsInfoEXT&()
```

Границы Ctags · строки 65720–65723

```
65722 Возвращает *reinterpret_cast<VkGeneratedCommandsInfoEXT *>( this )
```

<a id="sym-1963297"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator VkGeneratedCommandsInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65725 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator VkGeneratedCommandsInfoEXT const*() const
```

Границы Ctags · строки 65725–65728

```
65727 Возвращает reinterpret_cast<const VkGeneratedCommandsInfoEXT *>( this )
```

<a id="sym-1963298"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator VkGeneratedCommandsInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65730 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator VkGeneratedCommandsInfoEXT*()
```

Границы Ctags · строки 65730–65733

```
65732 Возвращает reinterpret_cast<VkGeneratedCommandsInfoEXT *>( this )
```

<a id="sym-1963299"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65748 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, shaderStages, indirectExecutionSet, indirectCommandsLayout, indirectAddress, indirectAddressSize, preprocessAddress, preprocessSize, maxSequenceCount, sequenceCountAddress, maxDrawCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65748–65762

```
65750 Возвращает std::tie( sType, pNext, shaderStages, indirectExecutionSet, indirectCommandsLayout, indirectAddress, indirectAddressSize, preprocessAddress, preprocessSize, maxSequenceCount, sequenceCountAddress, maxDrawCount )
```

<a id="sym-1963300"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65766 · prototype

```
auto VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator <=>(GeneratedCommandsInfoEXT const &) const
```

Явное объявление · строки 65766–65766

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963301"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65768 · function

```
bool VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator ==(GeneratedCommandsInfoEXT const & rhs) const
```

AST · строки 65768–65778

```
65770 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
65771   Возвращает this->reflect() == rhs.reflect()
65772   Ветка препроцессора — # else
65773     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( shaderStages == rhs.shaderStages ) && ( indirectExecutionSet == rhs.indirectExecutionSet ) && ( indirectCommandsLayout == rhs.indirectCommandsLayout ) && ( indirectAddress == rhs.indirectAddress ) && ( indirectAddressSize == rhs.indirectAddressSize ) && ( preprocessAddress == rhs.preprocessAddress ) && ( preprocessSize == rhs.preprocessSize ) && ( maxSequenceCount == rhs.maxSequenceCount ) && ( sequenceCountAddress == rhs.sequenceCountAddress ) && ( maxDrawCount == rhs.maxDrawCount )
```

<a id="sym-1963302"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65780 · function

```
bool VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoEXT::operator !=(GeneratedCommandsInfoEXT const & rhs) const
```

AST · строки 65780–65783

```
65782 Возвращает !operator==( rhs )
```

<a id="sym-1963303"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::IndirectCommandsStreamNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65821 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::IndirectCommandsStreamNV(Buffer buffer_={},DeviceSize offset_={} )
```

Границы Ctags · строки 65821–65825

```
65824 Пустое тело функции.
```

<a id="sym-1963304"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::IndirectCommandsStreamNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65827 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::IndirectCommandsStreamNV(IndirectCommandsStreamNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963305"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::IndirectCommandsStreamNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65829 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::IndirectCommandsStreamNV(VkIndirectCommandsStreamNV const & rhs)
```

AST · строки 65829–65832

```
65830 Инициализирует — : IndirectCommandsStreamNV( *reinterpret_cast<IndirectCommandsStreamNV const *>( &rhs ) )
65831 Пустое тело функции.
```

<a id="sym-1963306"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65834 · prototype

```
IndirectCommandsStreamNV & VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator =(IndirectCommandsStreamNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963307"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65837 · function

```
IndirectCommandsStreamNV & VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator =(VkIndirectCommandsStreamNV const & rhs)
```

Границы Ctags · строки 65837–65841

```
65839 Записывает в *this значение *reinterpret_cast<IndirectCommandsStreamNV const *>( &rhs )
65840 Возвращает *this
```

<a id="sym-1963308"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65844 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsStreamNV & VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 65844–65848

```
65846 Записывает в buffer значение buffer_
65847 Возвращает *this
```

<a id="sym-1963309"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65850 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsStreamNV && VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 65850–65854

```
65852 Записывает в buffer значение buffer_
65853 Возвращает std::move( *this )
```

<a id="sym-1963310"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65856 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsStreamNV & VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 65856–65860

```
65858 Записывает в offset значение offset_
65859 Возвращает *this
```

<a id="sym-1963311"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65862 · function

```
VULKAN_HPP_CONSTEXPR_14 IndirectCommandsStreamNV && VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 65862–65866

```
65864 Записывает в offset значение offset_
65865 Возвращает std::move( *this )
```

<a id="sym-1963312"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator VkIndirectCommandsStreamNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65869 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator VkIndirectCommandsStreamNV const&() const
```

Границы Ctags · строки 65869–65872

```
65871 Возвращает *reinterpret_cast<const VkIndirectCommandsStreamNV *>( this )
```

<a id="sym-1963313"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator VkIndirectCommandsStreamNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65874 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator VkIndirectCommandsStreamNV&()
```

Границы Ctags · строки 65874–65877

```
65876 Возвращает *reinterpret_cast<VkIndirectCommandsStreamNV *>( this )
```

<a id="sym-1963314"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator VkIndirectCommandsStreamNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65879 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator VkIndirectCommandsStreamNV const*() const
```

Границы Ctags · строки 65879–65882

```
65881 Возвращает reinterpret_cast<const VkIndirectCommandsStreamNV *>( this )
```

<a id="sym-1963315"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator VkIndirectCommandsStreamNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65884 · function

```
VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator VkIndirectCommandsStreamNV*()
```

Границы Ctags · строки 65884–65887

```
65886 Возвращает reinterpret_cast<VkIndirectCommandsStreamNV *>( this )
```

<a id="sym-1963316"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65890 · function

```
std::tuple<Buffer const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::reflect() const
```

Возвращает результат std::tie с аргументами  buffer, offset . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 65890–65893

```
65892 Возвращает std::tie( buffer, offset )
```

<a id="sym-1963317"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65897 · prototype

```
auto VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator <=>(IndirectCommandsStreamNV const &) const
```

Явное объявление · строки 65897–65897

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963318"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65899 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator ==(IndirectCommandsStreamNV const & rhs) const
```

AST · строки 65899–65906

```
65901 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
65902   Возвращает this->reflect() == rhs.reflect()
65903   Ветка препроцессора — # else
65904     Возвращает ( buffer == rhs.buffer ) && ( offset == rhs.offset )
```

<a id="sym-1963319"></a>

## VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65908 · function

```
bool VULKAN_HPP_NAMESPACE::IndirectCommandsStreamNV::operator !=(IndirectCommandsStreamNV const & rhs) const
```

AST · строки 65908–65911

```
65910 Возвращает !operator==( rhs )
```

<a id="sym-1963320"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::GeneratedCommandsInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65936 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::GeneratedCommandsInfoNV(PipelineBindPoint pipelineBindPoint_=PipelineBindPoint::eGraphics,Pipeline pipeline_={},IndirectCommandsLayoutNV indirectCommandsLayout_={},uint32_t streamCount_={},const IndirectCommandsStreamNV * pStreams_={},uint32_t sequencesCount_={},Buffer preprocessBuffer_={},DeviceSize preprocessOffset_={},DeviceSize preprocessSize_={},Buffer sequencesCountBuffer_={},DeviceSize sequencesCountOffset_={},Buffer sequencesIndexBuffer_={},DeviceSize sequencesIndexOffset_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 65936–65965

```
65964 Пустое тело функции.
```

<a id="sym-1963321"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::GeneratedCommandsInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65967 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::GeneratedCommandsInfoNV(GeneratedCommandsInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963322"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::GeneratedCommandsInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65969 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::GeneratedCommandsInfoNV(VkGeneratedCommandsInfoNV const & rhs)
```

AST · строки 65969–65972

```
65970 Инициализирует — : GeneratedCommandsInfoNV( *reinterpret_cast<GeneratedCommandsInfoNV const *>( &rhs ) )
65971 Пустое тело функции.
```

<a id="sym-1963323"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::GeneratedCommandsInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 65975 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::GeneratedCommandsInfoNV(PipelineBindPoint pipelineBindPoint_,Pipeline pipeline_,IndirectCommandsLayoutNV indirectCommandsLayout_,ArrayProxyNoTemporaries<const IndirectCommandsStreamNV> const & streams_,uint32_t sequencesCount_={},Buffer preprocessBuffer_={},DeviceSize preprocessOffset_={},DeviceSize preprocessSize_={},Buffer sequencesCountBuffer_={},DeviceSize sequencesCountOffset_={},Buffer sequencesIndexBuffer_={},DeviceSize sequencesIndexOffset_={},const void * pNext_=nullptr)
```

AST · строки 65975–66003

```
65988 Инициализирует — : pNext( pNext_ ) , pipelineBindPoint( pipelineBindPoint_ ) , pipeline( pipeline_ ) , indirectCommandsLayout( indirectCommandsLayout_ ) , streamCount( static_cast<uint32_t>( streams_.size() ) ) , pStreams( streams_.data() ) , sequencesCount( sequencesCount_ ) , preprocessBuffer( preprocessBuffer_ ) , preprocessOffset( preprocessOffset_ ) , preprocessSize( preprocessSize_ ) , sequencesCountBuffer( sequencesCountBuffer_ ) , sequencesCountOffset( sequencesCountOffset_ ) , sequencesIndexBuffer( sequencesIndexBuffer_ ) , sequencesIndexOffset( sequencesIndexOffset_ )
66002 Пустое тело функции.
```

<a id="sym-1963324"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66006 · prototype

```
GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator =(GeneratedCommandsInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963325"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66009 · function

```
GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator =(VkGeneratedCommandsInfoNV const & rhs)
```

Границы Ctags · строки 66009–66013

```
66011 Записывает в *this значение *reinterpret_cast<GeneratedCommandsInfoNV const *>( &rhs )
66012 Возвращает *this
```

<a id="sym-1963326"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66016 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 66016–66020

```
66018 Записывает в pNext значение pNext_
66019 Возвращает *this
```

<a id="sym-1963327"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66022 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 66022–66026

```
66024 Записывает в pNext значение pNext_
66025 Возвращает std::move( *this )
```

<a id="sym-1963328"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPipelineBindPoint

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66028 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPipelineBindPoint(PipelineBindPoint pipelineBindPoint_)
```

Границы Ctags · строки 66028–66032

```
66030 Записывает в pipelineBindPoint значение pipelineBindPoint_
66031 Возвращает *this
```

<a id="sym-1963329"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPipelineBindPoint

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66034 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPipelineBindPoint(PipelineBindPoint pipelineBindPoint_)
```

Границы Ctags · строки 66034–66038

```
66036 Записывает в pipelineBindPoint значение pipelineBindPoint_
66037 Возвращает std::move( *this )
```

<a id="sym-1963330"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66040 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPipeline(Pipeline pipeline_)
```

Границы Ctags · строки 66040–66044

```
66042 Записывает в pipeline значение pipeline_
66043 Возвращает *this
```

<a id="sym-1963331"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66046 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPipeline(Pipeline pipeline_)
```

Границы Ctags · строки 66046–66050

```
66048 Записывает в pipeline значение pipeline_
66049 Возвращает std::move( *this )
```

<a id="sym-1963332"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setIndirectCommandsLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66052 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setIndirectCommandsLayout(IndirectCommandsLayoutNV indirectCommandsLayout_)
```

Границы Ctags · строки 66052–66056

```
66054 Записывает в indirectCommandsLayout значение indirectCommandsLayout_
66055 Возвращает *this
```

<a id="sym-1963333"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setIndirectCommandsLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66058 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setIndirectCommandsLayout(IndirectCommandsLayoutNV indirectCommandsLayout_)
```

Границы Ctags · строки 66058–66062

```
66060 Записывает в indirectCommandsLayout значение indirectCommandsLayout_
66061 Возвращает std::move( *this )
```

<a id="sym-1963334"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setStreamCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66064 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setStreamCount(uint32_t streamCount_)
```

Границы Ctags · строки 66064–66068

```
66066 Записывает в streamCount значение streamCount_
66067 Возвращает *this
```

<a id="sym-1963335"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setStreamCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66070 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setStreamCount(uint32_t streamCount_)
```

Границы Ctags · строки 66070–66074

```
66072 Записывает в streamCount значение streamCount_
66073 Возвращает std::move( *this )
```

<a id="sym-1963336"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPStreams

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66076 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPStreams(const IndirectCommandsStreamNV * pStreams_)
```

Границы Ctags · строки 66076–66080

```
66078 Записывает в pStreams значение pStreams_
66079 Возвращает *this
```

<a id="sym-1963337"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPStreams

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66082 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPStreams(const IndirectCommandsStreamNV * pStreams_)
```

Границы Ctags · строки 66082–66086

```
66084 Записывает в pStreams значение pStreams_
66085 Возвращает std::move( *this )
```

<a id="sym-1963338"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setStreams

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66089 · function

```
GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setStreams(ArrayProxyNoTemporaries<const IndirectCommandsStreamNV> const & streams_)
```

Границы Ctags · строки 66089–66094

```
66091 Записывает в streamCount значение static_cast<uint32_t>( streams_.size() )
66092 Записывает в pStreams значение streams_.data()
66093 Возвращает *this
```

<a id="sym-1963339"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66097 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesCount(uint32_t sequencesCount_)
```

Границы Ctags · строки 66097–66101

```
66099 Записывает в sequencesCount значение sequencesCount_
66100 Возвращает *this
```

<a id="sym-1963340"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66103 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesCount(uint32_t sequencesCount_)
```

Границы Ctags · строки 66103–66107

```
66105 Записывает в sequencesCount значение sequencesCount_
66106 Возвращает std::move( *this )
```

<a id="sym-1963341"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPreprocessBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66109 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPreprocessBuffer(Buffer preprocessBuffer_)
```

Границы Ctags · строки 66109–66113

```
66111 Записывает в preprocessBuffer значение preprocessBuffer_
66112 Возвращает *this
```

<a id="sym-1963342"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPreprocessBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66115 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPreprocessBuffer(Buffer preprocessBuffer_)
```

Границы Ctags · строки 66115–66119

```
66117 Записывает в preprocessBuffer значение preprocessBuffer_
66118 Возвращает std::move( *this )
```

<a id="sym-1963343"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPreprocessOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66121 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPreprocessOffset(DeviceSize preprocessOffset_)
```

Границы Ctags · строки 66121–66125

```
66123 Записывает в preprocessOffset значение preprocessOffset_
66124 Возвращает *this
```

<a id="sym-1963344"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPreprocessOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66127 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPreprocessOffset(DeviceSize preprocessOffset_)
```

Границы Ctags · строки 66127–66131

```
66129 Записывает в preprocessOffset значение preprocessOffset_
66130 Возвращает std::move( *this )
```

<a id="sym-1963345"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPreprocessSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66133 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPreprocessSize(DeviceSize preprocessSize_)
```

Границы Ctags · строки 66133–66137

```
66135 Записывает в preprocessSize значение preprocessSize_
66136 Возвращает *this
```

<a id="sym-1963346"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPreprocessSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66139 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setPreprocessSize(DeviceSize preprocessSize_)
```

Границы Ctags · строки 66139–66143

```
66141 Записывает в preprocessSize значение preprocessSize_
66142 Возвращает std::move( *this )
```

<a id="sym-1963347"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesCountBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66145 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesCountBuffer(Buffer sequencesCountBuffer_)
```

Границы Ctags · строки 66145–66149

```
66147 Записывает в sequencesCountBuffer значение sequencesCountBuffer_
66148 Возвращает *this
```

<a id="sym-1963348"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesCountBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66151 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesCountBuffer(Buffer sequencesCountBuffer_)
```

Границы Ctags · строки 66151–66155

```
66153 Записывает в sequencesCountBuffer значение sequencesCountBuffer_
66154 Возвращает std::move( *this )
```

<a id="sym-1963349"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesCountOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66157 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesCountOffset(DeviceSize sequencesCountOffset_)
```

Границы Ctags · строки 66157–66161

```
66159 Записывает в sequencesCountOffset значение sequencesCountOffset_
66160 Возвращает *this
```

<a id="sym-1963350"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesCountOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66163 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesCountOffset(DeviceSize sequencesCountOffset_)
```

Границы Ctags · строки 66163–66167

```
66165 Записывает в sequencesCountOffset значение sequencesCountOffset_
66166 Возвращает std::move( *this )
```

<a id="sym-1963351"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66169 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesIndexBuffer(Buffer sequencesIndexBuffer_)
```

Границы Ctags · строки 66169–66173

```
66171 Записывает в sequencesIndexBuffer значение sequencesIndexBuffer_
66172 Возвращает *this
```

<a id="sym-1963352"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66175 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesIndexBuffer(Buffer sequencesIndexBuffer_)
```

Границы Ctags · строки 66175–66179

```
66177 Записывает в sequencesIndexBuffer значение sequencesIndexBuffer_
66178 Возвращает std::move( *this )
```

<a id="sym-1963353"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesIndexOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66181 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesIndexOffset(DeviceSize sequencesIndexOffset_)
```

Границы Ctags · строки 66181–66185

```
66183 Записывает в sequencesIndexOffset значение sequencesIndexOffset_
66184 Возвращает *this
```

<a id="sym-1963354"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesIndexOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66187 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::setSequencesIndexOffset(DeviceSize sequencesIndexOffset_)
```

Границы Ctags · строки 66187–66191

```
66189 Записывает в sequencesIndexOffset значение sequencesIndexOffset_
66190 Возвращает std::move( *this )
```

<a id="sym-1963355"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator VkGeneratedCommandsInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66194 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator VkGeneratedCommandsInfoNV const&() const
```

Границы Ctags · строки 66194–66197

```
66196 Возвращает *reinterpret_cast<const VkGeneratedCommandsInfoNV *>( this )
```

<a id="sym-1963356"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator VkGeneratedCommandsInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66199 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator VkGeneratedCommandsInfoNV&()
```

Границы Ctags · строки 66199–66202

```
66201 Возвращает *reinterpret_cast<VkGeneratedCommandsInfoNV *>( this )
```

<a id="sym-1963357"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator VkGeneratedCommandsInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66204 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator VkGeneratedCommandsInfoNV const*() const
```

Границы Ctags · строки 66204–66207

```
66206 Возвращает reinterpret_cast<const VkGeneratedCommandsInfoNV *>( this )
```

<a id="sym-1963358"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator VkGeneratedCommandsInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66209 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator VkGeneratedCommandsInfoNV*()
```

Границы Ctags · строки 66209–66212

```
66211 Возвращает reinterpret_cast<VkGeneratedCommandsInfoNV *>( this )
```

<a id="sym-1963359"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66230 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pipelineBindPoint, pipeline, indirectCommandsLayout, streamCount, pStreams, sequencesCount, preprocessBuffer, preprocessOffset, preprocessSize, sequencesCountBuffer, sequencesCountOffset, sequencesIndexBuffer, sequencesIndexOffset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66230–66247

```
66232 Возвращает std::tie( sType, pNext, pipelineBindPoint, pipeline, indirectCommandsLayout, streamCount, pStreams, sequencesCount, preprocessBuffer, preprocessOffset, preprocessSize, sequencesCountBuffer, sequencesCountOffset, sequencesIndexBuffer, sequencesIndexOffset )
```

<a id="sym-1963360"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66251 · prototype

```
auto VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator <=>(GeneratedCommandsInfoNV const &) const
```

Явное объявление · строки 66251–66251

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963361"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66253 · function

```
bool VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator ==(GeneratedCommandsInfoNV const & rhs) const
```

AST · строки 66253–66265

```
66255 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
66256   Возвращает this->reflect() == rhs.reflect()
66257   Ветка препроцессора — # else
66258     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pipelineBindPoint == rhs.pipelineBindPoint ) && ( pipeline == rhs.pipeline ) && ( indirectCommandsLayout == rhs.indirectCommandsLayout ) && ( streamCount == rhs.streamCount ) && ( pStreams == rhs.pStreams ) && ( sequencesCount == rhs.sequencesCount ) && ( preprocessBuffer == rhs.preprocessBuffer ) && ( preprocessOffset == rhs.preprocessOffset ) && ( preprocessSize == rhs.preprocessSize ) && ( sequencesCountBuffer == rhs.sequencesCountBuffer ) && ( sequencesCountOffset == rhs.sequencesCountOffset ) && ( sequencesIndexBuffer == rhs.sequencesIndexBuffer ) && ( sequencesIndexOffset == rhs.sequencesIndexOffset )
```

<a id="sym-1963362"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66267 · function

```
bool VULKAN_HPP_NAMESPACE::GeneratedCommandsInfoNV::operator !=(GeneratedCommandsInfoNV const & rhs) const
```

AST · строки 66267–66270

```
66269 Возвращает !operator==( rhs )
```

<a id="sym-1963363"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::GeneratedCommandsMemoryRequirementsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66315 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::GeneratedCommandsMemoryRequirementsInfoEXT(IndirectExecutionSetEXT indirectExecutionSet_={},IndirectCommandsLayoutEXT indirectCommandsLayout_={},uint32_t maxSequenceCount_={},uint32_t maxDrawCount_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 66315–66326

```
66325 Пустое тело функции.
```

<a id="sym-1963364"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::GeneratedCommandsMemoryRequirementsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66328 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::GeneratedCommandsMemoryRequirementsInfoEXT(GeneratedCommandsMemoryRequirementsInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963365"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::GeneratedCommandsMemoryRequirementsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66330 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::GeneratedCommandsMemoryRequirementsInfoEXT(VkGeneratedCommandsMemoryRequirementsInfoEXT const & rhs)
```

AST · строки 66330–66333

```
66331 Инициализирует — : GeneratedCommandsMemoryRequirementsInfoEXT( *reinterpret_cast<GeneratedCommandsMemoryRequirementsInfoEXT const *>( &rhs ) )
66332 Пустое тело функции.
```

<a id="sym-1963366"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66335 · prototype

```
GeneratedCommandsMemoryRequirementsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator =(GeneratedCommandsMemoryRequirementsInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963367"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66338 · function

```
GeneratedCommandsMemoryRequirementsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator =(VkGeneratedCommandsMemoryRequirementsInfoEXT const & rhs)
```

Границы Ctags · строки 66338–66342

```
66340 Записывает в *this значение *reinterpret_cast<GeneratedCommandsMemoryRequirementsInfoEXT const *>( &rhs )
66341 Возвращает *this
```

<a id="sym-1963368"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66345 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 66345–66349

```
66347 Записывает в pNext значение pNext_
66348 Возвращает *this
```

<a id="sym-1963369"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66351 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 66351–66355

```
66353 Записывает в pNext значение pNext_
66354 Возвращает std::move( *this )
```

<a id="sym-1963370"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setIndirectExecutionSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66357 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setIndirectExecutionSet(IndirectExecutionSetEXT indirectExecutionSet_)
```

Границы Ctags · строки 66357–66362

```
66360 Записывает в indirectExecutionSet значение indirectExecutionSet_
66361 Возвращает *this
```

<a id="sym-1963371"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setIndirectExecutionSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66364 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setIndirectExecutionSet(IndirectExecutionSetEXT indirectExecutionSet_)
```

Границы Ctags · строки 66364–66369

```
66367 Записывает в indirectExecutionSet значение indirectExecutionSet_
66368 Возвращает std::move( *this )
```

<a id="sym-1963372"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setIndirectCommandsLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66371 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setIndirectCommandsLayout(IndirectCommandsLayoutEXT indirectCommandsLayout_)
```

Границы Ctags · строки 66371–66376

```
66374 Записывает в indirectCommandsLayout значение indirectCommandsLayout_
66375 Возвращает *this
```

<a id="sym-1963373"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setIndirectCommandsLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66378 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setIndirectCommandsLayout(IndirectCommandsLayoutEXT indirectCommandsLayout_)
```

Границы Ctags · строки 66378–66383

```
66381 Записывает в indirectCommandsLayout значение indirectCommandsLayout_
66382 Возвращает std::move( *this )
```

<a id="sym-1963374"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setMaxSequenceCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66385 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setMaxSequenceCount(uint32_t maxSequenceCount_)
```

Границы Ctags · строки 66385–66389

```
66387 Записывает в maxSequenceCount значение maxSequenceCount_
66388 Возвращает *this
```

<a id="sym-1963375"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setMaxSequenceCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66391 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setMaxSequenceCount(uint32_t maxSequenceCount_)
```

Границы Ctags · строки 66391–66395

```
66393 Записывает в maxSequenceCount значение maxSequenceCount_
66394 Возвращает std::move( *this )
```

<a id="sym-1963376"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setMaxDrawCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66397 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setMaxDrawCount(uint32_t maxDrawCount_)
```

Границы Ctags · строки 66397–66401

```
66399 Записывает в maxDrawCount значение maxDrawCount_
66400 Возвращает *this
```

<a id="sym-1963377"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setMaxDrawCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66403 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::setMaxDrawCount(uint32_t maxDrawCount_)
```

Границы Ctags · строки 66403–66407

```
66405 Записывает в maxDrawCount значение maxDrawCount_
66406 Возвращает std::move( *this )
```

<a id="sym-1963378"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator VkGeneratedCommandsMemoryRequirementsInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66410 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator VkGeneratedCommandsMemoryRequirementsInfoEXT const&() const
```

Границы Ctags · строки 66410–66413

```
66412 Возвращает *reinterpret_cast<const VkGeneratedCommandsMemoryRequirementsInfoEXT *>( this )
```

<a id="sym-1963379"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator VkGeneratedCommandsMemoryRequirementsInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66415 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator VkGeneratedCommandsMemoryRequirementsInfoEXT&()
```

Границы Ctags · строки 66415–66418

```
66417 Возвращает *reinterpret_cast<VkGeneratedCommandsMemoryRequirementsInfoEXT *>( this )
```

<a id="sym-1963380"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator VkGeneratedCommandsMemoryRequirementsInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66420 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator VkGeneratedCommandsMemoryRequirementsInfoEXT const*() const
```

Границы Ctags · строки 66420–66423

```
66422 Возвращает reinterpret_cast<const VkGeneratedCommandsMemoryRequirementsInfoEXT *>( this )
```

<a id="sym-1963381"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator VkGeneratedCommandsMemoryRequirementsInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66425 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator VkGeneratedCommandsMemoryRequirementsInfoEXT*()
```

Границы Ctags · строки 66425–66428

```
66427 Возвращает reinterpret_cast<VkGeneratedCommandsMemoryRequirementsInfoEXT *>( this )
```

<a id="sym-1963382"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66433 · function

```
std::tuple<StructureType const &,const void * const &,IndirectExecutionSetEXT const &,IndirectCommandsLayoutEXT const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, indirectExecutionSet, indirectCommandsLayout, maxSequenceCount, maxDrawCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66433–66436

```
66435 Возвращает std::tie( sType, pNext, indirectExecutionSet, indirectCommandsLayout, maxSequenceCount, maxDrawCount )
```

<a id="sym-1963383"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66440 · prototype

```
auto VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator <=>(GeneratedCommandsMemoryRequirementsInfoEXT const &) const
```

Явное объявление · строки 66440–66440

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963384"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66442 · function

```
bool VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator ==(GeneratedCommandsMemoryRequirementsInfoEXT const & rhs) const
```

AST · строки 66442–66450

```
66444 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
66445   Возвращает this->reflect() == rhs.reflect()
66446   Ветка препроцессора — # else
66447     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( indirectExecutionSet == rhs.indirectExecutionSet ) && ( indirectCommandsLayout == rhs.indirectCommandsLayout ) && ( maxSequenceCount == rhs.maxSequenceCount ) && ( maxDrawCount == rhs.maxDrawCount )
```

<a id="sym-1963385"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66452 · function

```
bool VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoEXT::operator !=(GeneratedCommandsMemoryRequirementsInfoEXT const & rhs) const
```

AST · строки 66452–66455

```
66454 Возвращает !operator==( rhs )
```

<a id="sym-1963386"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::GeneratedCommandsMemoryRequirementsInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66491 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::GeneratedCommandsMemoryRequirementsInfoNV(PipelineBindPoint pipelineBindPoint_=PipelineBindPoint::eGraphics,Pipeline pipeline_={},IndirectCommandsLayoutNV indirectCommandsLayout_={},uint32_t maxSequencesCount_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 66491–66502

```
66501 Пустое тело функции.
```

<a id="sym-1963387"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::GeneratedCommandsMemoryRequirementsInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66504 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::GeneratedCommandsMemoryRequirementsInfoNV(GeneratedCommandsMemoryRequirementsInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963388"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::GeneratedCommandsMemoryRequirementsInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66506 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::GeneratedCommandsMemoryRequirementsInfoNV(VkGeneratedCommandsMemoryRequirementsInfoNV const & rhs)
```

AST · строки 66506–66509

```
66507 Инициализирует — : GeneratedCommandsMemoryRequirementsInfoNV( *reinterpret_cast<GeneratedCommandsMemoryRequirementsInfoNV const *>( &rhs ) )
66508 Пустое тело функции.
```

<a id="sym-1963389"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66511 · prototype

```
GeneratedCommandsMemoryRequirementsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator =(GeneratedCommandsMemoryRequirementsInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963390"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66514 · function

```
GeneratedCommandsMemoryRequirementsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator =(VkGeneratedCommandsMemoryRequirementsInfoNV const & rhs)
```

Границы Ctags · строки 66514–66518

```
66516 Записывает в *this значение *reinterpret_cast<GeneratedCommandsMemoryRequirementsInfoNV const *>( &rhs )
66517 Возвращает *this
```

<a id="sym-1963391"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66521 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 66521–66525

```
66523 Записывает в pNext значение pNext_
66524 Возвращает *this
```

<a id="sym-1963392"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66527 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 66527–66531

```
66529 Записывает в pNext значение pNext_
66530 Возвращает std::move( *this )
```

<a id="sym-1963393"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setPipelineBindPoint

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66533 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setPipelineBindPoint(PipelineBindPoint pipelineBindPoint_)
```

Границы Ctags · строки 66533–66537

```
66535 Записывает в pipelineBindPoint значение pipelineBindPoint_
66536 Возвращает *this
```

<a id="sym-1963394"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setPipelineBindPoint

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66539 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setPipelineBindPoint(PipelineBindPoint pipelineBindPoint_)
```

Границы Ctags · строки 66539–66543

```
66541 Записывает в pipelineBindPoint значение pipelineBindPoint_
66542 Возвращает std::move( *this )
```

<a id="sym-1963395"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66545 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setPipeline(Pipeline pipeline_)
```

Границы Ctags · строки 66545–66549

```
66547 Записывает в pipeline значение pipeline_
66548 Возвращает *this
```

<a id="sym-1963396"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66551 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setPipeline(Pipeline pipeline_)
```

Границы Ctags · строки 66551–66555

```
66553 Записывает в pipeline значение pipeline_
66554 Возвращает std::move( *this )
```

<a id="sym-1963397"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setIndirectCommandsLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66557 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setIndirectCommandsLayout(IndirectCommandsLayoutNV indirectCommandsLayout_)
```

Границы Ctags · строки 66557–66562

```
66560 Записывает в indirectCommandsLayout значение indirectCommandsLayout_
66561 Возвращает *this
```

<a id="sym-1963398"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setIndirectCommandsLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66564 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setIndirectCommandsLayout(IndirectCommandsLayoutNV indirectCommandsLayout_)
```

Границы Ctags · строки 66564–66569

```
66567 Записывает в indirectCommandsLayout значение indirectCommandsLayout_
66568 Возвращает std::move( *this )
```

<a id="sym-1963399"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setMaxSequencesCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66571 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoNV & VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setMaxSequencesCount(uint32_t maxSequencesCount_)
```

Границы Ctags · строки 66571–66575

```
66573 Записывает в maxSequencesCount значение maxSequencesCount_
66574 Возвращает *this
```

<a id="sym-1963400"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setMaxSequencesCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66577 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsMemoryRequirementsInfoNV && VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::setMaxSequencesCount(uint32_t maxSequencesCount_)
```

Границы Ctags · строки 66577–66581

```
66579 Записывает в maxSequencesCount значение maxSequencesCount_
66580 Возвращает std::move( *this )
```

<a id="sym-1963401"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator VkGeneratedCommandsMemoryRequirementsInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66584 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator VkGeneratedCommandsMemoryRequirementsInfoNV const&() const
```

Границы Ctags · строки 66584–66587

```
66586 Возвращает *reinterpret_cast<const VkGeneratedCommandsMemoryRequirementsInfoNV *>( this )
```

<a id="sym-1963402"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator VkGeneratedCommandsMemoryRequirementsInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66589 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator VkGeneratedCommandsMemoryRequirementsInfoNV&()
```

Границы Ctags · строки 66589–66592

```
66591 Возвращает *reinterpret_cast<VkGeneratedCommandsMemoryRequirementsInfoNV *>( this )
```

<a id="sym-1963403"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator VkGeneratedCommandsMemoryRequirementsInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66594 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator VkGeneratedCommandsMemoryRequirementsInfoNV const*() const
```

Границы Ctags · строки 66594–66597

```
66596 Возвращает reinterpret_cast<const VkGeneratedCommandsMemoryRequirementsInfoNV *>( this )
```

<a id="sym-1963404"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator VkGeneratedCommandsMemoryRequirementsInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66599 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator VkGeneratedCommandsMemoryRequirementsInfoNV*()
```

Границы Ctags · строки 66599–66602

```
66601 Возвращает reinterpret_cast<VkGeneratedCommandsMemoryRequirementsInfoNV *>( this )
```

<a id="sym-1963405"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66606 · function

```
std::tuple<StructureType const &,const void * const &,PipelineBindPoint const &,Pipeline const &,IndirectCommandsLayoutNV const &,uint32_t const &> VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pipelineBindPoint, pipeline, indirectCommandsLayout, maxSequencesCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66606–66609

```
66608 Возвращает std::tie( sType, pNext, pipelineBindPoint, pipeline, indirectCommandsLayout, maxSequencesCount )
```

<a id="sym-1963406"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66613 · prototype

```
auto VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator <=>(GeneratedCommandsMemoryRequirementsInfoNV const &) const
```

Явное объявление · строки 66613–66613

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963407"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66615 · function

```
bool VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator ==(GeneratedCommandsMemoryRequirementsInfoNV const & rhs) const
```

AST · строки 66615–66623

```
66617 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
66618   Возвращает this->reflect() == rhs.reflect()
66619   Ветка препроцессора — # else
66620     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pipelineBindPoint == rhs.pipelineBindPoint ) && ( pipeline == rhs.pipeline ) && ( indirectCommandsLayout == rhs.indirectCommandsLayout ) && ( maxSequencesCount == rhs.maxSequencesCount )
```

<a id="sym-1963408"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66625 · function

```
bool VULKAN_HPP_NAMESPACE::GeneratedCommandsMemoryRequirementsInfoNV::operator !=(GeneratedCommandsMemoryRequirementsInfoNV const & rhs) const
```

AST · строки 66625–66628

```
66627 Возвращает !operator==( rhs )
```

<a id="sym-1963409"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::GeneratedCommandsPipelineInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66664 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::GeneratedCommandsPipelineInfoEXT(Pipeline pipeline_={},void * pNext_=nullptr)
```

Границы Ctags · строки 66664–66668

```
66667 Пустое тело функции.
```

<a id="sym-1963410"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::GeneratedCommandsPipelineInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66670 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::GeneratedCommandsPipelineInfoEXT(GeneratedCommandsPipelineInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963411"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::GeneratedCommandsPipelineInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66672 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::GeneratedCommandsPipelineInfoEXT(VkGeneratedCommandsPipelineInfoEXT const & rhs)
```

AST · строки 66672–66675

```
66673 Инициализирует — : GeneratedCommandsPipelineInfoEXT( *reinterpret_cast<GeneratedCommandsPipelineInfoEXT const *>( &rhs ) )
66674 Пустое тело функции.
```

<a id="sym-1963412"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66677 · prototype

```
GeneratedCommandsPipelineInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator =(GeneratedCommandsPipelineInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963413"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66680 · function

```
GeneratedCommandsPipelineInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator =(VkGeneratedCommandsPipelineInfoEXT const & rhs)
```

Границы Ctags · строки 66680–66684

```
66682 Записывает в *this значение *reinterpret_cast<GeneratedCommandsPipelineInfoEXT const *>( &rhs )
66683 Возвращает *this
```

<a id="sym-1963414"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66687 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsPipelineInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 66687–66691

```
66689 Записывает в pNext значение pNext_
66690 Возвращает *this
```

<a id="sym-1963415"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66693 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsPipelineInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 66693–66697

```
66695 Записывает в pNext значение pNext_
66696 Возвращает std::move( *this )
```

<a id="sym-1963416"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::setPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66699 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsPipelineInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::setPipeline(Pipeline pipeline_)
```

Границы Ctags · строки 66699–66703

```
66701 Записывает в pipeline значение pipeline_
66702 Возвращает *this
```

<a id="sym-1963417"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::setPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66705 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsPipelineInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::setPipeline(Pipeline pipeline_)
```

Границы Ctags · строки 66705–66709

```
66707 Записывает в pipeline значение pipeline_
66708 Возвращает std::move( *this )
```

<a id="sym-1963418"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator VkGeneratedCommandsPipelineInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66712 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator VkGeneratedCommandsPipelineInfoEXT const&() const
```

Границы Ctags · строки 66712–66715

```
66714 Возвращает *reinterpret_cast<const VkGeneratedCommandsPipelineInfoEXT *>( this )
```

<a id="sym-1963419"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator VkGeneratedCommandsPipelineInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66717 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator VkGeneratedCommandsPipelineInfoEXT&()
```

Границы Ctags · строки 66717–66720

```
66719 Возвращает *reinterpret_cast<VkGeneratedCommandsPipelineInfoEXT *>( this )
```

<a id="sym-1963420"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator VkGeneratedCommandsPipelineInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66722 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator VkGeneratedCommandsPipelineInfoEXT const*() const
```

Границы Ctags · строки 66722–66725

```
66724 Возвращает reinterpret_cast<const VkGeneratedCommandsPipelineInfoEXT *>( this )
```

<a id="sym-1963421"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator VkGeneratedCommandsPipelineInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66727 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator VkGeneratedCommandsPipelineInfoEXT*()
```

Границы Ctags · строки 66727–66730

```
66729 Возвращает reinterpret_cast<VkGeneratedCommandsPipelineInfoEXT *>( this )
```

<a id="sym-1963422"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66733 · function

```
std::tuple<StructureType const &,void * const &,Pipeline const &> VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pipeline . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66733–66736

```
66735 Возвращает std::tie( sType, pNext, pipeline )
```

<a id="sym-1963423"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66740 · prototype

```
auto VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator <=>(GeneratedCommandsPipelineInfoEXT const &) const
```

Явное объявление · строки 66740–66740

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963424"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66742 · function

```
bool VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator ==(GeneratedCommandsPipelineInfoEXT const & rhs) const
```

AST · строки 66742–66749

```
66744 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
66745   Возвращает this->reflect() == rhs.reflect()
66746   Ветка препроцессора — # else
66747     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pipeline == rhs.pipeline )
```

<a id="sym-1963425"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66751 · function

```
bool VULKAN_HPP_NAMESPACE::GeneratedCommandsPipelineInfoEXT::operator !=(GeneratedCommandsPipelineInfoEXT const & rhs) const
```

AST · строки 66751–66754

```
66753 Возвращает !operator==( rhs )
```

<a id="sym-1963426"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::GeneratedCommandsShaderInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66788 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::GeneratedCommandsShaderInfoEXT(uint32_t shaderCount_={},const ShaderEXT * pShaders_={},void * pNext_=nullptr)
```

AST · строки 66788–66793

```
66789 Инициализирует — : pNext{ pNext_ } , shaderCount{ shaderCount_ } , pShaders{ pShaders_ }
66792 Пустое тело функции.
```

<a id="sym-1963427"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::GeneratedCommandsShaderInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66795 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::GeneratedCommandsShaderInfoEXT(GeneratedCommandsShaderInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963428"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::GeneratedCommandsShaderInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66797 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::GeneratedCommandsShaderInfoEXT(VkGeneratedCommandsShaderInfoEXT const & rhs)
```

AST · строки 66797–66800

```
66798 Инициализирует — : GeneratedCommandsShaderInfoEXT( *reinterpret_cast<GeneratedCommandsShaderInfoEXT const *>( &rhs ) )
66799 Пустое тело функции.
```

<a id="sym-1963429"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::GeneratedCommandsShaderInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66803 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::GeneratedCommandsShaderInfoEXT(ArrayProxyNoTemporaries<const ShaderEXT> const & shaders_,void * pNext_=nullptr)
```

AST · строки 66803–66806

```
66804 Инициализирует — : pNext( pNext_ ), shaderCount( static_cast<uint32_t>( shaders_.size() ) ), pShaders( shaders_.data() )
66805 Пустое тело функции.
```

<a id="sym-1963430"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66809 · prototype

```
GeneratedCommandsShaderInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator =(GeneratedCommandsShaderInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963431"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66812 · function

```
GeneratedCommandsShaderInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator =(VkGeneratedCommandsShaderInfoEXT const & rhs)
```

Границы Ctags · строки 66812–66816

```
66814 Записывает в *this значение *reinterpret_cast<GeneratedCommandsShaderInfoEXT const *>( &rhs )
66815 Возвращает *this
```

<a id="sym-1963432"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66819 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsShaderInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 66819–66823

```
66821 Записывает в pNext значение pNext_
66822 Возвращает *this
```

<a id="sym-1963433"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66825 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsShaderInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 66825–66829

```
66827 Записывает в pNext значение pNext_
66828 Возвращает std::move( *this )
```

<a id="sym-1963434"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::setShaderCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66831 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsShaderInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::setShaderCount(uint32_t shaderCount_)
```

Границы Ctags · строки 66831–66835

```
66833 Записывает в shaderCount значение shaderCount_
66834 Возвращает *this
```

<a id="sym-1963435"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::setShaderCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66837 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsShaderInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::setShaderCount(uint32_t shaderCount_)
```

Границы Ctags · строки 66837–66841

```
66839 Записывает в shaderCount значение shaderCount_
66840 Возвращает std::move( *this )
```

<a id="sym-1963436"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::setPShaders

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66843 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsShaderInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::setPShaders(const ShaderEXT * pShaders_)
```

Границы Ctags · строки 66843–66847

```
66845 Записывает в pShaders значение pShaders_
66846 Возвращает *this
```

<a id="sym-1963437"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::setPShaders

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66849 · function

```
VULKAN_HPP_CONSTEXPR_14 GeneratedCommandsShaderInfoEXT && VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::setPShaders(const ShaderEXT * pShaders_)
```

Границы Ctags · строки 66849–66853

```
66851 Записывает в pShaders значение pShaders_
66852 Возвращает std::move( *this )
```

<a id="sym-1963438"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::setShaders

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66856 · function

```
GeneratedCommandsShaderInfoEXT & VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::setShaders(ArrayProxyNoTemporaries<const ShaderEXT> const & shaders_)
```

Границы Ctags · строки 66856–66861

```
66858 Записывает в shaderCount значение static_cast<uint32_t>( shaders_.size() )
66859 Записывает в pShaders значение shaders_.data()
66860 Возвращает *this
```

<a id="sym-1963439"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator VkGeneratedCommandsShaderInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66865 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator VkGeneratedCommandsShaderInfoEXT const&() const
```

Границы Ctags · строки 66865–66868

```
66867 Возвращает *reinterpret_cast<const VkGeneratedCommandsShaderInfoEXT *>( this )
```

<a id="sym-1963440"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator VkGeneratedCommandsShaderInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66870 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator VkGeneratedCommandsShaderInfoEXT&()
```

Границы Ctags · строки 66870–66873

```
66872 Возвращает *reinterpret_cast<VkGeneratedCommandsShaderInfoEXT *>( this )
```

<a id="sym-1963441"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator VkGeneratedCommandsShaderInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66875 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator VkGeneratedCommandsShaderInfoEXT const*() const
```

Границы Ctags · строки 66875–66878

```
66877 Возвращает reinterpret_cast<const VkGeneratedCommandsShaderInfoEXT *>( this )
```

<a id="sym-1963442"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator VkGeneratedCommandsShaderInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66880 · function

```
VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator VkGeneratedCommandsShaderInfoEXT*()
```

Границы Ctags · строки 66880–66883

```
66882 Возвращает reinterpret_cast<VkGeneratedCommandsShaderInfoEXT *>( this )
```

<a id="sym-1963443"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66886 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,const ShaderEXT * const &> VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, shaderCount, pShaders . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66886–66889

```
66888 Возвращает std::tie( sType, pNext, shaderCount, pShaders )
```

<a id="sym-1963444"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66893 · prototype

```
auto VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator <=>(GeneratedCommandsShaderInfoEXT const &) const
```

Явное объявление · строки 66893–66893

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963445"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66895 · function

```
bool VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator ==(GeneratedCommandsShaderInfoEXT const & rhs) const
```

AST · строки 66895–66902

```
66897 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
66898   Возвращает this->reflect() == rhs.reflect()
66899   Ветка препроцессора — # else
66900     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( shaderCount == rhs.shaderCount ) && ( pShaders == rhs.pShaders )
```

<a id="sym-1963446"></a>

## VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66904 · function

```
bool VULKAN_HPP_NAMESPACE::GeneratedCommandsShaderInfoEXT::operator !=(GeneratedCommandsShaderInfoEXT const & rhs) const
```

AST · строки 66904–66907

```
66906 Возвращает !operator==( rhs )
```

<a id="sym-1963447"></a>

## VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::LatencyTimingsFrameReportNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66940 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::LatencyTimingsFrameReportNV(uint64_t presentID_={},uint64_t inputSampleTimeUs_={},uint64_t simStartTimeUs_={},uint64_t simEndTimeUs_={},uint64_t renderSubmitStartTimeUs_={},uint64_t renderSubmitEndTimeUs_={},uint64_t presentStartTimeUs_={},uint64_t presentEndTimeUs_={},uint64_t driverStartTimeUs_={},uint64_t driverEndTimeUs_={},uint64_t osRenderQueueStartTimeUs_={},uint64_t osRenderQueueEndTimeUs_={},uint64_t gpuRenderStartTimeUs_={},uint64_t gpuRenderEndTimeUs_={},void * pNext_=nullptr)
```

Границы Ctags · строки 66940–66971

```
66970 Пустое тело функции.
```

<a id="sym-1963448"></a>

## VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::LatencyTimingsFrameReportNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66973 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::LatencyTimingsFrameReportNV(LatencyTimingsFrameReportNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963449"></a>

## VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::LatencyTimingsFrameReportNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66975 · function

```
VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::LatencyTimingsFrameReportNV(VkLatencyTimingsFrameReportNV const & rhs)
```

AST · строки 66975–66978

```
66976 Инициализирует — : LatencyTimingsFrameReportNV( *reinterpret_cast<LatencyTimingsFrameReportNV const *>( &rhs ) )
66977 Пустое тело функции.
```

<a id="sym-1963450"></a>

## VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66980 · prototype

```
LatencyTimingsFrameReportNV & VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator =(LatencyTimingsFrameReportNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963451"></a>

## VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66983 · function

```
LatencyTimingsFrameReportNV & VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator =(VkLatencyTimingsFrameReportNV const & rhs)
```

Границы Ctags · строки 66983–66987

```
66985 Записывает в *this значение *reinterpret_cast<LatencyTimingsFrameReportNV const *>( &rhs )
66986 Возвращает *this
```

<a id="sym-1963452"></a>

## VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator VkLatencyTimingsFrameReportNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66989 · function

```
VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator VkLatencyTimingsFrameReportNV const&() const
```

Границы Ctags · строки 66989–66992

```
66991 Возвращает *reinterpret_cast<const VkLatencyTimingsFrameReportNV *>( this )
```

<a id="sym-1963453"></a>

## VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator VkLatencyTimingsFrameReportNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66994 · function

```
VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator VkLatencyTimingsFrameReportNV&()
```

Границы Ctags · строки 66994–66997

```
66996 Возвращает *reinterpret_cast<VkLatencyTimingsFrameReportNV *>( this )
```

<a id="sym-1963454"></a>

## VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator VkLatencyTimingsFrameReportNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 66999 · function

```
VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator VkLatencyTimingsFrameReportNV const*() const
```

Границы Ctags · строки 66999–67002

```
67001 Возвращает reinterpret_cast<const VkLatencyTimingsFrameReportNV *>( this )
```

<a id="sym-1963455"></a>

## VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator VkLatencyTimingsFrameReportNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67004 · function

```
VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator VkLatencyTimingsFrameReportNV*()
```

Границы Ctags · строки 67004–67007

```
67006 Возвращает reinterpret_cast<VkLatencyTimingsFrameReportNV *>( this )
```

<a id="sym-1963456"></a>

## VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67026 · function

```
VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, presentID, inputSampleTimeUs, simStartTimeUs, simEndTimeUs, renderSubmitStartTimeUs, renderSubmitEndTimeUs, presentStartTimeUs, presentEndTimeUs, driverStartTimeUs, driverEndTimeUs, osRenderQueueStartTimeUs, osRenderQueueEndTimeUs, gpuRenderStartTimeUs, gpuRenderEndTimeUs . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67026–67044

```
67028 Возвращает std::tie( sType, pNext, presentID, inputSampleTimeUs, simStartTimeUs, simEndTimeUs, renderSubmitStartTimeUs, renderSubmitEndTimeUs, presentStartTimeUs, presentEndTimeUs, driverStartTimeUs, driverEndTimeUs, osRenderQueueStartTimeUs, osRenderQueueEndTimeUs, gpuRenderStartTimeUs, gpuRenderEndTimeUs )
```

<a id="sym-1963457"></a>

## VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67048 · prototype

```
auto VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator <=>(LatencyTimingsFrameReportNV const &) const
```

Явное объявление · строки 67048–67048

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963458"></a>

## VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67050 · function

```
bool VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator ==(LatencyTimingsFrameReportNV const & rhs) const
```

AST · строки 67050–67062

```
67052 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
67053   Возвращает this->reflect() == rhs.reflect()
67054   Ветка препроцессора — # else
67055     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( presentID == rhs.presentID ) && ( inputSampleTimeUs == rhs.inputSampleTimeUs ) && ( simStartTimeUs == rhs.simStartTimeUs ) && ( simEndTimeUs == rhs.simEndTimeUs ) && ( renderSubmitStartTimeUs == rhs.renderSubmitStartTimeUs ) && ( renderSubmitEndTimeUs == rhs.renderSubmitEndTimeUs ) && ( presentStartTimeUs == rhs.presentStartTimeUs ) && ( presentEndTimeUs == rhs.presentEndTimeUs ) && ( driverStartTimeUs == rhs.driverStartTimeUs ) && ( driverEndTimeUs == rhs.driverEndTimeUs ) && ( osRenderQueueStartTimeUs == rhs.osRenderQueueStartTimeUs ) && ( osRenderQueueEndTimeUs == rhs.osRenderQueueEndTimeUs ) && ( gpuRenderStartTimeUs == rhs.gpuRenderStartTimeUs ) && ( gpuRenderEndTimeUs == rhs.gpuRenderEndTimeUs )
```

<a id="sym-1963459"></a>

## VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67064 · function

```
bool VULKAN_HPP_NAMESPACE::LatencyTimingsFrameReportNV::operator !=(LatencyTimingsFrameReportNV const & rhs) const
```

AST · строки 67064–67067

```
67066 Возвращает !operator==( rhs )
```

<a id="sym-1963460"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::GetLatencyMarkerInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67113 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::GetLatencyMarkerInfoNV(uint32_t timingCount_={},LatencyTimingsFrameReportNV * pTimings_={},const void * pNext_=nullptr)
```

AST · строки 67113–67118

```
67114 Инициализирует — : pNext{ pNext_ } , timingCount{ timingCount_ } , pTimings{ pTimings_ }
67117 Пустое тело функции.
```

<a id="sym-1963461"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::GetLatencyMarkerInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67120 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::GetLatencyMarkerInfoNV(GetLatencyMarkerInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963462"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::GetLatencyMarkerInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67122 · function

```
VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::GetLatencyMarkerInfoNV(VkGetLatencyMarkerInfoNV const & rhs)
```

AST · строки 67122–67125

```
67123 Инициализирует — : GetLatencyMarkerInfoNV( *reinterpret_cast<GetLatencyMarkerInfoNV const *>( &rhs ) )
67124 Пустое тело функции.
```

<a id="sym-1963463"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::GetLatencyMarkerInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67128 · function

```
VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::GetLatencyMarkerInfoNV(ArrayProxyNoTemporaries<LatencyTimingsFrameReportNV> const & timings_,const void * pNext_=nullptr)
```

AST · строки 67128–67131

```
67129 Инициализирует — : pNext( pNext_ ), timingCount( static_cast<uint32_t>( timings_.size() ) ), pTimings( timings_.data() )
67130 Пустое тело функции.
```

<a id="sym-1963464"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67134 · prototype

```
GetLatencyMarkerInfoNV & VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator =(GetLatencyMarkerInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963465"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67137 · function

```
GetLatencyMarkerInfoNV & VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator =(VkGetLatencyMarkerInfoNV const & rhs)
```

Границы Ctags · строки 67137–67141

```
67139 Записывает в *this значение *reinterpret_cast<GetLatencyMarkerInfoNV const *>( &rhs )
67140 Возвращает *this
```

<a id="sym-1963466"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67144 · function

```
VULKAN_HPP_CONSTEXPR_14 GetLatencyMarkerInfoNV & VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 67144–67148

```
67146 Записывает в pNext значение pNext_
67147 Возвращает *this
```

<a id="sym-1963467"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67150 · function

```
VULKAN_HPP_CONSTEXPR_14 GetLatencyMarkerInfoNV && VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 67150–67154

```
67152 Записывает в pNext значение pNext_
67153 Возвращает std::move( *this )
```

<a id="sym-1963468"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::setTimingCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67156 · function

```
VULKAN_HPP_CONSTEXPR_14 GetLatencyMarkerInfoNV & VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::setTimingCount(uint32_t timingCount_)
```

Границы Ctags · строки 67156–67160

```
67158 Записывает в timingCount значение timingCount_
67159 Возвращает *this
```

<a id="sym-1963469"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::setTimingCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67162 · function

```
VULKAN_HPP_CONSTEXPR_14 GetLatencyMarkerInfoNV && VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::setTimingCount(uint32_t timingCount_)
```

Границы Ctags · строки 67162–67166

```
67164 Записывает в timingCount значение timingCount_
67165 Возвращает std::move( *this )
```

<a id="sym-1963470"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::setPTimings

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67168 · function

```
VULKAN_HPP_CONSTEXPR_14 GetLatencyMarkerInfoNV & VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::setPTimings(LatencyTimingsFrameReportNV * pTimings_)
```

Границы Ctags · строки 67168–67172

```
67170 Записывает в pTimings значение pTimings_
67171 Возвращает *this
```

<a id="sym-1963471"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::setPTimings

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67174 · function

```
VULKAN_HPP_CONSTEXPR_14 GetLatencyMarkerInfoNV && VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::setPTimings(LatencyTimingsFrameReportNV * pTimings_)
```

Границы Ctags · строки 67174–67178

```
67176 Записывает в pTimings значение pTimings_
67177 Возвращает std::move( *this )
```

<a id="sym-1963472"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::setTimings

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67181 · function

```
GetLatencyMarkerInfoNV & VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::setTimings(ArrayProxyNoTemporaries<LatencyTimingsFrameReportNV> const & timings_)
```

Границы Ctags · строки 67181–67186

```
67183 Записывает в timingCount значение static_cast<uint32_t>( timings_.size() )
67184 Записывает в pTimings значение timings_.data()
67185 Возвращает *this
```

<a id="sym-1963473"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator VkGetLatencyMarkerInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67190 · function

```
VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator VkGetLatencyMarkerInfoNV const&() const
```

Границы Ctags · строки 67190–67193

```
67192 Возвращает *reinterpret_cast<const VkGetLatencyMarkerInfoNV *>( this )
```

<a id="sym-1963474"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator VkGetLatencyMarkerInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67195 · function

```
VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator VkGetLatencyMarkerInfoNV&()
```

Границы Ctags · строки 67195–67198

```
67197 Возвращает *reinterpret_cast<VkGetLatencyMarkerInfoNV *>( this )
```

<a id="sym-1963475"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator VkGetLatencyMarkerInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67200 · function

```
VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator VkGetLatencyMarkerInfoNV const*() const
```

Границы Ctags · строки 67200–67203

```
67202 Возвращает reinterpret_cast<const VkGetLatencyMarkerInfoNV *>( this )
```

<a id="sym-1963476"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator VkGetLatencyMarkerInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67205 · function

```
VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator VkGetLatencyMarkerInfoNV*()
```

Границы Ctags · строки 67205–67208

```
67207 Возвращает reinterpret_cast<VkGetLatencyMarkerInfoNV *>( this )
```

<a id="sym-1963477"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67211 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,LatencyTimingsFrameReportNV * const &> VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, timingCount, pTimings . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 67211–67214

```
67213 Возвращает std::tie( sType, pNext, timingCount, pTimings )
```

<a id="sym-1963478"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67218 · prototype

```
auto VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator <=>(GetLatencyMarkerInfoNV const &) const
```

Явное объявление · строки 67218–67218

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963479"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67220 · function

```
bool VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator ==(GetLatencyMarkerInfoNV const & rhs) const
```

AST · строки 67220–67227

```
67222 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
67223   Возвращает this->reflect() == rhs.reflect()
67224   Ветка препроцессора — # else
67225     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( timingCount == rhs.timingCount ) && ( pTimings == rhs.pTimings )
```

<a id="sym-1963480"></a>

## VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67229 · function

```
bool VULKAN_HPP_NAMESPACE::GetLatencyMarkerInfoNV::operator !=(GetLatencyMarkerInfoNV const & rhs) const
```

AST · строки 67229–67232

```
67231 Возвращает !operator==( rhs )
```

<a id="sym-1963481"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::VertexInputBindingDescription

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67264 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::VertexInputBindingDescription(uint32_t binding_={},uint32_t stride_={},VertexInputRate inputRate_=VertexInputRate::eVertex)
```

AST · строки 67264–67269

```
67265 Инициализирует — : binding{ binding_ } , stride{ stride_ } , inputRate{ inputRate_ }
67268 Пустое тело функции.
```

<a id="sym-1963482"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::VertexInputBindingDescription

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67271 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::VertexInputBindingDescription(VertexInputBindingDescription const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963483"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::VertexInputBindingDescription

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67273 · function

```
VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::VertexInputBindingDescription(VkVertexInputBindingDescription const & rhs)
```

AST · строки 67273–67276

```
67274 Инициализирует — : VertexInputBindingDescription( *reinterpret_cast<VertexInputBindingDescription const *>( &rhs ) )
67275 Пустое тело функции.
```

<a id="sym-1963484"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67278 · prototype

```
VertexInputBindingDescription & VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator =(VertexInputBindingDescription const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963485"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67281 · function

```
VertexInputBindingDescription & VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator =(VkVertexInputBindingDescription const & rhs)
```

Границы Ctags · строки 67281–67285

```
67283 Записывает в *this значение *reinterpret_cast<VertexInputBindingDescription const *>( &rhs )
67284 Возвращает *this
```

<a id="sym-1963486"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::setBinding

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67288 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputBindingDescription & VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::setBinding(uint32_t binding_)
```

Границы Ctags · строки 67288–67292

```
67290 Записывает в binding значение binding_
67291 Возвращает *this
```

<a id="sym-1963487"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::setBinding

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67294 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputBindingDescription && VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::setBinding(uint32_t binding_)
```

Границы Ctags · строки 67294–67298

```
67296 Записывает в binding значение binding_
67297 Возвращает std::move( *this )
```

<a id="sym-1963488"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::setStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67300 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputBindingDescription & VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::setStride(uint32_t stride_)
```

Границы Ctags · строки 67300–67304

```
67302 Записывает в stride значение stride_
67303 Возвращает *this
```

<a id="sym-1963489"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::setStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67306 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputBindingDescription && VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::setStride(uint32_t stride_)
```

Границы Ctags · строки 67306–67310

```
67308 Записывает в stride значение stride_
67309 Возвращает std::move( *this )
```

<a id="sym-1963490"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::setInputRate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67312 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputBindingDescription & VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::setInputRate(VertexInputRate inputRate_)
```

Границы Ctags · строки 67312–67316

```
67314 Записывает в inputRate значение inputRate_
67315 Возвращает *this
```

<a id="sym-1963491"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::setInputRate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67318 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputBindingDescription && VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::setInputRate(VertexInputRate inputRate_)
```

Границы Ctags · строки 67318–67322

```
67320 Записывает в inputRate значение inputRate_
67321 Возвращает std::move( *this )
```

<a id="sym-1963492"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator VkVertexInputBindingDescription const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67325 · function

```
VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator VkVertexInputBindingDescription const&() const
```

Границы Ctags · строки 67325–67328

```
67327 Возвращает *reinterpret_cast<const VkVertexInputBindingDescription *>( this )
```

<a id="sym-1963493"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator VkVertexInputBindingDescription&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67330 · function

```
VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator VkVertexInputBindingDescription&()
```

Границы Ctags · строки 67330–67333

```
67332 Возвращает *reinterpret_cast<VkVertexInputBindingDescription *>( this )
```

<a id="sym-1963494"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator VkVertexInputBindingDescription const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67335 · function

```
VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator VkVertexInputBindingDescription const*() const
```

Границы Ctags · строки 67335–67338

```
67337 Возвращает reinterpret_cast<const VkVertexInputBindingDescription *>( this )
```

<a id="sym-1963495"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator VkVertexInputBindingDescription*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67340 · function

```
VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator VkVertexInputBindingDescription*()
```

Границы Ctags · строки 67340–67343

```
67342 Возвращает reinterpret_cast<VkVertexInputBindingDescription *>( this )
```

<a id="sym-1963496"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67346 · function

```
std::tuple<uint32_t const &,uint32_t const &,VertexInputRate const &> VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::reflect() const
```

Возвращает результат std::tie с аргументами  binding, stride, inputRate . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 67346–67349

```
67348 Возвращает std::tie( binding, stride, inputRate )
```

<a id="sym-1963497"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67353 · prototype

```
auto VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator <=>(VertexInputBindingDescription const &) const
```

Явное объявление · строки 67353–67353

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963498"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67355 · function

```
bool VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator ==(VertexInputBindingDescription const & rhs) const
```

AST · строки 67355–67362

```
67357 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
67358   Возвращает this->reflect() == rhs.reflect()
67359   Ветка препроцессора — # else
67360     Возвращает ( binding == rhs.binding ) && ( stride == rhs.stride ) && ( inputRate == rhs.inputRate )
```

<a id="sym-1963499"></a>

## VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67364 · function

```
bool VULKAN_HPP_NAMESPACE::VertexInputBindingDescription::operator !=(VertexInputBindingDescription const & rhs) const
```

AST · строки 67364–67367

```
67366 Возвращает !operator==( rhs )
```

<a id="sym-1963500"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::VertexInputAttributeDescription

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67391 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::VertexInputAttributeDescription(uint32_t location_={},uint32_t binding_={},Format format_=Format::eUndefined,uint32_t offset_={} )
```

Границы Ctags · строки 67391–67400

```
67399 Пустое тело функции.
```

<a id="sym-1963501"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::VertexInputAttributeDescription

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67402 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::VertexInputAttributeDescription(VertexInputAttributeDescription const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963502"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::VertexInputAttributeDescription

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67404 · function

```
VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::VertexInputAttributeDescription(VkVertexInputAttributeDescription const & rhs)
```

AST · строки 67404–67407

```
67405 Инициализирует — : VertexInputAttributeDescription( *reinterpret_cast<VertexInputAttributeDescription const *>( &rhs ) )
67406 Пустое тело функции.
```

<a id="sym-1963503"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67409 · prototype

```
VertexInputAttributeDescription & VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator =(VertexInputAttributeDescription const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963504"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67412 · function

```
VertexInputAttributeDescription & VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator =(VkVertexInputAttributeDescription const & rhs)
```

Границы Ctags · строки 67412–67416

```
67414 Записывает в *this значение *reinterpret_cast<VertexInputAttributeDescription const *>( &rhs )
67415 Возвращает *this
```

<a id="sym-1963505"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::setLocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67419 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription & VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::setLocation(uint32_t location_)
```

Границы Ctags · строки 67419–67423

```
67421 Записывает в location значение location_
67422 Возвращает *this
```

<a id="sym-1963506"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::setLocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67425 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription && VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::setLocation(uint32_t location_)
```

Границы Ctags · строки 67425–67429

```
67427 Записывает в location значение location_
67428 Возвращает std::move( *this )
```

<a id="sym-1963507"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::setBinding

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67431 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription & VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::setBinding(uint32_t binding_)
```

Границы Ctags · строки 67431–67435

```
67433 Записывает в binding значение binding_
67434 Возвращает *this
```

<a id="sym-1963508"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::setBinding

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67437 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription && VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::setBinding(uint32_t binding_)
```

Границы Ctags · строки 67437–67441

```
67439 Записывает в binding значение binding_
67440 Возвращает std::move( *this )
```

<a id="sym-1963509"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67443 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription & VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::setFormat(Format format_)
```

Границы Ctags · строки 67443–67447

```
67445 Записывает в format значение format_
67446 Возвращает *this
```

<a id="sym-1963510"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67449 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription && VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::setFormat(Format format_)
```

Границы Ctags · строки 67449–67453

```
67451 Записывает в format значение format_
67452 Возвращает std::move( *this )
```

<a id="sym-1963511"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67455 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription & VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::setOffset(uint32_t offset_)
```

Границы Ctags · строки 67455–67459

```
67457 Записывает в offset значение offset_
67458 Возвращает *this
```

<a id="sym-1963512"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67461 · function

```
VULKAN_HPP_CONSTEXPR_14 VertexInputAttributeDescription && VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::setOffset(uint32_t offset_)
```

Границы Ctags · строки 67461–67465

```
67463 Записывает в offset значение offset_
67464 Возвращает std::move( *this )
```

<a id="sym-1963513"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator VkVertexInputAttributeDescription const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67468 · function

```
VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator VkVertexInputAttributeDescription const&() const
```

Границы Ctags · строки 67468–67471

```
67470 Возвращает *reinterpret_cast<const VkVertexInputAttributeDescription *>( this )
```

<a id="sym-1963514"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator VkVertexInputAttributeDescription&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67473 · function

```
VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator VkVertexInputAttributeDescription&()
```

Границы Ctags · строки 67473–67476

```
67475 Возвращает *reinterpret_cast<VkVertexInputAttributeDescription *>( this )
```

<a id="sym-1963515"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator VkVertexInputAttributeDescription const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67478 · function

```
VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator VkVertexInputAttributeDescription const*() const
```

Границы Ctags · строки 67478–67481

```
67480 Возвращает reinterpret_cast<const VkVertexInputAttributeDescription *>( this )
```

<a id="sym-1963516"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator VkVertexInputAttributeDescription*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67483 · function

```
VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator VkVertexInputAttributeDescription*()
```

Границы Ctags · строки 67483–67486

```
67485 Возвращает reinterpret_cast<VkVertexInputAttributeDescription *>( this )
```

<a id="sym-1963517"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67489 · function

```
std::tuple<uint32_t const &,uint32_t const &,Format const &,uint32_t const &> VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::reflect() const
```

Возвращает результат std::tie с аргументами  location, binding, format, offset . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 67489–67492

```
67491 Возвращает std::tie( location, binding, format, offset )
```

<a id="sym-1963518"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67496 · prototype

```
auto VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator <=>(VertexInputAttributeDescription const &) const
```

Явное объявление · строки 67496–67496

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963519"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67498 · function

```
bool VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator ==(VertexInputAttributeDescription const & rhs) const
```

AST · строки 67498–67505

```
67500 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
67501   Возвращает this->reflect() == rhs.reflect()
67502   Ветка препроцессора — # else
67503     Возвращает ( location == rhs.location ) && ( binding == rhs.binding ) && ( format == rhs.format ) && ( offset == rhs.offset )
```

<a id="sym-1963520"></a>

## VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67507 · function

```
bool VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription::operator !=(VertexInputAttributeDescription const & rhs) const
```

AST · строки 67507–67510

```
67509 Возвращает !operator==( rhs )
```

<a id="sym-1963521"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::PipelineVertexInputStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67538 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::PipelineVertexInputStateCreateInfo(PipelineVertexInputStateCreateFlags flags_={},uint32_t vertexBindingDescriptionCount_={},const VertexInputBindingDescription * pVertexBindingDescriptions_={},uint32_t vertexAttributeDescriptionCount_={},const VertexInputAttributeDescription * pVertexAttributeDescriptions_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 67538–67551

```
67550 Пустое тело функции.
```

<a id="sym-1963522"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::PipelineVertexInputStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67553 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::PipelineVertexInputStateCreateInfo(PipelineVertexInputStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963523"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::PipelineVertexInputStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67555 · function

```
VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::PipelineVertexInputStateCreateInfo(VkPipelineVertexInputStateCreateInfo const & rhs)
```

AST · строки 67555–67558

```
67556 Инициализирует — : PipelineVertexInputStateCreateInfo( *reinterpret_cast<PipelineVertexInputStateCreateInfo const *>( &rhs ) )
67557 Пустое тело функции.
```

<a id="sym-1963524"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::PipelineVertexInputStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67561 · function

```
VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::PipelineVertexInputStateCreateInfo(PipelineVertexInputStateCreateFlags flags_,ArrayProxyNoTemporaries<const VertexInputBindingDescription> const & vertexBindingDescriptions_,ArrayProxyNoTemporaries<const VertexInputAttributeDescription> const & vertexAttributeDescriptions_={},const void * pNext_=nullptr)
```

AST · строки 67561–67572

```
67565 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , vertexBindingDescriptionCount( static_cast<uint32_t>( vertexBindingDescriptions_.size() ) ) , pVertexBindingDescriptions( vertexBindingDescriptions_.data() ) , vertexAttributeDescriptionCount( static_cast<uint32_t>( vertexAttributeDescriptions_.size() ) ) , pVertexAttributeDescriptions( vertexAttributeDescriptions_.data() )
67571 Пустое тело функции.
```

<a id="sym-1963525"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67575 · prototype

```
PipelineVertexInputStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator =(PipelineVertexInputStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963526"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67578 · function

```
PipelineVertexInputStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator =(VkPipelineVertexInputStateCreateInfo const & rhs)
```

Границы Ctags · строки 67578–67582

```
67580 Записывает в *this значение *reinterpret_cast<PipelineVertexInputStateCreateInfo const *>( &rhs )
67581 Возвращает *this
```

<a id="sym-1963527"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67585 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineVertexInputStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 67585–67589

```
67587 Записывает в pNext значение pNext_
67588 Возвращает *this
```

<a id="sym-1963528"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67591 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineVertexInputStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 67591–67595

```
67593 Записывает в pNext значение pNext_
67594 Возвращает std::move( *this )
```

<a id="sym-1963529"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67597 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineVertexInputStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setFlags(PipelineVertexInputStateCreateFlags flags_)
```

Границы Ctags · строки 67597–67601

```
67599 Записывает в flags значение flags_
67600 Возвращает *this
```

<a id="sym-1963530"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67603 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineVertexInputStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setFlags(PipelineVertexInputStateCreateFlags flags_)
```

Границы Ctags · строки 67603–67607

```
67605 Записывает в flags значение flags_
67606 Возвращает std::move( *this )
```

<a id="sym-1963531"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setVertexBindingDescriptionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67609 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineVertexInputStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setVertexBindingDescriptionCount(uint32_t vertexBindingDescriptionCount_)
```

Границы Ctags · строки 67609–67614

```
67612 Записывает в vertexBindingDescriptionCount значение vertexBindingDescriptionCount_
67613 Возвращает *this
```

<a id="sym-1963532"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setVertexBindingDescriptionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67616 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineVertexInputStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setVertexBindingDescriptionCount(uint32_t vertexBindingDescriptionCount_)
```

Границы Ctags · строки 67616–67621

```
67619 Записывает в vertexBindingDescriptionCount значение vertexBindingDescriptionCount_
67620 Возвращает std::move( *this )
```

<a id="sym-1963533"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setPVertexBindingDescriptions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67624 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineVertexInputStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setPVertexBindingDescriptions(const VertexInputBindingDescription * pVertexBindingDescriptions_)
```

AST · строки 67624–67629

```
67627 Записывает в pVertexBindingDescriptions значение pVertexBindingDescriptions_
67628 Возвращает *this
```

<a id="sym-1963534"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setPVertexBindingDescriptions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67632 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineVertexInputStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setPVertexBindingDescriptions(const VertexInputBindingDescription * pVertexBindingDescriptions_)
```

AST · строки 67632–67637

```
67635 Записывает в pVertexBindingDescriptions значение pVertexBindingDescriptions_
67636 Возвращает std::move( *this )
```

<a id="sym-1963535"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setVertexBindingDescriptions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67641 · function

```
PipelineVertexInputStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setVertexBindingDescriptions(ArrayProxyNoTemporaries<const VertexInputBindingDescription> const & vertexBindingDescriptions_)
```

AST · строки 67641–67646

```
67643 Записывает в vertexBindingDescriptionCount значение static_cast<uint32_t>( vertexBindingDescriptions_.size() )
67644 Записывает в pVertexBindingDescriptions значение vertexBindingDescriptions_.data()
67645 Возвращает *this
```

<a id="sym-1963536"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setVertexAttributeDescriptionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67649 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineVertexInputStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setVertexAttributeDescriptionCount(uint32_t vertexAttributeDescriptionCount_)
```

Границы Ctags · строки 67649–67654

```
67652 Записывает в vertexAttributeDescriptionCount значение vertexAttributeDescriptionCount_
67653 Возвращает *this
```

<a id="sym-1963537"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setVertexAttributeDescriptionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67656 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineVertexInputStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setVertexAttributeDescriptionCount(uint32_t vertexAttributeDescriptionCount_)
```

Границы Ctags · строки 67656–67661

```
67659 Записывает в vertexAttributeDescriptionCount значение vertexAttributeDescriptionCount_
67660 Возвращает std::move( *this )
```

<a id="sym-1963538"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setPVertexAttributeDescriptions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67664 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineVertexInputStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setPVertexAttributeDescriptions(const VertexInputAttributeDescription * pVertexAttributeDescriptions_)
```

AST · строки 67664–67669

```
67667 Записывает в pVertexAttributeDescriptions значение pVertexAttributeDescriptions_
67668 Возвращает *this
```

<a id="sym-1963539"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setPVertexAttributeDescriptions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67672 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineVertexInputStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setPVertexAttributeDescriptions(const VertexInputAttributeDescription * pVertexAttributeDescriptions_)
```

AST · строки 67672–67677

```
67675 Записывает в pVertexAttributeDescriptions значение pVertexAttributeDescriptions_
67676 Возвращает std::move( *this )
```

<a id="sym-1963540"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setVertexAttributeDescriptions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67681 · function

```
PipelineVertexInputStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::setVertexAttributeDescriptions(ArrayProxyNoTemporaries<const VertexInputAttributeDescription> const & vertexAttributeDescriptions_)
```

AST · строки 67681–67686

```
67683 Записывает в vertexAttributeDescriptionCount значение static_cast<uint32_t>( vertexAttributeDescriptions_.size() )
67684 Записывает в pVertexAttributeDescriptions значение vertexAttributeDescriptions_.data()
67685 Возвращает *this
```

<a id="sym-1963541"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator VkPipelineVertexInputStateCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67690 · function

```
VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator VkPipelineVertexInputStateCreateInfo const&() const
```

Границы Ctags · строки 67690–67693

```
67692 Возвращает *reinterpret_cast<const VkPipelineVertexInputStateCreateInfo *>( this )
```

<a id="sym-1963542"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator VkPipelineVertexInputStateCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67695 · function

```
VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator VkPipelineVertexInputStateCreateInfo&()
```

Границы Ctags · строки 67695–67698

```
67697 Возвращает *reinterpret_cast<VkPipelineVertexInputStateCreateInfo *>( this )
```

<a id="sym-1963543"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator VkPipelineVertexInputStateCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67700 · function

```
VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator VkPipelineVertexInputStateCreateInfo const*() const
```

Границы Ctags · строки 67700–67703

```
67702 Возвращает reinterpret_cast<const VkPipelineVertexInputStateCreateInfo *>( this )
```

<a id="sym-1963544"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator VkPipelineVertexInputStateCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67705 · function

```
VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator VkPipelineVertexInputStateCreateInfo*()
```

Границы Ctags · строки 67705–67708

```
67707 Возвращает reinterpret_cast<VkPipelineVertexInputStateCreateInfo *>( this )
```

<a id="sym-1963545"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67718 · function

```
VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, vertexBindingDescriptionCount, pVertexBindingDescriptions, vertexAttributeDescriptionCount, pVertexAttributeDescriptions . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67718–67722

```
67720 Возвращает std::tie( sType, pNext, flags, vertexBindingDescriptionCount, pVertexBindingDescriptions, vertexAttributeDescriptionCount, pVertexAttributeDescriptions )
```

<a id="sym-1963546"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67726 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator <=>(PipelineVertexInputStateCreateInfo const &) const
```

Явное объявление · строки 67726–67726

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963547"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67728 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator ==(PipelineVertexInputStateCreateInfo const & rhs) const
```

AST · строки 67728–67737

```
67730 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
67731   Возвращает this->reflect() == rhs.reflect()
67732   Ветка препроцессора — # else
67733     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( vertexBindingDescriptionCount == rhs.vertexBindingDescriptionCount ) && ( pVertexBindingDescriptions == rhs.pVertexBindingDescriptions ) && ( vertexAttributeDescriptionCount == rhs.vertexAttributeDescriptionCount ) && ( pVertexAttributeDescriptions == rhs.pVertexAttributeDescriptions )
```

<a id="sym-1963548"></a>

## VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67739 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo::operator !=(PipelineVertexInputStateCreateInfo const & rhs) const
```

AST · строки 67739–67742

```
67741 Возвращает !operator==( rhs )
```

<a id="sym-1963549"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::PipelineInputAssemblyStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67779 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::PipelineInputAssemblyStateCreateInfo(PipelineInputAssemblyStateCreateFlags flags_={},PrimitiveTopology topology_=PrimitiveTopology::ePointList,Bool32 primitiveRestartEnable_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 67779–67788

```
67787 Пустое тело функции.
```

<a id="sym-1963550"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::PipelineInputAssemblyStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67790 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::PipelineInputAssemblyStateCreateInfo(PipelineInputAssemblyStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963551"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::PipelineInputAssemblyStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67792 · function

```
VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::PipelineInputAssemblyStateCreateInfo(VkPipelineInputAssemblyStateCreateInfo const & rhs)
```

AST · строки 67792–67795

```
67793 Инициализирует — : PipelineInputAssemblyStateCreateInfo( *reinterpret_cast<PipelineInputAssemblyStateCreateInfo const *>( &rhs ) )
67794 Пустое тело функции.
```

<a id="sym-1963552"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67797 · prototype

```
PipelineInputAssemblyStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator =(PipelineInputAssemblyStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963553"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67800 · function

```
PipelineInputAssemblyStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator =(VkPipelineInputAssemblyStateCreateInfo const & rhs)
```

Границы Ctags · строки 67800–67804

```
67802 Записывает в *this значение *reinterpret_cast<PipelineInputAssemblyStateCreateInfo const *>( &rhs )
67803 Возвращает *this
```

<a id="sym-1963554"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67807 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineInputAssemblyStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 67807–67811

```
67809 Записывает в pNext значение pNext_
67810 Возвращает *this
```

<a id="sym-1963555"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67813 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineInputAssemblyStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 67813–67817

```
67815 Записывает в pNext значение pNext_
67816 Возвращает std::move( *this )
```

<a id="sym-1963556"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67819 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineInputAssemblyStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::setFlags(PipelineInputAssemblyStateCreateFlags flags_)
```

Границы Ctags · строки 67819–67823

```
67821 Записывает в flags значение flags_
67822 Возвращает *this
```

<a id="sym-1963557"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67825 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineInputAssemblyStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::setFlags(PipelineInputAssemblyStateCreateFlags flags_)
```

Границы Ctags · строки 67825–67829

```
67827 Записывает в flags значение flags_
67828 Возвращает std::move( *this )
```

<a id="sym-1963558"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::setTopology

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67831 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineInputAssemblyStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::setTopology(PrimitiveTopology topology_)
```

Границы Ctags · строки 67831–67835

```
67833 Записывает в topology значение topology_
67834 Возвращает *this
```

<a id="sym-1963559"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::setTopology

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67837 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineInputAssemblyStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::setTopology(PrimitiveTopology topology_)
```

Границы Ctags · строки 67837–67841

```
67839 Записывает в topology значение topology_
67840 Возвращает std::move( *this )
```

<a id="sym-1963560"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::setPrimitiveRestartEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67843 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineInputAssemblyStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::setPrimitiveRestartEnable(Bool32 primitiveRestartEnable_)
```

Границы Ctags · строки 67843–67847

```
67845 Записывает в primitiveRestartEnable значение primitiveRestartEnable_
67846 Возвращает *this
```

<a id="sym-1963561"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::setPrimitiveRestartEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67849 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineInputAssemblyStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::setPrimitiveRestartEnable(Bool32 primitiveRestartEnable_)
```

Границы Ctags · строки 67849–67853

```
67851 Записывает в primitiveRestartEnable значение primitiveRestartEnable_
67852 Возвращает std::move( *this )
```

<a id="sym-1963562"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator VkPipelineInputAssemblyStateCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67856 · function

```
VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator VkPipelineInputAssemblyStateCreateInfo const&() const
```

Границы Ctags · строки 67856–67859

```
67858 Возвращает *reinterpret_cast<const VkPipelineInputAssemblyStateCreateInfo *>( this )
```

<a id="sym-1963563"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator VkPipelineInputAssemblyStateCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67861 · function

```
VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator VkPipelineInputAssemblyStateCreateInfo&()
```

Границы Ctags · строки 67861–67864

```
67863 Возвращает *reinterpret_cast<VkPipelineInputAssemblyStateCreateInfo *>( this )
```

<a id="sym-1963564"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator VkPipelineInputAssemblyStateCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67866 · function

```
VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator VkPipelineInputAssemblyStateCreateInfo const*() const
```

Границы Ctags · строки 67866–67869

```
67868 Возвращает reinterpret_cast<const VkPipelineInputAssemblyStateCreateInfo *>( this )
```

<a id="sym-1963565"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator VkPipelineInputAssemblyStateCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67871 · function

```
VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator VkPipelineInputAssemblyStateCreateInfo*()
```

Границы Ctags · строки 67871–67874

```
67873 Возвращает reinterpret_cast<VkPipelineInputAssemblyStateCreateInfo *>( this )
```

<a id="sym-1963566"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67878 · function

```
std::tuple<StructureType const &,const void * const &,PipelineInputAssemblyStateCreateFlags const &,PrimitiveTopology const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, topology, primitiveRestartEnable . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67878–67881

```
67880 Возвращает std::tie( sType, pNext, flags, topology, primitiveRestartEnable )
```

<a id="sym-1963567"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67885 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator <=>(PipelineInputAssemblyStateCreateInfo const &) const
```

Явное объявление · строки 67885–67885

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963568"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67887 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator ==(PipelineInputAssemblyStateCreateInfo const & rhs) const
```

AST · строки 67887–67895

```
67889 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
67890   Возвращает this->reflect() == rhs.reflect()
67891   Ветка препроцессора — # else
67892     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( topology == rhs.topology ) && ( primitiveRestartEnable == rhs.primitiveRestartEnable )
```

<a id="sym-1963569"></a>

## VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67897 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo::operator !=(PipelineInputAssemblyStateCreateInfo const & rhs) const
```

AST · строки 67897–67900

```
67899 Возвращает !operator==( rhs )
```

<a id="sym-1963570"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::PipelineTessellationStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67935 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::PipelineTessellationStateCreateInfo(PipelineTessellationStateCreateFlags flags_={},uint32_t patchControlPoints_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 67935–67942

```
67941 Пустое тело функции.
```

<a id="sym-1963571"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::PipelineTessellationStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67944 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::PipelineTessellationStateCreateInfo(PipelineTessellationStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963572"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::PipelineTessellationStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67946 · function

```
VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::PipelineTessellationStateCreateInfo(VkPipelineTessellationStateCreateInfo const & rhs)
```

AST · строки 67946–67949

```
67947 Инициализирует — : PipelineTessellationStateCreateInfo( *reinterpret_cast<PipelineTessellationStateCreateInfo const *>( &rhs ) )
67948 Пустое тело функции.
```

<a id="sym-1963573"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67951 · prototype

```
PipelineTessellationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator =(PipelineTessellationStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963574"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67954 · function

```
PipelineTessellationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator =(VkPipelineTessellationStateCreateInfo const & rhs)
```

Границы Ctags · строки 67954–67958

```
67956 Записывает в *this значение *reinterpret_cast<PipelineTessellationStateCreateInfo const *>( &rhs )
67957 Возвращает *this
```

<a id="sym-1963575"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67961 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineTessellationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 67961–67965

```
67963 Записывает в pNext значение pNext_
67964 Возвращает *this
```

<a id="sym-1963576"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67967 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineTessellationStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 67967–67971

```
67969 Записывает в pNext значение pNext_
67970 Возвращает std::move( *this )
```

<a id="sym-1963577"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67973 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineTessellationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::setFlags(PipelineTessellationStateCreateFlags flags_)
```

Границы Ctags · строки 67973–67977

```
67975 Записывает в flags значение flags_
67976 Возвращает *this
```

<a id="sym-1963578"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67979 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineTessellationStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::setFlags(PipelineTessellationStateCreateFlags flags_)
```

Границы Ctags · строки 67979–67983

```
67981 Записывает в flags значение flags_
67982 Возвращает std::move( *this )
```

<a id="sym-1963579"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::setPatchControlPoints

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67985 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineTessellationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::setPatchControlPoints(uint32_t patchControlPoints_)
```

Границы Ctags · строки 67985–67989

```
67987 Записывает в patchControlPoints значение patchControlPoints_
67988 Возвращает *this
```

<a id="sym-1963580"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::setPatchControlPoints

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67991 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineTessellationStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::setPatchControlPoints(uint32_t patchControlPoints_)
```

Границы Ctags · строки 67991–67995

```
67993 Записывает в patchControlPoints значение patchControlPoints_
67994 Возвращает std::move( *this )
```

<a id="sym-1963581"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator VkPipelineTessellationStateCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 67998 · function

```
VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator VkPipelineTessellationStateCreateInfo const&() const
```

Границы Ctags · строки 67998–68001

```
68000 Возвращает *reinterpret_cast<const VkPipelineTessellationStateCreateInfo *>( this )
```

<a id="sym-1963582"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator VkPipelineTessellationStateCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68003 · function

```
VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator VkPipelineTessellationStateCreateInfo&()
```

Границы Ctags · строки 68003–68006

```
68005 Возвращает *reinterpret_cast<VkPipelineTessellationStateCreateInfo *>( this )
```

<a id="sym-1963583"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator VkPipelineTessellationStateCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68008 · function

```
VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator VkPipelineTessellationStateCreateInfo const*() const
```

Границы Ctags · строки 68008–68011

```
68010 Возвращает reinterpret_cast<const VkPipelineTessellationStateCreateInfo *>( this )
```

<a id="sym-1963584"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator VkPipelineTessellationStateCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68013 · function

```
VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator VkPipelineTessellationStateCreateInfo*()
```

Границы Ctags · строки 68013–68016

```
68015 Возвращает reinterpret_cast<VkPipelineTessellationStateCreateInfo *>( this )
```

<a id="sym-1963585"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68019 · function

```
std::tuple<StructureType const &,const void * const &,PipelineTessellationStateCreateFlags const &,uint32_t const &> VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, patchControlPoints . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 68019–68022

```
68021 Возвращает std::tie( sType, pNext, flags, patchControlPoints )
```

<a id="sym-1963586"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68026 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator <=>(PipelineTessellationStateCreateInfo const &) const
```

Явное объявление · строки 68026–68026

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963587"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68028 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator ==(PipelineTessellationStateCreateInfo const & rhs) const
```

AST · строки 68028–68035

```
68030 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
68031   Возвращает this->reflect() == rhs.reflect()
68032   Ветка препроцессора — # else
68033     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( patchControlPoints == rhs.patchControlPoints )
```

<a id="sym-1963588"></a>

## VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68037 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo::operator !=(PipelineTessellationStateCreateInfo const & rhs) const
```

AST · строки 68037–68040

```
68039 Возвращает !operator==( rhs )
```

<a id="sym-1963589"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::PipelineViewportStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68074 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::PipelineViewportStateCreateInfo(PipelineViewportStateCreateFlags flags_={},uint32_t viewportCount_={},const Viewport * pViewports_={},uint32_t scissorCount_={},const Rect2D * pScissors_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 68074–68087

```
68086 Пустое тело функции.
```

<a id="sym-1963590"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::PipelineViewportStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68089 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::PipelineViewportStateCreateInfo(PipelineViewportStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963591"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::PipelineViewportStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68091 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::PipelineViewportStateCreateInfo(VkPipelineViewportStateCreateInfo const & rhs)
```

AST · строки 68091–68094

```
68092 Инициализирует — : PipelineViewportStateCreateInfo( *reinterpret_cast<PipelineViewportStateCreateInfo const *>( &rhs ) )
68093 Пустое тело функции.
```

<a id="sym-1963592"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::PipelineViewportStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68097 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::PipelineViewportStateCreateInfo(PipelineViewportStateCreateFlags flags_,ArrayProxyNoTemporaries<const Viewport> const & viewports_,ArrayProxyNoTemporaries<const Rect2D> const & scissors_={},const void * pNext_=nullptr)
```

AST · строки 68097–68108

```
68101 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , viewportCount( static_cast<uint32_t>( viewports_.size() ) ) , pViewports( viewports_.data() ) , scissorCount( static_cast<uint32_t>( scissors_.size() ) ) , pScissors( scissors_.data() )
68107 Пустое тело функции.
```

<a id="sym-1963593"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68111 · prototype

```
PipelineViewportStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator =(PipelineViewportStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963594"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68114 · function

```
PipelineViewportStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator =(VkPipelineViewportStateCreateInfo const & rhs)
```

Границы Ctags · строки 68114–68118

```
68116 Записывает в *this значение *reinterpret_cast<PipelineViewportStateCreateInfo const *>( &rhs )
68117 Возвращает *this
```

<a id="sym-1963595"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68121 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 68121–68125

```
68123 Записывает в pNext значение pNext_
68124 Возвращает *this
```

<a id="sym-1963596"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68127 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 68127–68131

```
68129 Записывает в pNext значение pNext_
68130 Возвращает std::move( *this )
```

<a id="sym-1963597"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68133 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setFlags(PipelineViewportStateCreateFlags flags_)
```

Границы Ctags · строки 68133–68137

```
68135 Записывает в flags значение flags_
68136 Возвращает *this
```

<a id="sym-1963598"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68139 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setFlags(PipelineViewportStateCreateFlags flags_)
```

Границы Ctags · строки 68139–68143

```
68141 Записывает в flags значение flags_
68142 Возвращает std::move( *this )
```

<a id="sym-1963599"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setViewportCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68145 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setViewportCount(uint32_t viewportCount_)
```

Границы Ctags · строки 68145–68149

```
68147 Записывает в viewportCount значение viewportCount_
68148 Возвращает *this
```

<a id="sym-1963600"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setViewportCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68151 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setViewportCount(uint32_t viewportCount_)
```

Границы Ctags · строки 68151–68155

```
68153 Записывает в viewportCount значение viewportCount_
68154 Возвращает std::move( *this )
```

<a id="sym-1963601"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setPViewports

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68157 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setPViewports(const Viewport * pViewports_)
```

Границы Ctags · строки 68157–68161

```
68159 Записывает в pViewports значение pViewports_
68160 Возвращает *this
```

<a id="sym-1963602"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setPViewports

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68163 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setPViewports(const Viewport * pViewports_)
```

Границы Ctags · строки 68163–68167

```
68165 Записывает в pViewports значение pViewports_
68166 Возвращает std::move( *this )
```

<a id="sym-1963603"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setViewports

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68170 · function

```
PipelineViewportStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setViewports(ArrayProxyNoTemporaries<const Viewport> const & viewports_)
```

Границы Ctags · строки 68170–68175

```
68172 Записывает в viewportCount значение static_cast<uint32_t>( viewports_.size() )
68173 Записывает в pViewports значение viewports_.data()
68174 Возвращает *this
```

<a id="sym-1963604"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setScissorCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68178 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setScissorCount(uint32_t scissorCount_)
```

Границы Ctags · строки 68178–68182

```
68180 Записывает в scissorCount значение scissorCount_
68181 Возвращает *this
```

<a id="sym-1963605"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setScissorCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68184 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setScissorCount(uint32_t scissorCount_)
```

Границы Ctags · строки 68184–68188

```
68186 Записывает в scissorCount значение scissorCount_
68187 Возвращает std::move( *this )
```

<a id="sym-1963606"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setPScissors

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68190 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setPScissors(const Rect2D * pScissors_)
```

Границы Ctags · строки 68190–68194

```
68192 Записывает в pScissors значение pScissors_
68193 Возвращает *this
```

<a id="sym-1963607"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setPScissors

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68196 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setPScissors(const Rect2D * pScissors_)
```

Границы Ctags · строки 68196–68200

```
68198 Записывает в pScissors значение pScissors_
68199 Возвращает std::move( *this )
```

<a id="sym-1963608"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setScissors

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68203 · function

```
PipelineViewportStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::setScissors(ArrayProxyNoTemporaries<const Rect2D> const & scissors_)
```

Границы Ctags · строки 68203–68208

```
68205 Записывает в scissorCount значение static_cast<uint32_t>( scissors_.size() )
68206 Записывает в pScissors значение scissors_.data()
68207 Возвращает *this
```

<a id="sym-1963609"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator VkPipelineViewportStateCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68212 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator VkPipelineViewportStateCreateInfo const&() const
```

Границы Ctags · строки 68212–68215

```
68214 Возвращает *reinterpret_cast<const VkPipelineViewportStateCreateInfo *>( this )
```

<a id="sym-1963610"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator VkPipelineViewportStateCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68217 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator VkPipelineViewportStateCreateInfo&()
```

Границы Ctags · строки 68217–68220

```
68219 Возвращает *reinterpret_cast<VkPipelineViewportStateCreateInfo *>( this )
```

<a id="sym-1963611"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator VkPipelineViewportStateCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68222 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator VkPipelineViewportStateCreateInfo const*() const
```

Границы Ctags · строки 68222–68225

```
68224 Возвращает reinterpret_cast<const VkPipelineViewportStateCreateInfo *>( this )
```

<a id="sym-1963612"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator VkPipelineViewportStateCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68227 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator VkPipelineViewportStateCreateInfo*()
```

Границы Ctags · строки 68227–68230

```
68229 Возвращает reinterpret_cast<VkPipelineViewportStateCreateInfo *>( this )
```

<a id="sym-1963613"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68240 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, viewportCount, pViewports, scissorCount, pScissors . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68240–68243

```
68242 Возвращает std::tie( sType, pNext, flags, viewportCount, pViewports, scissorCount, pScissors )
```

<a id="sym-1963614"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68247 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator <=>(PipelineViewportStateCreateInfo const &) const
```

Явное объявление · строки 68247–68247

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963615"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68249 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator ==(PipelineViewportStateCreateInfo const & rhs) const
```

AST · строки 68249–68257

```
68251 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
68252   Возвращает this->reflect() == rhs.reflect()
68253   Ветка препроцессора — # else
68254     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( viewportCount == rhs.viewportCount ) && ( pViewports == rhs.pViewports ) && ( scissorCount == rhs.scissorCount ) && ( pScissors == rhs.pScissors )
```

<a id="sym-1963616"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68259 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo::operator !=(PipelineViewportStateCreateInfo const & rhs) const
```

AST · строки 68259–68262

```
68261 Возвращает !operator==( rhs )
```

<a id="sym-1963617"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::PipelineRasterizationStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68299 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::PipelineRasterizationStateCreateInfo(PipelineRasterizationStateCreateFlags flags_={},Bool32 depthClampEnable_={},Bool32 rasterizerDiscardEnable_={},PolygonMode polygonMode_=PolygonMode::eFill,CullModeFlags cullMode_={},FrontFace frontFace_=FrontFace::eCounterClockwise,Bool32 depthBiasEnable_={},float depthBiasConstantFactor_={},float depthBiasClamp_={},float depthBiasSlopeFactor_={},float lineWidth_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 68299–68324

```
68323 Пустое тело функции.
```

<a id="sym-1963618"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::PipelineRasterizationStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68326 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::PipelineRasterizationStateCreateInfo(PipelineRasterizationStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963619"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::PipelineRasterizationStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68328 · function

```
VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::PipelineRasterizationStateCreateInfo(VkPipelineRasterizationStateCreateInfo const & rhs)
```

AST · строки 68328–68331

```
68329 Инициализирует — : PipelineRasterizationStateCreateInfo( *reinterpret_cast<PipelineRasterizationStateCreateInfo const *>( &rhs ) )
68330 Пустое тело функции.
```

<a id="sym-1963620"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68333 · prototype

```
PipelineRasterizationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator =(PipelineRasterizationStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963621"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68336 · function

```
PipelineRasterizationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator =(VkPipelineRasterizationStateCreateInfo const & rhs)
```

Границы Ctags · строки 68336–68340

```
68338 Записывает в *this значение *reinterpret_cast<PipelineRasterizationStateCreateInfo const *>( &rhs )
68339 Возвращает *this
```

<a id="sym-1963622"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68343 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 68343–68347

```
68345 Записывает в pNext значение pNext_
68346 Возвращает *this
```

<a id="sym-1963623"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68349 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 68349–68353

```
68351 Записывает в pNext значение pNext_
68352 Возвращает std::move( *this )
```

<a id="sym-1963624"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68355 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setFlags(PipelineRasterizationStateCreateFlags flags_)
```

Границы Ctags · строки 68355–68359

```
68357 Записывает в flags значение flags_
68358 Возвращает *this
```

<a id="sym-1963625"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68361 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setFlags(PipelineRasterizationStateCreateFlags flags_)
```

Границы Ctags · строки 68361–68365

```
68363 Записывает в flags значение flags_
68364 Возвращает std::move( *this )
```

<a id="sym-1963626"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthClampEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68367 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthClampEnable(Bool32 depthClampEnable_)
```

Границы Ctags · строки 68367–68371

```
68369 Записывает в depthClampEnable значение depthClampEnable_
68370 Возвращает *this
```

<a id="sym-1963627"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthClampEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68373 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthClampEnable(Bool32 depthClampEnable_)
```

Границы Ctags · строки 68373–68377

```
68375 Записывает в depthClampEnable значение depthClampEnable_
68376 Возвращает std::move( *this )
```

<a id="sym-1963628"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setRasterizerDiscardEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68379 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setRasterizerDiscardEnable(Bool32 rasterizerDiscardEnable_)
```

Границы Ctags · строки 68379–68383

```
68381 Записывает в rasterizerDiscardEnable значение rasterizerDiscardEnable_
68382 Возвращает *this
```

<a id="sym-1963629"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setRasterizerDiscardEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68385 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setRasterizerDiscardEnable(Bool32 rasterizerDiscardEnable_)
```

Границы Ctags · строки 68385–68389

```
68387 Записывает в rasterizerDiscardEnable значение rasterizerDiscardEnable_
68388 Возвращает std::move( *this )
```

<a id="sym-1963630"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setPolygonMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68391 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setPolygonMode(PolygonMode polygonMode_)
```

Границы Ctags · строки 68391–68395

```
68393 Записывает в polygonMode значение polygonMode_
68394 Возвращает *this
```

<a id="sym-1963631"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setPolygonMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68397 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setPolygonMode(PolygonMode polygonMode_)
```

Границы Ctags · строки 68397–68401

```
68399 Записывает в polygonMode значение polygonMode_
68400 Возвращает std::move( *this )
```

<a id="sym-1963632"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setCullMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68403 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setCullMode(CullModeFlags cullMode_)
```

Границы Ctags · строки 68403–68407

```
68405 Записывает в cullMode значение cullMode_
68406 Возвращает *this
```

<a id="sym-1963633"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setCullMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68409 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setCullMode(CullModeFlags cullMode_)
```

Границы Ctags · строки 68409–68413

```
68411 Записывает в cullMode значение cullMode_
68412 Возвращает std::move( *this )
```

<a id="sym-1963634"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setFrontFace

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68415 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setFrontFace(FrontFace frontFace_)
```

Границы Ctags · строки 68415–68419

```
68417 Записывает в frontFace значение frontFace_
68418 Возвращает *this
```

<a id="sym-1963635"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setFrontFace

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68421 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setFrontFace(FrontFace frontFace_)
```

Границы Ctags · строки 68421–68425

```
68423 Записывает в frontFace значение frontFace_
68424 Возвращает std::move( *this )
```

<a id="sym-1963636"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthBiasEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68427 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthBiasEnable(Bool32 depthBiasEnable_)
```

Границы Ctags · строки 68427–68431

```
68429 Записывает в depthBiasEnable значение depthBiasEnable_
68430 Возвращает *this
```

<a id="sym-1963637"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthBiasEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68433 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthBiasEnable(Bool32 depthBiasEnable_)
```

Границы Ctags · строки 68433–68437

```
68435 Записывает в depthBiasEnable значение depthBiasEnable_
68436 Возвращает std::move( *this )
```

<a id="sym-1963638"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthBiasConstantFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68439 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthBiasConstantFactor(float depthBiasConstantFactor_)
```

Границы Ctags · строки 68439–68443

```
68441 Записывает в depthBiasConstantFactor значение depthBiasConstantFactor_
68442 Возвращает *this
```

<a id="sym-1963639"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthBiasConstantFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68445 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthBiasConstantFactor(float depthBiasConstantFactor_)
```

Границы Ctags · строки 68445–68449

```
68447 Записывает в depthBiasConstantFactor значение depthBiasConstantFactor_
68448 Возвращает std::move( *this )
```

<a id="sym-1963640"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthBiasClamp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68451 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthBiasClamp(float depthBiasClamp_)
```

Границы Ctags · строки 68451–68455

```
68453 Записывает в depthBiasClamp значение depthBiasClamp_
68454 Возвращает *this
```

<a id="sym-1963641"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthBiasClamp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68457 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthBiasClamp(float depthBiasClamp_)
```

Границы Ctags · строки 68457–68461

```
68459 Записывает в depthBiasClamp значение depthBiasClamp_
68460 Возвращает std::move( *this )
```

<a id="sym-1963642"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthBiasSlopeFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68463 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthBiasSlopeFactor(float depthBiasSlopeFactor_)
```

Границы Ctags · строки 68463–68467

```
68465 Записывает в depthBiasSlopeFactor значение depthBiasSlopeFactor_
68466 Возвращает *this
```

<a id="sym-1963643"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthBiasSlopeFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68469 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setDepthBiasSlopeFactor(float depthBiasSlopeFactor_)
```

Границы Ctags · строки 68469–68473

```
68471 Записывает в depthBiasSlopeFactor значение depthBiasSlopeFactor_
68472 Возвращает std::move( *this )
```

<a id="sym-1963644"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setLineWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68475 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setLineWidth(float lineWidth_)
```

Границы Ctags · строки 68475–68479

```
68477 Записывает в lineWidth значение lineWidth_
68478 Возвращает *this
```

<a id="sym-1963645"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setLineWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68481 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineRasterizationStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::setLineWidth(float lineWidth_)
```

Границы Ctags · строки 68481–68485

```
68483 Записывает в lineWidth значение lineWidth_
68484 Возвращает std::move( *this )
```

<a id="sym-1963646"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator VkPipelineRasterizationStateCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68488 · function

```
VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator VkPipelineRasterizationStateCreateInfo const&() const
```

Границы Ctags · строки 68488–68491

```
68490 Возвращает *reinterpret_cast<const VkPipelineRasterizationStateCreateInfo *>( this )
```

<a id="sym-1963647"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator VkPipelineRasterizationStateCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68493 · function

```
VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator VkPipelineRasterizationStateCreateInfo&()
```

Границы Ctags · строки 68493–68496

```
68495 Возвращает *reinterpret_cast<VkPipelineRasterizationStateCreateInfo *>( this )
```

<a id="sym-1963648"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator VkPipelineRasterizationStateCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68498 · function

```
VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator VkPipelineRasterizationStateCreateInfo const*() const
```

Границы Ctags · строки 68498–68501

```
68500 Возвращает reinterpret_cast<const VkPipelineRasterizationStateCreateInfo *>( this )
```

<a id="sym-1963649"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator VkPipelineRasterizationStateCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68503 · function

```
VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator VkPipelineRasterizationStateCreateInfo*()
```

Границы Ctags · строки 68503–68506

```
68505 Возвращает reinterpret_cast<VkPipelineRasterizationStateCreateInfo *>( this )
```

<a id="sym-1963650"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68522 · function

```
VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, depthClampEnable, rasterizerDiscardEnable, polygonMode, cullMode, frontFace, depthBiasEnable, depthBiasConstantFactor, depthBiasClamp, depthBiasSlopeFactor, lineWidth . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68522–68537

```
68524 Возвращает std::tie( sType, pNext, flags, depthClampEnable, rasterizerDiscardEnable, polygonMode, cullMode, frontFace, depthBiasEnable, depthBiasConstantFactor, depthBiasClamp, depthBiasSlopeFactor, lineWidth )
```

<a id="sym-1963651"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68541 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator <=>(PipelineRasterizationStateCreateInfo const &) const
```

Явное объявление · строки 68541–68541

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963652"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68543 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator ==(PipelineRasterizationStateCreateInfo const & rhs) const
```

AST · строки 68543–68553

```
68545 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
68546   Возвращает this->reflect() == rhs.reflect()
68547   Ветка препроцессора — # else
68548     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( depthClampEnable == rhs.depthClampEnable ) && ( rasterizerDiscardEnable == rhs.rasterizerDiscardEnable ) && ( polygonMode == rhs.polygonMode ) && ( cullMode == rhs.cullMode ) && ( frontFace == rhs.frontFace ) && ( depthBiasEnable == rhs.depthBiasEnable ) && ( depthBiasConstantFactor == rhs.depthBiasConstantFactor ) && ( depthBiasClamp == rhs.depthBiasClamp ) && ( depthBiasSlopeFactor == rhs.depthBiasSlopeFactor ) && ( lineWidth == rhs.lineWidth )
```

<a id="sym-1963653"></a>

## VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68555 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo::operator !=(PipelineRasterizationStateCreateInfo const & rhs) const
```

AST · строки 68555–68558

```
68557 Возвращает !operator==( rhs )
```

<a id="sym-1963654"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::PipelineMultisampleStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68601 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::PipelineMultisampleStateCreateInfo(PipelineMultisampleStateCreateFlags flags_={},SampleCountFlagBits rasterizationSamples_=SampleCountFlagBits::e1,Bool32 sampleShadingEnable_={},float minSampleShading_={},const SampleMask * pSampleMask_={},Bool32 alphaToCoverageEnable_={},Bool32 alphaToOneEnable_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 68601–68618

```
68617 Пустое тело функции.
```

<a id="sym-1963655"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::PipelineMultisampleStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68620 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::PipelineMultisampleStateCreateInfo(PipelineMultisampleStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963656"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::PipelineMultisampleStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68622 · function

```
VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::PipelineMultisampleStateCreateInfo(VkPipelineMultisampleStateCreateInfo const & rhs)
```

AST · строки 68622–68625

```
68623 Инициализирует — : PipelineMultisampleStateCreateInfo( *reinterpret_cast<PipelineMultisampleStateCreateInfo const *>( &rhs ) )
68624 Пустое тело функции.
```

<a id="sym-1963657"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68627 · prototype

```
PipelineMultisampleStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator =(PipelineMultisampleStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963658"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68630 · function

```
PipelineMultisampleStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator =(VkPipelineMultisampleStateCreateInfo const & rhs)
```

Границы Ctags · строки 68630–68634

```
68632 Записывает в *this значение *reinterpret_cast<PipelineMultisampleStateCreateInfo const *>( &rhs )
68633 Возвращает *this
```

<a id="sym-1963659"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68637 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineMultisampleStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 68637–68641

```
68639 Записывает в pNext значение pNext_
68640 Возвращает *this
```

<a id="sym-1963660"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68643 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineMultisampleStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 68643–68647

```
68645 Записывает в pNext значение pNext_
68646 Возвращает std::move( *this )
```

<a id="sym-1963661"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68649 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineMultisampleStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setFlags(PipelineMultisampleStateCreateFlags flags_)
```

Границы Ctags · строки 68649–68653

```
68651 Записывает в flags значение flags_
68652 Возвращает *this
```

<a id="sym-1963662"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68655 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineMultisampleStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setFlags(PipelineMultisampleStateCreateFlags flags_)
```

Границы Ctags · строки 68655–68659

```
68657 Записывает в flags значение flags_
68658 Возвращает std::move( *this )
```

<a id="sym-1963663"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setRasterizationSamples

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68661 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineMultisampleStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setRasterizationSamples(SampleCountFlagBits rasterizationSamples_)
```

Границы Ctags · строки 68661–68665

```
68663 Записывает в rasterizationSamples значение rasterizationSamples_
68664 Возвращает *this
```

<a id="sym-1963664"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setRasterizationSamples

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68667 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineMultisampleStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setRasterizationSamples(SampleCountFlagBits rasterizationSamples_)
```

Границы Ctags · строки 68667–68671

```
68669 Записывает в rasterizationSamples значение rasterizationSamples_
68670 Возвращает std::move( *this )
```

<a id="sym-1963665"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setSampleShadingEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68673 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineMultisampleStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setSampleShadingEnable(Bool32 sampleShadingEnable_)
```

Границы Ctags · строки 68673–68677

```
68675 Записывает в sampleShadingEnable значение sampleShadingEnable_
68676 Возвращает *this
```

<a id="sym-1963666"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setSampleShadingEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68679 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineMultisampleStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setSampleShadingEnable(Bool32 sampleShadingEnable_)
```

Границы Ctags · строки 68679–68683

```
68681 Записывает в sampleShadingEnable значение sampleShadingEnable_
68682 Возвращает std::move( *this )
```

<a id="sym-1963667"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setMinSampleShading

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68685 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineMultisampleStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setMinSampleShading(float minSampleShading_)
```

Границы Ctags · строки 68685–68689

```
68687 Записывает в minSampleShading значение minSampleShading_
68688 Возвращает *this
```

<a id="sym-1963668"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setMinSampleShading

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68691 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineMultisampleStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setMinSampleShading(float minSampleShading_)
```

Границы Ctags · строки 68691–68695

```
68693 Записывает в minSampleShading значение minSampleShading_
68694 Возвращает std::move( *this )
```

<a id="sym-1963669"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setPSampleMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68697 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineMultisampleStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setPSampleMask(const SampleMask * pSampleMask_)
```

Границы Ctags · строки 68697–68701

```
68699 Записывает в pSampleMask значение pSampleMask_
68700 Возвращает *this
```

<a id="sym-1963670"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setPSampleMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68703 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineMultisampleStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setPSampleMask(const SampleMask * pSampleMask_)
```

Границы Ctags · строки 68703–68707

```
68705 Записывает в pSampleMask значение pSampleMask_
68706 Возвращает std::move( *this )
```

<a id="sym-1963671"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setAlphaToCoverageEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68709 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineMultisampleStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setAlphaToCoverageEnable(Bool32 alphaToCoverageEnable_)
```

Границы Ctags · строки 68709–68713

```
68711 Записывает в alphaToCoverageEnable значение alphaToCoverageEnable_
68712 Возвращает *this
```

<a id="sym-1963672"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setAlphaToCoverageEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68715 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineMultisampleStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setAlphaToCoverageEnable(Bool32 alphaToCoverageEnable_)
```

Границы Ctags · строки 68715–68719

```
68717 Записывает в alphaToCoverageEnable значение alphaToCoverageEnable_
68718 Возвращает std::move( *this )
```

<a id="sym-1963673"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setAlphaToOneEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68721 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineMultisampleStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setAlphaToOneEnable(Bool32 alphaToOneEnable_)
```

Границы Ctags · строки 68721–68725

```
68723 Записывает в alphaToOneEnable значение alphaToOneEnable_
68724 Возвращает *this
```

<a id="sym-1963674"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setAlphaToOneEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68727 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineMultisampleStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::setAlphaToOneEnable(Bool32 alphaToOneEnable_)
```

Границы Ctags · строки 68727–68731

```
68729 Записывает в alphaToOneEnable значение alphaToOneEnable_
68730 Возвращает std::move( *this )
```

<a id="sym-1963675"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator VkPipelineMultisampleStateCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68734 · function

```
VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator VkPipelineMultisampleStateCreateInfo const&() const
```

Границы Ctags · строки 68734–68737

```
68736 Возвращает *reinterpret_cast<const VkPipelineMultisampleStateCreateInfo *>( this )
```

<a id="sym-1963676"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator VkPipelineMultisampleStateCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68739 · function

```
VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator VkPipelineMultisampleStateCreateInfo&()
```

Границы Ctags · строки 68739–68742

```
68741 Возвращает *reinterpret_cast<VkPipelineMultisampleStateCreateInfo *>( this )
```

<a id="sym-1963677"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator VkPipelineMultisampleStateCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68744 · function

```
VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator VkPipelineMultisampleStateCreateInfo const*() const
```

Границы Ctags · строки 68744–68747

```
68746 Возвращает reinterpret_cast<const VkPipelineMultisampleStateCreateInfo *>( this )
```

<a id="sym-1963678"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator VkPipelineMultisampleStateCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68749 · function

```
VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator VkPipelineMultisampleStateCreateInfo*()
```

Границы Ctags · строки 68749–68752

```
68751 Возвращает reinterpret_cast<VkPipelineMultisampleStateCreateInfo *>( this )
```

<a id="sym-1963679"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68764 · function

```
VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, rasterizationSamples, sampleShadingEnable, minSampleShading, pSampleMask, alphaToCoverageEnable, alphaToOneEnable . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68764–68767

```
68766 Возвращает std::tie( sType, pNext, flags, rasterizationSamples, sampleShadingEnable, minSampleShading, pSampleMask, alphaToCoverageEnable, alphaToOneEnable )
```

<a id="sym-1963680"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68771 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator <=>(PipelineMultisampleStateCreateInfo const &) const
```

Явное объявление · строки 68771–68771

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963681"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68773 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator ==(PipelineMultisampleStateCreateInfo const & rhs) const
```

AST · строки 68773–68782

```
68775 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
68776   Возвращает this->reflect() == rhs.reflect()
68777   Ветка препроцессора — # else
68778     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( rasterizationSamples == rhs.rasterizationSamples ) && ( sampleShadingEnable == rhs.sampleShadingEnable ) && ( minSampleShading == rhs.minSampleShading ) && ( pSampleMask == rhs.pSampleMask ) && ( alphaToCoverageEnable == rhs.alphaToCoverageEnable ) && ( alphaToOneEnable == rhs.alphaToOneEnable )
```

<a id="sym-1963682"></a>

## VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68784 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo::operator !=(PipelineMultisampleStateCreateInfo const & rhs) const
```

AST · строки 68784–68787

```
68786 Возвращает !operator==( rhs )
```

<a id="sym-1963683"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::StencilOpState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68822 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::StencilOpState::StencilOpState(StencilOp failOp_=StencilOp::eKeep,StencilOp passOp_=StencilOp::eKeep,StencilOp depthFailOp_=StencilOp::eKeep,CompareOp compareOp_=CompareOp::eNever,uint32_t compareMask_={},uint32_t writeMask_={},uint32_t reference_={} )
```

Границы Ctags · строки 68822–68837

```
68836 Пустое тело функции.
```

<a id="sym-1963684"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::StencilOpState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68839 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::StencilOpState::StencilOpState(StencilOpState const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963685"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::StencilOpState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68841 · function

```
VULKAN_HPP_NAMESPACE::StencilOpState::StencilOpState(VkStencilOpState const & rhs)
```

AST · строки 68841–68841

```
68841 Инициализирует — : StencilOpState( *reinterpret_cast<StencilOpState const *>( &rhs ) )
68841 Пустое тело функции.
```

<a id="sym-1963686"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68843 · prototype

```
StencilOpState & VULKAN_HPP_NAMESPACE::StencilOpState::operator =(StencilOpState const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963687"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68846 · function

```
StencilOpState & VULKAN_HPP_NAMESPACE::StencilOpState::operator =(VkStencilOpState const & rhs)
```

Границы Ctags · строки 68846–68850

```
68848 Записывает в *this значение *reinterpret_cast<StencilOpState const *>( &rhs )
68849 Возвращает *this
```

<a id="sym-1963688"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::setFailOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68853 · function

```
VULKAN_HPP_CONSTEXPR_14 StencilOpState & VULKAN_HPP_NAMESPACE::StencilOpState::setFailOp(StencilOp failOp_)
```

Границы Ctags · строки 68853–68857

```
68855 Записывает в failOp значение failOp_
68856 Возвращает *this
```

<a id="sym-1963689"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::setFailOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68859 · function

```
VULKAN_HPP_CONSTEXPR_14 StencilOpState && VULKAN_HPP_NAMESPACE::StencilOpState::setFailOp(StencilOp failOp_)
```

Границы Ctags · строки 68859–68863

```
68861 Записывает в failOp значение failOp_
68862 Возвращает std::move( *this )
```

<a id="sym-1963690"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::setPassOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68865 · function

```
VULKAN_HPP_CONSTEXPR_14 StencilOpState & VULKAN_HPP_NAMESPACE::StencilOpState::setPassOp(StencilOp passOp_)
```

Границы Ctags · строки 68865–68869

```
68867 Записывает в passOp значение passOp_
68868 Возвращает *this
```

<a id="sym-1963691"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::setPassOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68871 · function

```
VULKAN_HPP_CONSTEXPR_14 StencilOpState && VULKAN_HPP_NAMESPACE::StencilOpState::setPassOp(StencilOp passOp_)
```

Границы Ctags · строки 68871–68875

```
68873 Записывает в passOp значение passOp_
68874 Возвращает std::move( *this )
```

<a id="sym-1963692"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::setDepthFailOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68877 · function

```
VULKAN_HPP_CONSTEXPR_14 StencilOpState & VULKAN_HPP_NAMESPACE::StencilOpState::setDepthFailOp(StencilOp depthFailOp_)
```

Границы Ctags · строки 68877–68881

```
68879 Записывает в depthFailOp значение depthFailOp_
68880 Возвращает *this
```

<a id="sym-1963693"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::setDepthFailOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68883 · function

```
VULKAN_HPP_CONSTEXPR_14 StencilOpState && VULKAN_HPP_NAMESPACE::StencilOpState::setDepthFailOp(StencilOp depthFailOp_)
```

Границы Ctags · строки 68883–68887

```
68885 Записывает в depthFailOp значение depthFailOp_
68886 Возвращает std::move( *this )
```

<a id="sym-1963694"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::setCompareOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68889 · function

```
VULKAN_HPP_CONSTEXPR_14 StencilOpState & VULKAN_HPP_NAMESPACE::StencilOpState::setCompareOp(CompareOp compareOp_)
```

Границы Ctags · строки 68889–68893

```
68891 Записывает в compareOp значение compareOp_
68892 Возвращает *this
```

<a id="sym-1963695"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::setCompareOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68895 · function

```
VULKAN_HPP_CONSTEXPR_14 StencilOpState && VULKAN_HPP_NAMESPACE::StencilOpState::setCompareOp(CompareOp compareOp_)
```

Границы Ctags · строки 68895–68899

```
68897 Записывает в compareOp значение compareOp_
68898 Возвращает std::move( *this )
```

<a id="sym-1963696"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::setCompareMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68901 · function

```
VULKAN_HPP_CONSTEXPR_14 StencilOpState & VULKAN_HPP_NAMESPACE::StencilOpState::setCompareMask(uint32_t compareMask_)
```

Границы Ctags · строки 68901–68905

```
68903 Записывает в compareMask значение compareMask_
68904 Возвращает *this
```

<a id="sym-1963697"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::setCompareMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68907 · function

```
VULKAN_HPP_CONSTEXPR_14 StencilOpState && VULKAN_HPP_NAMESPACE::StencilOpState::setCompareMask(uint32_t compareMask_)
```

Границы Ctags · строки 68907–68911

```
68909 Записывает в compareMask значение compareMask_
68910 Возвращает std::move( *this )
```

<a id="sym-1963698"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::setWriteMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68913 · function

```
VULKAN_HPP_CONSTEXPR_14 StencilOpState & VULKAN_HPP_NAMESPACE::StencilOpState::setWriteMask(uint32_t writeMask_)
```

Границы Ctags · строки 68913–68917

```
68915 Записывает в writeMask значение writeMask_
68916 Возвращает *this
```

<a id="sym-1963699"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::setWriteMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68919 · function

```
VULKAN_HPP_CONSTEXPR_14 StencilOpState && VULKAN_HPP_NAMESPACE::StencilOpState::setWriteMask(uint32_t writeMask_)
```

Границы Ctags · строки 68919–68923

```
68921 Записывает в writeMask значение writeMask_
68922 Возвращает std::move( *this )
```

<a id="sym-1963700"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::setReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68925 · function

```
VULKAN_HPP_CONSTEXPR_14 StencilOpState & VULKAN_HPP_NAMESPACE::StencilOpState::setReference(uint32_t reference_)
```

Границы Ctags · строки 68925–68929

```
68927 Записывает в reference значение reference_
68928 Возвращает *this
```

<a id="sym-1963701"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::setReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68931 · function

```
VULKAN_HPP_CONSTEXPR_14 StencilOpState && VULKAN_HPP_NAMESPACE::StencilOpState::setReference(uint32_t reference_)
```

Границы Ctags · строки 68931–68935

```
68933 Записывает в reference значение reference_
68934 Возвращает std::move( *this )
```

<a id="sym-1963702"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::operator VkStencilOpState const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68938 · function

```
VULKAN_HPP_NAMESPACE::StencilOpState::operator VkStencilOpState const&() const
```

Границы Ctags · строки 68938–68941

```
68940 Возвращает *reinterpret_cast<const VkStencilOpState *>( this )
```

<a id="sym-1963703"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::operator VkStencilOpState&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68943 · function

```
VULKAN_HPP_NAMESPACE::StencilOpState::operator VkStencilOpState&()
```

Границы Ctags · строки 68943–68946

```
68945 Возвращает *reinterpret_cast<VkStencilOpState *>( this )
```

<a id="sym-1963704"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::operator VkStencilOpState const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68948 · function

```
VULKAN_HPP_NAMESPACE::StencilOpState::operator VkStencilOpState const*() const
```

Границы Ctags · строки 68948–68951

```
68950 Возвращает reinterpret_cast<const VkStencilOpState *>( this )
```

<a id="sym-1963705"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::operator VkStencilOpState*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68953 · function

```
VULKAN_HPP_NAMESPACE::StencilOpState::operator VkStencilOpState*()
```

Границы Ctags · строки 68953–68956

```
68955 Возвращает reinterpret_cast<VkStencilOpState *>( this )
```

<a id="sym-1963706"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68960 · function

```
VULKAN_HPP_NAMESPACE::StencilOpState::reflect() const
```

Возвращает результат std::tie с аргументами  failOp, passOp, depthFailOp, compareOp, compareMask, writeMask, reference . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68960–68963

```
68962 Возвращает std::tie( failOp, passOp, depthFailOp, compareOp, compareMask, writeMask, reference )
```

<a id="sym-1963707"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68967 · prototype

```
auto VULKAN_HPP_NAMESPACE::StencilOpState::operator <=>(StencilOpState const &) const
```

Явное объявление · строки 68967–68967

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963708"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68969 · function

```
bool VULKAN_HPP_NAMESPACE::StencilOpState::operator ==(StencilOpState const & rhs) const
```

AST · строки 68969–68977

```
68971 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
68972   Возвращает this->reflect() == rhs.reflect()
68973   Ветка препроцессора — # else
68974     Возвращает ( failOp == rhs.failOp ) && ( passOp == rhs.passOp ) && ( depthFailOp == rhs.depthFailOp ) && ( compareOp == rhs.compareOp ) && ( compareMask == rhs.compareMask ) && ( writeMask == rhs.writeMask ) && ( reference == rhs.reference )
```

<a id="sym-1963709"></a>

## VULKAN_HPP_NAMESPACE::StencilOpState::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 68979 · function

```
bool VULKAN_HPP_NAMESPACE::StencilOpState::operator !=(StencilOpState const & rhs) const
```

AST · строки 68979–68982

```
68981 Возвращает !operator==( rhs )
```

<a id="sym-1963710"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::PipelineDepthStencilStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69013 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::PipelineDepthStencilStateCreateInfo(PipelineDepthStencilStateCreateFlags flags_={},Bool32 depthTestEnable_={},Bool32 depthWriteEnable_={},CompareOp depthCompareOp_=CompareOp::eNever,Bool32 depthBoundsTestEnable_={},Bool32 stencilTestEnable_={},StencilOpState front_={},StencilOpState back_={},float minDepthBounds_={},float maxDepthBounds_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 69013–69036

```
69035 Пустое тело функции.
```

<a id="sym-1963711"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::PipelineDepthStencilStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69038 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::PipelineDepthStencilStateCreateInfo(PipelineDepthStencilStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963712"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::PipelineDepthStencilStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69040 · function

```
VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::PipelineDepthStencilStateCreateInfo(VkPipelineDepthStencilStateCreateInfo const & rhs)
```

AST · строки 69040–69043

```
69041 Инициализирует — : PipelineDepthStencilStateCreateInfo( *reinterpret_cast<PipelineDepthStencilStateCreateInfo const *>( &rhs ) )
69042 Пустое тело функции.
```

<a id="sym-1963713"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69045 · prototype

```
PipelineDepthStencilStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator =(PipelineDepthStencilStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963714"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69048 · function

```
PipelineDepthStencilStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator =(VkPipelineDepthStencilStateCreateInfo const & rhs)
```

Границы Ctags · строки 69048–69052

```
69050 Записывает в *this значение *reinterpret_cast<PipelineDepthStencilStateCreateInfo const *>( &rhs )
69051 Возвращает *this
```

<a id="sym-1963715"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69055 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 69055–69059

```
69057 Записывает в pNext значение pNext_
69058 Возвращает *this
```

<a id="sym-1963716"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69061 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 69061–69065

```
69063 Записывает в pNext значение pNext_
69064 Возвращает std::move( *this )
```

<a id="sym-1963717"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69067 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setFlags(PipelineDepthStencilStateCreateFlags flags_)
```

Границы Ctags · строки 69067–69071

```
69069 Записывает в flags значение flags_
69070 Возвращает *this
```

<a id="sym-1963718"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69073 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setFlags(PipelineDepthStencilStateCreateFlags flags_)
```

Границы Ctags · строки 69073–69077

```
69075 Записывает в flags значение flags_
69076 Возвращает std::move( *this )
```

<a id="sym-1963719"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setDepthTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69079 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setDepthTestEnable(Bool32 depthTestEnable_)
```

Границы Ctags · строки 69079–69083

```
69081 Записывает в depthTestEnable значение depthTestEnable_
69082 Возвращает *this
```

<a id="sym-1963720"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setDepthTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69085 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setDepthTestEnable(Bool32 depthTestEnable_)
```

Границы Ctags · строки 69085–69089

```
69087 Записывает в depthTestEnable значение depthTestEnable_
69088 Возвращает std::move( *this )
```

<a id="sym-1963721"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setDepthWriteEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69091 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setDepthWriteEnable(Bool32 depthWriteEnable_)
```

Границы Ctags · строки 69091–69095

```
69093 Записывает в depthWriteEnable значение depthWriteEnable_
69094 Возвращает *this
```

<a id="sym-1963722"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setDepthWriteEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69097 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setDepthWriteEnable(Bool32 depthWriteEnable_)
```

Границы Ctags · строки 69097–69101

```
69099 Записывает в depthWriteEnable значение depthWriteEnable_
69100 Возвращает std::move( *this )
```

<a id="sym-1963723"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setDepthCompareOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69103 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setDepthCompareOp(CompareOp depthCompareOp_)
```

Границы Ctags · строки 69103–69107

```
69105 Записывает в depthCompareOp значение depthCompareOp_
69106 Возвращает *this
```

<a id="sym-1963724"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setDepthCompareOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69109 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setDepthCompareOp(CompareOp depthCompareOp_)
```

Границы Ctags · строки 69109–69113

```
69111 Записывает в depthCompareOp значение depthCompareOp_
69112 Возвращает std::move( *this )
```

<a id="sym-1963725"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setDepthBoundsTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69115 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setDepthBoundsTestEnable(Bool32 depthBoundsTestEnable_)
```

Границы Ctags · строки 69115–69119

```
69117 Записывает в depthBoundsTestEnable значение depthBoundsTestEnable_
69118 Возвращает *this
```

<a id="sym-1963726"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setDepthBoundsTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69121 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setDepthBoundsTestEnable(Bool32 depthBoundsTestEnable_)
```

Границы Ctags · строки 69121–69125

```
69123 Записывает в depthBoundsTestEnable значение depthBoundsTestEnable_
69124 Возвращает std::move( *this )
```

<a id="sym-1963727"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setStencilTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69127 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setStencilTestEnable(Bool32 stencilTestEnable_)
```

Границы Ctags · строки 69127–69131

```
69129 Записывает в stencilTestEnable значение stencilTestEnable_
69130 Возвращает *this
```

<a id="sym-1963728"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setStencilTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69133 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setStencilTestEnable(Bool32 stencilTestEnable_)
```

Границы Ctags · строки 69133–69137

```
69135 Записывает в stencilTestEnable значение stencilTestEnable_
69136 Возвращает std::move( *this )
```

<a id="sym-1963729"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setFront

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69139 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setFront(StencilOpState const & front_)
```

Границы Ctags · строки 69139–69143

```
69141 Записывает в front значение front_
69142 Возвращает *this
```

<a id="sym-1963730"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setFront

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69145 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setFront(StencilOpState const & front_)
```

Границы Ctags · строки 69145–69149

```
69147 Записывает в front значение front_
69148 Возвращает std::move( *this )
```

<a id="sym-1963731"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setBack

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69151 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setBack(StencilOpState const & back_)
```

Границы Ctags · строки 69151–69155

```
69153 Записывает в back значение back_
69154 Возвращает *this
```

<a id="sym-1963732"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setBack

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69157 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setBack(StencilOpState const & back_)
```

Границы Ctags · строки 69157–69161

```
69159 Записывает в back значение back_
69160 Возвращает std::move( *this )
```

<a id="sym-1963733"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setMinDepthBounds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69163 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setMinDepthBounds(float minDepthBounds_)
```

Границы Ctags · строки 69163–69167

```
69165 Записывает в minDepthBounds значение minDepthBounds_
69166 Возвращает *this
```

<a id="sym-1963734"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setMinDepthBounds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69169 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setMinDepthBounds(float minDepthBounds_)
```

Границы Ctags · строки 69169–69173

```
69171 Записывает в minDepthBounds значение minDepthBounds_
69172 Возвращает std::move( *this )
```

<a id="sym-1963735"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setMaxDepthBounds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69175 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setMaxDepthBounds(float maxDepthBounds_)
```

Границы Ctags · строки 69175–69179

```
69177 Записывает в maxDepthBounds значение maxDepthBounds_
69178 Возвращает *this
```

<a id="sym-1963736"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setMaxDepthBounds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69181 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDepthStencilStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::setMaxDepthBounds(float maxDepthBounds_)
```

Границы Ctags · строки 69181–69185

```
69183 Записывает в maxDepthBounds значение maxDepthBounds_
69184 Возвращает std::move( *this )
```

<a id="sym-1963737"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator VkPipelineDepthStencilStateCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69188 · function

```
VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator VkPipelineDepthStencilStateCreateInfo const&() const
```

Границы Ctags · строки 69188–69191

```
69190 Возвращает *reinterpret_cast<const VkPipelineDepthStencilStateCreateInfo *>( this )
```

<a id="sym-1963738"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator VkPipelineDepthStencilStateCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69193 · function

```
VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator VkPipelineDepthStencilStateCreateInfo&()
```

Границы Ctags · строки 69193–69196

```
69195 Возвращает *reinterpret_cast<VkPipelineDepthStencilStateCreateInfo *>( this )
```

<a id="sym-1963739"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator VkPipelineDepthStencilStateCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69198 · function

```
VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator VkPipelineDepthStencilStateCreateInfo const*() const
```

Границы Ctags · строки 69198–69201

```
69200 Возвращает reinterpret_cast<const VkPipelineDepthStencilStateCreateInfo *>( this )
```

<a id="sym-1963740"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator VkPipelineDepthStencilStateCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69203 · function

```
VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator VkPipelineDepthStencilStateCreateInfo*()
```

Границы Ctags · строки 69203–69206

```
69205 Возвращает reinterpret_cast<VkPipelineDepthStencilStateCreateInfo *>( this )
```

<a id="sym-1963741"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69221 · function

```
VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, depthTestEnable, depthWriteEnable, depthCompareOp, depthBoundsTestEnable, stencilTestEnable, front, back, minDepthBounds, maxDepthBounds . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69221–69235

```
69223 Возвращает std::tie( sType, pNext, flags, depthTestEnable, depthWriteEnable, depthCompareOp, depthBoundsTestEnable, stencilTestEnable, front, back, minDepthBounds, maxDepthBounds )
```

<a id="sym-1963742"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69239 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator <=>(PipelineDepthStencilStateCreateInfo const &) const
```

Явное объявление · строки 69239–69239

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963743"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69241 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator ==(PipelineDepthStencilStateCreateInfo const & rhs) const
```

AST · строки 69241–69251

```
69243 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
69244   Возвращает this->reflect() == rhs.reflect()
69245   Ветка препроцессора — # else
69246     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( depthTestEnable == rhs.depthTestEnable ) && ( depthWriteEnable == rhs.depthWriteEnable ) && ( depthCompareOp == rhs.depthCompareOp ) && ( depthBoundsTestEnable == rhs.depthBoundsTestEnable ) && ( stencilTestEnable == rhs.stencilTestEnable ) && ( front == rhs.front ) && ( back == rhs.back ) && ( minDepthBounds == rhs.minDepthBounds ) && ( maxDepthBounds == rhs.maxDepthBounds )
```

<a id="sym-1963744"></a>

## VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69253 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo::operator !=(PipelineDepthStencilStateCreateInfo const & rhs) const
```

AST · строки 69253–69256

```
69255 Возвращает !operator==( rhs )
```

<a id="sym-1963745"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::PipelineColorBlendAttachmentState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69295 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::PipelineColorBlendAttachmentState(Bool32 blendEnable_={},BlendFactor srcColorBlendFactor_=BlendFactor::eZero,BlendFactor dstColorBlendFactor_=BlendFactor::eZero,BlendOp colorBlendOp_=BlendOp::eAdd,BlendFactor srcAlphaBlendFactor_=BlendFactor::eZero,BlendFactor dstAlphaBlendFactor_=BlendFactor::eZero,BlendOp alphaBlendOp_=BlendOp::eAdd,ColorComponentFlags colorWriteMask_={} )
```

Границы Ctags · строки 69295–69312

```
69311 Пустое тело функции.
```

<a id="sym-1963746"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::PipelineColorBlendAttachmentState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69314 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::PipelineColorBlendAttachmentState(PipelineColorBlendAttachmentState const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963747"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::PipelineColorBlendAttachmentState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69316 · function

```
VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::PipelineColorBlendAttachmentState(VkPipelineColorBlendAttachmentState const & rhs)
```

AST · строки 69316–69319

```
69317 Инициализирует — : PipelineColorBlendAttachmentState( *reinterpret_cast<PipelineColorBlendAttachmentState const *>( &rhs ) )
69318 Пустое тело функции.
```

<a id="sym-1963748"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69321 · prototype

```
PipelineColorBlendAttachmentState & VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator =(PipelineColorBlendAttachmentState const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963749"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69324 · function

```
PipelineColorBlendAttachmentState & VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator =(VkPipelineColorBlendAttachmentState const & rhs)
```

Границы Ctags · строки 69324–69328

```
69326 Записывает в *this значение *reinterpret_cast<PipelineColorBlendAttachmentState const *>( &rhs )
69327 Возвращает *this
```

<a id="sym-1963750"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setBlendEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69331 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendAttachmentState & VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setBlendEnable(Bool32 blendEnable_)
```

Границы Ctags · строки 69331–69335

```
69333 Записывает в blendEnable значение blendEnable_
69334 Возвращает *this
```

<a id="sym-1963751"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setBlendEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69337 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendAttachmentState && VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setBlendEnable(Bool32 blendEnable_)
```

Границы Ctags · строки 69337–69341

```
69339 Записывает в blendEnable значение blendEnable_
69340 Возвращает std::move( *this )
```

<a id="sym-1963752"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setSrcColorBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69343 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendAttachmentState & VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setSrcColorBlendFactor(BlendFactor srcColorBlendFactor_)
```

Границы Ctags · строки 69343–69347

```
69345 Записывает в srcColorBlendFactor значение srcColorBlendFactor_
69346 Возвращает *this
```

<a id="sym-1963753"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setSrcColorBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69349 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendAttachmentState && VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setSrcColorBlendFactor(BlendFactor srcColorBlendFactor_)
```

Границы Ctags · строки 69349–69353

```
69351 Записывает в srcColorBlendFactor значение srcColorBlendFactor_
69352 Возвращает std::move( *this )
```

<a id="sym-1963754"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setDstColorBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69355 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendAttachmentState & VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setDstColorBlendFactor(BlendFactor dstColorBlendFactor_)
```

Границы Ctags · строки 69355–69359

```
69357 Записывает в dstColorBlendFactor значение dstColorBlendFactor_
69358 Возвращает *this
```

<a id="sym-1963755"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setDstColorBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69361 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendAttachmentState && VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setDstColorBlendFactor(BlendFactor dstColorBlendFactor_)
```

Границы Ctags · строки 69361–69365

```
69363 Записывает в dstColorBlendFactor значение dstColorBlendFactor_
69364 Возвращает std::move( *this )
```

<a id="sym-1963756"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setColorBlendOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69367 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendAttachmentState & VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setColorBlendOp(BlendOp colorBlendOp_)
```

Границы Ctags · строки 69367–69371

```
69369 Записывает в colorBlendOp значение colorBlendOp_
69370 Возвращает *this
```

<a id="sym-1963757"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setColorBlendOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69373 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendAttachmentState && VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setColorBlendOp(BlendOp colorBlendOp_)
```

Границы Ctags · строки 69373–69377

```
69375 Записывает в colorBlendOp значение colorBlendOp_
69376 Возвращает std::move( *this )
```

<a id="sym-1963758"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setSrcAlphaBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69379 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendAttachmentState & VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setSrcAlphaBlendFactor(BlendFactor srcAlphaBlendFactor_)
```

Границы Ctags · строки 69379–69383

```
69381 Записывает в srcAlphaBlendFactor значение srcAlphaBlendFactor_
69382 Возвращает *this
```

<a id="sym-1963759"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setSrcAlphaBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69385 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendAttachmentState && VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setSrcAlphaBlendFactor(BlendFactor srcAlphaBlendFactor_)
```

Границы Ctags · строки 69385–69389

```
69387 Записывает в srcAlphaBlendFactor значение srcAlphaBlendFactor_
69388 Возвращает std::move( *this )
```

<a id="sym-1963760"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setDstAlphaBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69391 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendAttachmentState & VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setDstAlphaBlendFactor(BlendFactor dstAlphaBlendFactor_)
```

Границы Ctags · строки 69391–69395

```
69393 Записывает в dstAlphaBlendFactor значение dstAlphaBlendFactor_
69394 Возвращает *this
```

<a id="sym-1963761"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setDstAlphaBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69397 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendAttachmentState && VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setDstAlphaBlendFactor(BlendFactor dstAlphaBlendFactor_)
```

Границы Ctags · строки 69397–69401

```
69399 Записывает в dstAlphaBlendFactor значение dstAlphaBlendFactor_
69400 Возвращает std::move( *this )
```

<a id="sym-1963762"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setAlphaBlendOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69403 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendAttachmentState & VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setAlphaBlendOp(BlendOp alphaBlendOp_)
```

Границы Ctags · строки 69403–69407

```
69405 Записывает в alphaBlendOp значение alphaBlendOp_
69406 Возвращает *this
```

<a id="sym-1963763"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setAlphaBlendOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69409 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendAttachmentState && VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setAlphaBlendOp(BlendOp alphaBlendOp_)
```

Границы Ctags · строки 69409–69413

```
69411 Записывает в alphaBlendOp значение alphaBlendOp_
69412 Возвращает std::move( *this )
```

<a id="sym-1963764"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setColorWriteMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69415 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendAttachmentState & VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setColorWriteMask(ColorComponentFlags colorWriteMask_)
```

Границы Ctags · строки 69415–69419

```
69417 Записывает в colorWriteMask значение colorWriteMask_
69418 Возвращает *this
```

<a id="sym-1963765"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setColorWriteMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69421 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendAttachmentState && VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::setColorWriteMask(ColorComponentFlags colorWriteMask_)
```

Границы Ctags · строки 69421–69425

```
69423 Записывает в colorWriteMask значение colorWriteMask_
69424 Возвращает std::move( *this )
```

<a id="sym-1963766"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator VkPipelineColorBlendAttachmentState const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69428 · function

```
VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator VkPipelineColorBlendAttachmentState const&() const
```

Границы Ctags · строки 69428–69431

```
69430 Возвращает *reinterpret_cast<const VkPipelineColorBlendAttachmentState *>( this )
```

<a id="sym-1963767"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator VkPipelineColorBlendAttachmentState&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69433 · function

```
VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator VkPipelineColorBlendAttachmentState&()
```

Границы Ctags · строки 69433–69436

```
69435 Возвращает *reinterpret_cast<VkPipelineColorBlendAttachmentState *>( this )
```

<a id="sym-1963768"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator VkPipelineColorBlendAttachmentState const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69438 · function

```
VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator VkPipelineColorBlendAttachmentState const*() const
```

Границы Ctags · строки 69438–69441

```
69440 Возвращает reinterpret_cast<const VkPipelineColorBlendAttachmentState *>( this )
```

<a id="sym-1963769"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator VkPipelineColorBlendAttachmentState*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69443 · function

```
VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator VkPipelineColorBlendAttachmentState*()
```

Границы Ctags · строки 69443–69446

```
69445 Возвращает reinterpret_cast<VkPipelineColorBlendAttachmentState *>( this )
```

<a id="sym-1963770"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69457 · function

```
VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::reflect() const
```

Возвращает результат std::tie с аргументами  blendEnable, srcColorBlendFactor, dstColorBlendFactor, colorBlendOp, srcAlphaBlendFactor, dstAlphaBlendFactor, alphaBlendOp, colorWriteMask . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69457–69461

```
69459 Возвращает std::tie( blendEnable, srcColorBlendFactor, dstColorBlendFactor, colorBlendOp, srcAlphaBlendFactor, dstAlphaBlendFactor, alphaBlendOp, colorWriteMask )
```

<a id="sym-1963771"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69465 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator <=>(PipelineColorBlendAttachmentState const &) const
```

Явное объявление · строки 69465–69465

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963772"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69467 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator ==(PipelineColorBlendAttachmentState const & rhs) const
```

AST · строки 69467–69476

```
69469 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
69470   Возвращает this->reflect() == rhs.reflect()
69471   Ветка препроцессора — # else
69472     Возвращает ( blendEnable == rhs.blendEnable ) && ( srcColorBlendFactor == rhs.srcColorBlendFactor ) && ( dstColorBlendFactor == rhs.dstColorBlendFactor ) && ( colorBlendOp == rhs.colorBlendOp ) && ( srcAlphaBlendFactor == rhs.srcAlphaBlendFactor ) && ( dstAlphaBlendFactor == rhs.dstAlphaBlendFactor ) && ( alphaBlendOp == rhs.alphaBlendOp ) && ( colorWriteMask == rhs.colorWriteMask )
```

<a id="sym-1963773"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69478 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState::operator !=(PipelineColorBlendAttachmentState const & rhs) const
```

AST · строки 69478–69481

```
69480 Возвращает !operator==( rhs )
```

<a id="sym-1963774"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::PipelineColorBlendStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69513 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::PipelineColorBlendStateCreateInfo(PipelineColorBlendStateCreateFlags flags_={},Bool32 logicOpEnable_={},LogicOp logicOp_=LogicOp::eClear,uint32_t attachmentCount_={},const PipelineColorBlendAttachmentState * pAttachments_={},std::array<float,4> const & blendConstants_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 69513–69528

```
69527 Пустое тело функции.
```

<a id="sym-1963775"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::PipelineColorBlendStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69530 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::PipelineColorBlendStateCreateInfo(PipelineColorBlendStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963776"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::PipelineColorBlendStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69532 · function

```
VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::PipelineColorBlendStateCreateInfo(VkPipelineColorBlendStateCreateInfo const & rhs)
```

AST · строки 69532–69535

```
69533 Инициализирует — : PipelineColorBlendStateCreateInfo( *reinterpret_cast<PipelineColorBlendStateCreateInfo const *>( &rhs ) )
69534 Пустое тело функции.
```

<a id="sym-1963777"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::PipelineColorBlendStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69538 · function

```
VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::PipelineColorBlendStateCreateInfo(PipelineColorBlendStateCreateFlags flags_,Bool32 logicOpEnable_,LogicOp logicOp_,ArrayProxyNoTemporaries<const PipelineColorBlendAttachmentState> const & attachments_,std::array<float,4> const & blendConstants_={},const void * pNext_=nullptr)
```

AST · строки 69538–69552

```
69544 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , logicOpEnable( logicOpEnable_ ) , logicOp( logicOp_ ) , attachmentCount( static_cast<uint32_t>( attachments_.size() ) ) , pAttachments( attachments_.data() ) , blendConstants( blendConstants_ )
69551 Пустое тело функции.
```

<a id="sym-1963778"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69555 · prototype

```
PipelineColorBlendStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator =(PipelineColorBlendStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963779"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69558 · function

```
PipelineColorBlendStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator =(VkPipelineColorBlendStateCreateInfo const & rhs)
```

Границы Ctags · строки 69558–69562

```
69560 Записывает в *this значение *reinterpret_cast<PipelineColorBlendStateCreateInfo const *>( &rhs )
69561 Возвращает *this
```

<a id="sym-1963780"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69565 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 69565–69569

```
69567 Записывает в pNext значение pNext_
69568 Возвращает *this
```

<a id="sym-1963781"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69571 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 69571–69575

```
69573 Записывает в pNext значение pNext_
69574 Возвращает std::move( *this )
```

<a id="sym-1963782"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69577 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setFlags(PipelineColorBlendStateCreateFlags flags_)
```

Границы Ctags · строки 69577–69581

```
69579 Записывает в flags значение flags_
69580 Возвращает *this
```

<a id="sym-1963783"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69583 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setFlags(PipelineColorBlendStateCreateFlags flags_)
```

Границы Ctags · строки 69583–69587

```
69585 Записывает в flags значение flags_
69586 Возвращает std::move( *this )
```

<a id="sym-1963784"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setLogicOpEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69589 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setLogicOpEnable(Bool32 logicOpEnable_)
```

Границы Ctags · строки 69589–69593

```
69591 Записывает в logicOpEnable значение logicOpEnable_
69592 Возвращает *this
```

<a id="sym-1963785"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setLogicOpEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69595 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setLogicOpEnable(Bool32 logicOpEnable_)
```

Границы Ctags · строки 69595–69599

```
69597 Записывает в logicOpEnable значение logicOpEnable_
69598 Возвращает std::move( *this )
```

<a id="sym-1963786"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setLogicOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69601 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setLogicOp(LogicOp logicOp_)
```

Границы Ctags · строки 69601–69605

```
69603 Записывает в logicOp значение logicOp_
69604 Возвращает *this
```

<a id="sym-1963787"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setLogicOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69607 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setLogicOp(LogicOp logicOp_)
```

Границы Ctags · строки 69607–69611

```
69609 Записывает в logicOp значение logicOp_
69610 Возвращает std::move( *this )
```

<a id="sym-1963788"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69613 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setAttachmentCount(uint32_t attachmentCount_)
```

Границы Ctags · строки 69613–69617

```
69615 Записывает в attachmentCount значение attachmentCount_
69616 Возвращает *this
```

<a id="sym-1963789"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69619 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setAttachmentCount(uint32_t attachmentCount_)
```

Границы Ctags · строки 69619–69623

```
69621 Записывает в attachmentCount значение attachmentCount_
69622 Возвращает std::move( *this )
```

<a id="sym-1963790"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setPAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69625 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setPAttachments(const PipelineColorBlendAttachmentState * pAttachments_)
```

Границы Ctags · строки 69625–69629

```
69627 Записывает в pAttachments значение pAttachments_
69628 Возвращает *this
```

<a id="sym-1963791"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setPAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69631 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setPAttachments(const PipelineColorBlendAttachmentState * pAttachments_)
```

Границы Ctags · строки 69631–69636

```
69634 Записывает в pAttachments значение pAttachments_
69635 Возвращает std::move( *this )
```

<a id="sym-1963792"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69640 · function

```
PipelineColorBlendStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setAttachments(ArrayProxyNoTemporaries<const PipelineColorBlendAttachmentState> const & attachments_)
```

AST · строки 69640–69645

```
69642 Записывает в attachmentCount значение static_cast<uint32_t>( attachments_.size() )
69643 Записывает в pAttachments значение attachments_.data()
69644 Возвращает *this
```

<a id="sym-1963793"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setBlendConstants

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69648 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setBlendConstants(std::array<float,4> blendConstants_)
```

Границы Ctags · строки 69648–69652

```
69650 Записывает в blendConstants значение blendConstants_
69651 Возвращает *this
```

<a id="sym-1963794"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setBlendConstants

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69654 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineColorBlendStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::setBlendConstants(std::array<float,4> blendConstants_)
```

Границы Ctags · строки 69654–69658

```
69656 Записывает в blendConstants значение blendConstants_
69657 Возвращает std::move( *this )
```

<a id="sym-1963795"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator VkPipelineColorBlendStateCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69661 · function

```
VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator VkPipelineColorBlendStateCreateInfo const&() const
```

Границы Ctags · строки 69661–69664

```
69663 Возвращает *reinterpret_cast<const VkPipelineColorBlendStateCreateInfo *>( this )
```

<a id="sym-1963796"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator VkPipelineColorBlendStateCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69666 · function

```
VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator VkPipelineColorBlendStateCreateInfo&()
```

Границы Ctags · строки 69666–69669

```
69668 Возвращает *reinterpret_cast<VkPipelineColorBlendStateCreateInfo *>( this )
```

<a id="sym-1963797"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator VkPipelineColorBlendStateCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69671 · function

```
VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator VkPipelineColorBlendStateCreateInfo const*() const
```

Границы Ctags · строки 69671–69674

```
69673 Возвращает reinterpret_cast<const VkPipelineColorBlendStateCreateInfo *>( this )
```

<a id="sym-1963798"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator VkPipelineColorBlendStateCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69676 · function

```
VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator VkPipelineColorBlendStateCreateInfo*()
```

Границы Ctags · строки 69676–69679

```
69678 Возвращает reinterpret_cast<VkPipelineColorBlendStateCreateInfo *>( this )
```

<a id="sym-1963799"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69690 · function

```
VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, logicOpEnable, logicOp, attachmentCount, pAttachments, blendConstants . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69690–69693

```
69692 Возвращает std::tie( sType, pNext, flags, logicOpEnable, logicOp, attachmentCount, pAttachments, blendConstants )
```

<a id="sym-1963800"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69697 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator <=>(PipelineColorBlendStateCreateInfo const &) const
```

Явное объявление · строки 69697–69697

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963801"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69699 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator ==(PipelineColorBlendStateCreateInfo const & rhs) const
```

AST · строки 69699–69708

```
69701 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
69702   Возвращает this->reflect() == rhs.reflect()
69703   Ветка препроцессора — # else
69704     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( logicOpEnable == rhs.logicOpEnable ) && ( logicOp == rhs.logicOp ) && ( attachmentCount == rhs.attachmentCount ) && ( pAttachments == rhs.pAttachments ) && ( blendConstants == rhs.blendConstants )
```

<a id="sym-1963802"></a>

## VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69710 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo::operator !=(PipelineColorBlendStateCreateInfo const & rhs) const
```

AST · строки 69710–69713

```
69712 Возвращает !operator==( rhs )
```

<a id="sym-1963803"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::PipelineDynamicStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69751 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::PipelineDynamicStateCreateInfo(PipelineDynamicStateCreateFlags flags_={},uint32_t dynamicStateCount_={},const DynamicState * pDynamicStates_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 69751–69760

```
69759 Пустое тело функции.
```

<a id="sym-1963804"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::PipelineDynamicStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69762 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::PipelineDynamicStateCreateInfo(PipelineDynamicStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963805"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::PipelineDynamicStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69764 · function

```
VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::PipelineDynamicStateCreateInfo(VkPipelineDynamicStateCreateInfo const & rhs)
```

AST · строки 69764–69767

```
69765 Инициализирует — : PipelineDynamicStateCreateInfo( *reinterpret_cast<PipelineDynamicStateCreateInfo const *>( &rhs ) )
69766 Пустое тело функции.
```

<a id="sym-1963806"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::PipelineDynamicStateCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69770 · function

```
VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::PipelineDynamicStateCreateInfo(PipelineDynamicStateCreateFlags flags_,ArrayProxyNoTemporaries<const DynamicState> const & dynamicStates_,const void * pNext_=nullptr)
```

AST · строки 69770–69775

```
69773 Инициализирует — : pNext( pNext_ ), flags( flags_ ), dynamicStateCount( static_cast<uint32_t>( dynamicStates_.size() ) ), pDynamicStates( dynamicStates_.data() )
69774 Пустое тело функции.
```

<a id="sym-1963807"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69778 · prototype

```
PipelineDynamicStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator =(PipelineDynamicStateCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963808"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69781 · function

```
PipelineDynamicStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator =(VkPipelineDynamicStateCreateInfo const & rhs)
```

Границы Ctags · строки 69781–69785

```
69783 Записывает в *this значение *reinterpret_cast<PipelineDynamicStateCreateInfo const *>( &rhs )
69784 Возвращает *this
```

<a id="sym-1963809"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69788 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDynamicStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 69788–69792

```
69790 Записывает в pNext значение pNext_
69791 Возвращает *this
```

<a id="sym-1963810"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69794 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDynamicStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 69794–69798

```
69796 Записывает в pNext значение pNext_
69797 Возвращает std::move( *this )
```

<a id="sym-1963811"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69800 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDynamicStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setFlags(PipelineDynamicStateCreateFlags flags_)
```

Границы Ctags · строки 69800–69804

```
69802 Записывает в flags значение flags_
69803 Возвращает *this
```

<a id="sym-1963812"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69806 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDynamicStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setFlags(PipelineDynamicStateCreateFlags flags_)
```

Границы Ctags · строки 69806–69810

```
69808 Записывает в flags значение flags_
69809 Возвращает std::move( *this )
```

<a id="sym-1963813"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setDynamicStateCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69812 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDynamicStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setDynamicStateCount(uint32_t dynamicStateCount_)
```

Границы Ctags · строки 69812–69816

```
69814 Записывает в dynamicStateCount значение dynamicStateCount_
69815 Возвращает *this
```

<a id="sym-1963814"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setDynamicStateCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69818 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDynamicStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setDynamicStateCount(uint32_t dynamicStateCount_)
```

Границы Ctags · строки 69818–69822

```
69820 Записывает в dynamicStateCount значение dynamicStateCount_
69821 Возвращает std::move( *this )
```

<a id="sym-1963815"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setPDynamicStates

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69824 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDynamicStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setPDynamicStates(const DynamicState * pDynamicStates_)
```

Границы Ctags · строки 69824–69828

```
69826 Записывает в pDynamicStates значение pDynamicStates_
69827 Возвращает *this
```

<a id="sym-1963816"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setPDynamicStates

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69830 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineDynamicStateCreateInfo && VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setPDynamicStates(const DynamicState * pDynamicStates_)
```

Границы Ctags · строки 69830–69834

```
69832 Записывает в pDynamicStates значение pDynamicStates_
69833 Возвращает std::move( *this )
```

<a id="sym-1963817"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setDynamicStates

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69837 · function

```
PipelineDynamicStateCreateInfo & VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::setDynamicStates(ArrayProxyNoTemporaries<const DynamicState> const & dynamicStates_)
```

Границы Ctags · строки 69837–69842

```
69839 Записывает в dynamicStateCount значение static_cast<uint32_t>( dynamicStates_.size() )
69840 Записывает в pDynamicStates значение dynamicStates_.data()
69841 Возвращает *this
```

<a id="sym-1963818"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator VkPipelineDynamicStateCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69846 · function

```
VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator VkPipelineDynamicStateCreateInfo const&() const
```

Границы Ctags · строки 69846–69849

```
69848 Возвращает *reinterpret_cast<const VkPipelineDynamicStateCreateInfo *>( this )
```

<a id="sym-1963819"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator VkPipelineDynamicStateCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69851 · function

```
VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator VkPipelineDynamicStateCreateInfo&()
```

Границы Ctags · строки 69851–69854

```
69853 Возвращает *reinterpret_cast<VkPipelineDynamicStateCreateInfo *>( this )
```

<a id="sym-1963820"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator VkPipelineDynamicStateCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69856 · function

```
VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator VkPipelineDynamicStateCreateInfo const*() const
```

Границы Ctags · строки 69856–69859

```
69858 Возвращает reinterpret_cast<const VkPipelineDynamicStateCreateInfo *>( this )
```

<a id="sym-1963821"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator VkPipelineDynamicStateCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69861 · function

```
VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator VkPipelineDynamicStateCreateInfo*()
```

Границы Ctags · строки 69861–69864

```
69863 Возвращает reinterpret_cast<VkPipelineDynamicStateCreateInfo *>( this )
```

<a id="sym-1963822"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69868 · function

```
std::tuple<StructureType const &,const void * const &,PipelineDynamicStateCreateFlags const &,uint32_t const &,const DynamicState * const &> VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, dynamicStateCount, pDynamicStates . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69868–69871

```
69870 Возвращает std::tie( sType, pNext, flags, dynamicStateCount, pDynamicStates )
```

<a id="sym-1963823"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69875 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator <=>(PipelineDynamicStateCreateInfo const &) const
```

Явное объявление · строки 69875–69875

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963824"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69877 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator ==(PipelineDynamicStateCreateInfo const & rhs) const
```

AST · строки 69877–69885

```
69879 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
69880   Возвращает this->reflect() == rhs.reflect()
69881   Ветка препроцессора — # else
69882     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( dynamicStateCount == rhs.dynamicStateCount ) && ( pDynamicStates == rhs.pDynamicStates )
```

<a id="sym-1963825"></a>

## VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69887 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo::operator !=(PipelineDynamicStateCreateInfo const & rhs) const
```

AST · строки 69887–69890

```
69889 Возвращает !operator==( rhs )
```

<a id="sym-1963826"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::GraphicsPipelineCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69924 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::GraphicsPipelineCreateInfo(PipelineCreateFlags flags_={},uint32_t stageCount_={},const PipelineShaderStageCreateInfo * pStages_={},const PipelineVertexInputStateCreateInfo * pVertexInputState_={},const PipelineInputAssemblyStateCreateInfo * pInputAssemblyState_={},const PipelineTessellationStateCreateInfo * pTessellationState_={},const PipelineViewportStateCreateInfo * pViewportState_={},const PipelineRasterizationStateCreateInfo * pRasterizationState_={},const PipelineMultisampleStateCreateInfo * pMultisampleState_={},const PipelineDepthStencilStateCreateInfo * pDepthStencilState_={},const PipelineColorBlendStateCreateInfo * pColorBlendState_={},const PipelineDynamicStateCreateInfo * pDynamicState_={},PipelineLayout layout_={},RenderPass renderPass_={},uint32_t subpass_={},Pipeline basePipelineHandle_={},int32_t basePipelineIndex_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 69924–69961

```
69960 Пустое тело функции.
```

<a id="sym-1963827"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::GraphicsPipelineCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69963 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::GraphicsPipelineCreateInfo(GraphicsPipelineCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963828"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::GraphicsPipelineCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69965 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::GraphicsPipelineCreateInfo(VkGraphicsPipelineCreateInfo const & rhs)
```

AST · строки 69965–69968

```
69966 Инициализирует — : GraphicsPipelineCreateInfo( *reinterpret_cast<GraphicsPipelineCreateInfo const *>( &rhs ) )
69967 Пустое тело функции.
```

<a id="sym-1963829"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::GraphicsPipelineCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 69971 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::GraphicsPipelineCreateInfo(PipelineCreateFlags flags_,ArrayProxyNoTemporaries<const PipelineShaderStageCreateInfo> const & stages_,const PipelineVertexInputStateCreateInfo * pVertexInputState_={},const PipelineInputAssemblyStateCreateInfo * pInputAssemblyState_={},const PipelineTessellationStateCreateInfo * pTessellationState_={},const PipelineViewportStateCreateInfo * pViewportState_={},const PipelineRasterizationStateCreateInfo * pRasterizationState_={},const PipelineMultisampleStateCreateInfo * pMultisampleState_={},const PipelineDepthStencilStateCreateInfo * pDepthStencilState_={},const PipelineColorBlendStateCreateInfo * pColorBlendState_={},const PipelineDynamicStateCreateInfo * pDynamicState_={},PipelineLayout layout_={},RenderPass renderPass_={},uint32_t subpass_={},Pipeline basePipelineHandle_={},int32_t basePipelineIndex_={},const void * pNext_=nullptr)
```

AST · строки 69971–70007

```
69988 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , stageCount( static_cast<uint32_t>( stages_.size() ) ) , pStages( stages_.data() ) , pVertexInputState( pVertexInputState_ ) , pInputAssemblyState( pInputAssemblyState_ ) , pTessellationState( pTessellationState_ ) , pViewportState( pViewportState_ ) , pRasterizationState( pRasterizationState_ ) , pMultisampleState( pMultisampleState_ ) , pDepthStencilState( pDepthStencilState_ ) , pColorBlendState( pColorBlendState_ ) , pDynamicState( pDynamicState_ ) , layout( layout_ ) , renderPass( renderPass_ ) , subpass( subpass_ ) , basePipelineHandle( basePipelineHandle_ ) , basePipelineIndex( basePipelineIndex_ )
70006 Пустое тело функции.
```

<a id="sym-1963830"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70010 · prototype

```
GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator =(GraphicsPipelineCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963831"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70013 · function

```
GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator =(VkGraphicsPipelineCreateInfo const & rhs)
```

Границы Ctags · строки 70013–70017

```
70015 Записывает в *this значение *reinterpret_cast<GraphicsPipelineCreateInfo const *>( &rhs )
70016 Возвращает *this
```

<a id="sym-1963832"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70020 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 70020–70024

```
70022 Записывает в pNext значение pNext_
70023 Возвращает *this
```

<a id="sym-1963833"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70026 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 70026–70030

```
70028 Записывает в pNext значение pNext_
70029 Возвращает std::move( *this )
```

<a id="sym-1963834"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70032 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setFlags(PipelineCreateFlags flags_)
```

Границы Ctags · строки 70032–70036

```
70034 Записывает в flags значение flags_
70035 Возвращает *this
```

<a id="sym-1963835"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70038 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setFlags(PipelineCreateFlags flags_)
```

Границы Ctags · строки 70038–70042

```
70040 Записывает в flags значение flags_
70041 Возвращает std::move( *this )
```

<a id="sym-1963836"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setStageCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70044 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setStageCount(uint32_t stageCount_)
```

Границы Ctags · строки 70044–70048

```
70046 Записывает в stageCount значение stageCount_
70047 Возвращает *this
```

<a id="sym-1963837"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setStageCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70050 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setStageCount(uint32_t stageCount_)
```

Границы Ctags · строки 70050–70054

```
70052 Записывает в stageCount значение stageCount_
70053 Возвращает std::move( *this )
```

<a id="sym-1963838"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70056 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPStages(const PipelineShaderStageCreateInfo * pStages_)
```

Границы Ctags · строки 70056–70060

```
70058 Записывает в pStages значение pStages_
70059 Возвращает *this
```

<a id="sym-1963839"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70062 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPStages(const PipelineShaderStageCreateInfo * pStages_)
```

Границы Ctags · строки 70062–70066

```
70064 Записывает в pStages значение pStages_
70065 Возвращает std::move( *this )
```

<a id="sym-1963840"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70069 · function

```
GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setStages(ArrayProxyNoTemporaries<const PipelineShaderStageCreateInfo> const & stages_)
```

Границы Ctags · строки 70069–70074

```
70071 Записывает в stageCount значение static_cast<uint32_t>( stages_.size() )
70072 Записывает в pStages значение stages_.data()
70073 Возвращает *this
```

<a id="sym-1963841"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPVertexInputState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70077 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPVertexInputState(const PipelineVertexInputStateCreateInfo * pVertexInputState_)
```

Границы Ctags · строки 70077–70082

```
70080 Записывает в pVertexInputState значение pVertexInputState_
70081 Возвращает *this
```

<a id="sym-1963842"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPVertexInputState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70084 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPVertexInputState(const PipelineVertexInputStateCreateInfo * pVertexInputState_)
```

Границы Ctags · строки 70084–70089

```
70087 Записывает в pVertexInputState значение pVertexInputState_
70088 Возвращает std::move( *this )
```

<a id="sym-1963843"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPInputAssemblyState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70091 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPInputAssemblyState(const PipelineInputAssemblyStateCreateInfo * pInputAssemblyState_)
```

Границы Ctags · строки 70091–70096

```
70094 Записывает в pInputAssemblyState значение pInputAssemblyState_
70095 Возвращает *this
```

<a id="sym-1963844"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPInputAssemblyState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70098 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPInputAssemblyState(const PipelineInputAssemblyStateCreateInfo * pInputAssemblyState_)
```

Границы Ctags · строки 70098–70103

```
70101 Записывает в pInputAssemblyState значение pInputAssemblyState_
70102 Возвращает std::move( *this )
```

<a id="sym-1963845"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPTessellationState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70105 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPTessellationState(const PipelineTessellationStateCreateInfo * pTessellationState_)
```

Границы Ctags · строки 70105–70110

```
70108 Записывает в pTessellationState значение pTessellationState_
70109 Возвращает *this
```

<a id="sym-1963846"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPTessellationState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70112 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPTessellationState(const PipelineTessellationStateCreateInfo * pTessellationState_)
```

Границы Ctags · строки 70112–70117

```
70115 Записывает в pTessellationState значение pTessellationState_
70116 Возвращает std::move( *this )
```

<a id="sym-1963847"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPViewportState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70119 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPViewportState(const PipelineViewportStateCreateInfo * pViewportState_)
```

Границы Ctags · строки 70119–70123

```
70121 Записывает в pViewportState значение pViewportState_
70122 Возвращает *this
```

<a id="sym-1963848"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPViewportState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70125 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPViewportState(const PipelineViewportStateCreateInfo * pViewportState_)
```

Границы Ctags · строки 70125–70129

```
70127 Записывает в pViewportState значение pViewportState_
70128 Возвращает std::move( *this )
```

<a id="sym-1963849"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPRasterizationState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70131 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPRasterizationState(const PipelineRasterizationStateCreateInfo * pRasterizationState_)
```

Границы Ctags · строки 70131–70136

```
70134 Записывает в pRasterizationState значение pRasterizationState_
70135 Возвращает *this
```

<a id="sym-1963850"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPRasterizationState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70138 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPRasterizationState(const PipelineRasterizationStateCreateInfo * pRasterizationState_)
```

Границы Ctags · строки 70138–70143

```
70141 Записывает в pRasterizationState значение pRasterizationState_
70142 Возвращает std::move( *this )
```

<a id="sym-1963851"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPMultisampleState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70145 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPMultisampleState(const PipelineMultisampleStateCreateInfo * pMultisampleState_)
```

Границы Ctags · строки 70145–70150

```
70148 Записывает в pMultisampleState значение pMultisampleState_
70149 Возвращает *this
```

<a id="sym-1963852"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPMultisampleState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70152 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPMultisampleState(const PipelineMultisampleStateCreateInfo * pMultisampleState_)
```

Границы Ctags · строки 70152–70157

```
70155 Записывает в pMultisampleState значение pMultisampleState_
70156 Возвращает std::move( *this )
```

<a id="sym-1963853"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPDepthStencilState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70159 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPDepthStencilState(const PipelineDepthStencilStateCreateInfo * pDepthStencilState_)
```

Границы Ctags · строки 70159–70164

```
70162 Записывает в pDepthStencilState значение pDepthStencilState_
70163 Возвращает *this
```

<a id="sym-1963854"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPDepthStencilState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70166 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPDepthStencilState(const PipelineDepthStencilStateCreateInfo * pDepthStencilState_)
```

Границы Ctags · строки 70166–70171

```
70169 Записывает в pDepthStencilState значение pDepthStencilState_
70170 Возвращает std::move( *this )
```

<a id="sym-1963855"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPColorBlendState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70173 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPColorBlendState(const PipelineColorBlendStateCreateInfo * pColorBlendState_)
```

Границы Ctags · строки 70173–70178

```
70176 Записывает в pColorBlendState значение pColorBlendState_
70177 Возвращает *this
```

<a id="sym-1963856"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPColorBlendState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70180 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPColorBlendState(const PipelineColorBlendStateCreateInfo * pColorBlendState_)
```

Границы Ctags · строки 70180–70185

```
70183 Записывает в pColorBlendState значение pColorBlendState_
70184 Возвращает std::move( *this )
```

<a id="sym-1963857"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPDynamicState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70187 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPDynamicState(const PipelineDynamicStateCreateInfo * pDynamicState_)
```

Границы Ctags · строки 70187–70191

```
70189 Записывает в pDynamicState значение pDynamicState_
70190 Возвращает *this
```

<a id="sym-1963858"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPDynamicState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70193 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setPDynamicState(const PipelineDynamicStateCreateInfo * pDynamicState_)
```

Границы Ctags · строки 70193–70197

```
70195 Записывает в pDynamicState значение pDynamicState_
70196 Возвращает std::move( *this )
```

<a id="sym-1963859"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70199 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 70199–70203

```
70201 Записывает в layout значение layout_
70202 Возвращает *this
```

<a id="sym-1963860"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70205 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 70205–70209

```
70207 Записывает в layout значение layout_
70208 Возвращает std::move( *this )
```

<a id="sym-1963861"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70211 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setRenderPass(RenderPass renderPass_)
```

Границы Ctags · строки 70211–70215

```
70213 Записывает в renderPass значение renderPass_
70214 Возвращает *this
```

<a id="sym-1963862"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70217 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setRenderPass(RenderPass renderPass_)
```

Границы Ctags · строки 70217–70221

```
70219 Записывает в renderPass значение renderPass_
70220 Возвращает std::move( *this )
```

<a id="sym-1963863"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70223 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setSubpass(uint32_t subpass_)
```

Границы Ctags · строки 70223–70227

```
70225 Записывает в subpass значение subpass_
70226 Возвращает *this
```

<a id="sym-1963864"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70229 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setSubpass(uint32_t subpass_)
```

Границы Ctags · строки 70229–70233

```
70231 Записывает в subpass значение subpass_
70232 Возвращает std::move( *this )
```

<a id="sym-1963865"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setBasePipelineHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70235 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setBasePipelineHandle(Pipeline basePipelineHandle_)
```

Границы Ctags · строки 70235–70239

```
70237 Записывает в basePipelineHandle значение basePipelineHandle_
70238 Возвращает *this
```

<a id="sym-1963866"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setBasePipelineHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70241 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setBasePipelineHandle(Pipeline basePipelineHandle_)
```

Границы Ctags · строки 70241–70245

```
70243 Записывает в basePipelineHandle значение basePipelineHandle_
70244 Возвращает std::move( *this )
```

<a id="sym-1963867"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setBasePipelineIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70247 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo & VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setBasePipelineIndex(int32_t basePipelineIndex_)
```

Границы Ctags · строки 70247–70251

```
70249 Записывает в basePipelineIndex значение basePipelineIndex_
70250 Возвращает *this
```

<a id="sym-1963868"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setBasePipelineIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70253 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineCreateInfo && VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::setBasePipelineIndex(int32_t basePipelineIndex_)
```

Границы Ctags · строки 70253–70257

```
70255 Записывает в basePipelineIndex значение basePipelineIndex_
70256 Возвращает std::move( *this )
```

<a id="sym-1963869"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator VkGraphicsPipelineCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70260 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator VkGraphicsPipelineCreateInfo const&() const
```

Границы Ctags · строки 70260–70263

```
70262 Возвращает *reinterpret_cast<const VkGraphicsPipelineCreateInfo *>( this )
```

<a id="sym-1963870"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator VkGraphicsPipelineCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70265 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator VkGraphicsPipelineCreateInfo&()
```

Границы Ctags · строки 70265–70268

```
70267 Возвращает *reinterpret_cast<VkGraphicsPipelineCreateInfo *>( this )
```

<a id="sym-1963871"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator VkGraphicsPipelineCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70270 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator VkGraphicsPipelineCreateInfo const*() const
```

Границы Ctags · строки 70270–70273

```
70272 Возвращает reinterpret_cast<const VkGraphicsPipelineCreateInfo *>( this )
```

<a id="sym-1963872"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator VkGraphicsPipelineCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70275 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator VkGraphicsPipelineCreateInfo*()
```

Границы Ctags · строки 70275–70278

```
70277 Возвращает reinterpret_cast<VkGraphicsPipelineCreateInfo *>( this )
```

<a id="sym-1963873"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70300 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, stageCount, pStages, pVertexInputState, pInputAssemblyState, pTessellationState, pViewportState, pRasterizationState, pMultisampleState, pDepthStencilState, pColorBlendState, pDynamicState, layout, renderPass, subpass, basePipelineHandle, basePipelineIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70300–70321

```
70302 Возвращает std::tie( sType, pNext, flags, stageCount, pStages, pVertexInputState, pInputAssemblyState, pTessellationState, pViewportState, pRasterizationState, pMultisampleState, pDepthStencilState, pColorBlendState, pDynamicState, layout, renderPass, subpass, basePipelineHandle, basePipelineIndex )
```

<a id="sym-1963874"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70325 · prototype

```
auto VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator <=>(GraphicsPipelineCreateInfo const &) const
```

Явное объявление · строки 70325–70325

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963875"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70327 · function

```
bool VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator ==(GraphicsPipelineCreateInfo const & rhs) const
```

AST · строки 70327–70340

```
70329 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
70330   Возвращает this->reflect() == rhs.reflect()
70331   Ветка препроцессора — # else
70332     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( stageCount == rhs.stageCount ) && ( pStages == rhs.pStages ) && ( pVertexInputState == rhs.pVertexInputState ) && ( pInputAssemblyState == rhs.pInputAssemblyState ) && ( pTessellationState == rhs.pTessellationState ) && ( pViewportState == rhs.pViewportState ) && ( pRasterizationState == rhs.pRasterizationState ) && ( pMultisampleState == rhs.pMultisampleState ) && ( pDepthStencilState == rhs.pDepthStencilState ) && ( pColorBlendState == rhs.pColorBlendState ) && ( pDynamicState == rhs.pDynamicState ) && ( layout == rhs.layout ) && ( renderPass == rhs.renderPass ) && ( subpass == rhs.subpass ) && ( basePipelineHandle == rhs.basePipelineHandle ) && ( basePipelineIndex == rhs.basePipelineIndex )
```

<a id="sym-1963876"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70342 · function

```
bool VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo::operator !=(GraphicsPipelineCreateInfo const & rhs) const
```

AST · строки 70342–70345

```
70344 Возвращает !operator==( rhs )
```

<a id="sym-1963877"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::GraphicsPipelineLibraryCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70394 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::GraphicsPipelineLibraryCreateInfoEXT(GraphicsPipelineLibraryFlagsEXT flags_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 70394–70398

```
70397 Пустое тело функции.
```

<a id="sym-1963878"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::GraphicsPipelineLibraryCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70400 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::GraphicsPipelineLibraryCreateInfoEXT(GraphicsPipelineLibraryCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963879"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::GraphicsPipelineLibraryCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70402 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::GraphicsPipelineLibraryCreateInfoEXT(VkGraphicsPipelineLibraryCreateInfoEXT const & rhs)
```

AST · строки 70402–70405

```
70403 Инициализирует — : GraphicsPipelineLibraryCreateInfoEXT( *reinterpret_cast<GraphicsPipelineLibraryCreateInfoEXT const *>( &rhs ) )
70404 Пустое тело функции.
```

<a id="sym-1963880"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70407 · prototype

```
GraphicsPipelineLibraryCreateInfoEXT & VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator =(GraphicsPipelineLibraryCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963881"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70410 · function

```
GraphicsPipelineLibraryCreateInfoEXT & VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator =(VkGraphicsPipelineLibraryCreateInfoEXT const & rhs)
```

Границы Ctags · строки 70410–70414

```
70412 Записывает в *this значение *reinterpret_cast<GraphicsPipelineLibraryCreateInfoEXT const *>( &rhs )
70413 Возвращает *this
```

<a id="sym-1963882"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70417 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineLibraryCreateInfoEXT & VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 70417–70421

```
70419 Записывает в pNext значение pNext_
70420 Возвращает *this
```

<a id="sym-1963883"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70423 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineLibraryCreateInfoEXT && VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 70423–70427

```
70425 Записывает в pNext значение pNext_
70426 Возвращает std::move( *this )
```

<a id="sym-1963884"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70429 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineLibraryCreateInfoEXT & VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::setFlags(GraphicsPipelineLibraryFlagsEXT flags_)
```

Границы Ctags · строки 70429–70433

```
70431 Записывает в flags значение flags_
70432 Возвращает *this
```

<a id="sym-1963885"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70435 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineLibraryCreateInfoEXT && VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::setFlags(GraphicsPipelineLibraryFlagsEXT flags_)
```

Границы Ctags · строки 70435–70439

```
70437 Записывает в flags значение flags_
70438 Возвращает std::move( *this )
```

<a id="sym-1963886"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator VkGraphicsPipelineLibraryCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70442 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator VkGraphicsPipelineLibraryCreateInfoEXT const&() const
```

Границы Ctags · строки 70442–70445

```
70444 Возвращает *reinterpret_cast<const VkGraphicsPipelineLibraryCreateInfoEXT *>( this )
```

<a id="sym-1963887"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator VkGraphicsPipelineLibraryCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70447 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator VkGraphicsPipelineLibraryCreateInfoEXT&()
```

Границы Ctags · строки 70447–70450

```
70449 Возвращает *reinterpret_cast<VkGraphicsPipelineLibraryCreateInfoEXT *>( this )
```

<a id="sym-1963888"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator VkGraphicsPipelineLibraryCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70452 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator VkGraphicsPipelineLibraryCreateInfoEXT const*() const
```

Границы Ctags · строки 70452–70455

```
70454 Возвращает reinterpret_cast<const VkGraphicsPipelineLibraryCreateInfoEXT *>( this )
```

<a id="sym-1963889"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator VkGraphicsPipelineLibraryCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70457 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator VkGraphicsPipelineLibraryCreateInfoEXT*()
```

Границы Ctags · строки 70457–70460

```
70459 Возвращает reinterpret_cast<VkGraphicsPipelineLibraryCreateInfoEXT *>( this )
```

<a id="sym-1963890"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70463 · function

```
std::tuple<StructureType const &,const void * const &,GraphicsPipelineLibraryFlagsEXT const &> VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 70463–70466

```
70465 Возвращает std::tie( sType, pNext, flags )
```

<a id="sym-1963891"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70470 · prototype

```
auto VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator <=>(GraphicsPipelineLibraryCreateInfoEXT const &) const
```

Явное объявление · строки 70470–70470

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963892"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70472 · function

```
bool VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator ==(GraphicsPipelineLibraryCreateInfoEXT const & rhs) const
```

AST · строки 70472–70479

```
70474 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
70475   Возвращает this->reflect() == rhs.reflect()
70476   Ветка препроцессора — # else
70477     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags )
```

<a id="sym-1963893"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70481 · function

```
bool VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT::operator !=(GraphicsPipelineLibraryCreateInfoEXT const & rhs) const
```

AST · строки 70481–70484

```
70483 Возвращает !operator==( rhs )
```

<a id="sym-1963894"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::GraphicsShaderGroupCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70517 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::GraphicsShaderGroupCreateInfoNV(uint32_t stageCount_={},const PipelineShaderStageCreateInfo * pStages_={},const PipelineVertexInputStateCreateInfo * pVertexInputState_={},const PipelineTessellationStateCreateInfo * pTessellationState_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 70517–70528

```
70527 Пустое тело функции.
```

<a id="sym-1963895"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::GraphicsShaderGroupCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70530 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::GraphicsShaderGroupCreateInfoNV(GraphicsShaderGroupCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963896"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::GraphicsShaderGroupCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70532 · function

```
VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::GraphicsShaderGroupCreateInfoNV(VkGraphicsShaderGroupCreateInfoNV const & rhs)
```

AST · строки 70532–70535

```
70533 Инициализирует — : GraphicsShaderGroupCreateInfoNV( *reinterpret_cast<GraphicsShaderGroupCreateInfoNV const *>( &rhs ) )
70534 Пустое тело функции.
```

<a id="sym-1963897"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::GraphicsShaderGroupCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70538 · function

```
VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::GraphicsShaderGroupCreateInfoNV(ArrayProxyNoTemporaries<const PipelineShaderStageCreateInfo> const & stages_,const PipelineVertexInputStateCreateInfo * pVertexInputState_={},const PipelineTessellationStateCreateInfo * pTessellationState_={},const void * pNext_=nullptr)
```

AST · строки 70538–70548

```
70542 Инициализирует — : pNext( pNext_ ) , stageCount( static_cast<uint32_t>( stages_.size() ) ) , pStages( stages_.data() ) , pVertexInputState( pVertexInputState_ ) , pTessellationState( pTessellationState_ )
70547 Пустое тело функции.
```

<a id="sym-1963898"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70551 · prototype

```
GraphicsShaderGroupCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator =(GraphicsShaderGroupCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963899"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70554 · function

```
GraphicsShaderGroupCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator =(VkGraphicsShaderGroupCreateInfoNV const & rhs)
```

Границы Ctags · строки 70554–70558

```
70556 Записывает в *this значение *reinterpret_cast<GraphicsShaderGroupCreateInfoNV const *>( &rhs )
70557 Возвращает *this
```

<a id="sym-1963900"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70561 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsShaderGroupCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 70561–70565

```
70563 Записывает в pNext значение pNext_
70564 Возвращает *this
```

<a id="sym-1963901"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70567 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsShaderGroupCreateInfoNV && VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 70567–70571

```
70569 Записывает в pNext значение pNext_
70570 Возвращает std::move( *this )
```

<a id="sym-1963902"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setStageCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70573 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsShaderGroupCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setStageCount(uint32_t stageCount_)
```

Границы Ctags · строки 70573–70577

```
70575 Записывает в stageCount значение stageCount_
70576 Возвращает *this
```

<a id="sym-1963903"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setStageCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70579 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsShaderGroupCreateInfoNV && VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setStageCount(uint32_t stageCount_)
```

Границы Ctags · строки 70579–70583

```
70581 Записывает в stageCount значение stageCount_
70582 Возвращает std::move( *this )
```

<a id="sym-1963904"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setPStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70585 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsShaderGroupCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setPStages(const PipelineShaderStageCreateInfo * pStages_)
```

Границы Ctags · строки 70585–70589

```
70587 Записывает в pStages значение pStages_
70588 Возвращает *this
```

<a id="sym-1963905"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setPStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70591 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsShaderGroupCreateInfoNV && VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setPStages(const PipelineShaderStageCreateInfo * pStages_)
```

Границы Ctags · строки 70591–70595

```
70593 Записывает в pStages значение pStages_
70594 Возвращает std::move( *this )
```

<a id="sym-1963906"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70598 · function

```
GraphicsShaderGroupCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setStages(ArrayProxyNoTemporaries<const PipelineShaderStageCreateInfo> const & stages_)
```

Границы Ctags · строки 70598–70603

```
70600 Записывает в stageCount значение static_cast<uint32_t>( stages_.size() )
70601 Записывает в pStages значение stages_.data()
70602 Возвращает *this
```

<a id="sym-1963907"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setPVertexInputState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70606 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsShaderGroupCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setPVertexInputState(const PipelineVertexInputStateCreateInfo * pVertexInputState_)
```

Границы Ctags · строки 70606–70611

```
70609 Записывает в pVertexInputState значение pVertexInputState_
70610 Возвращает *this
```

<a id="sym-1963908"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setPVertexInputState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70613 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsShaderGroupCreateInfoNV && VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setPVertexInputState(const PipelineVertexInputStateCreateInfo * pVertexInputState_)
```

Границы Ctags · строки 70613–70618

```
70616 Записывает в pVertexInputState значение pVertexInputState_
70617 Возвращает std::move( *this )
```

<a id="sym-1963909"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setPTessellationState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70620 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsShaderGroupCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setPTessellationState(const PipelineTessellationStateCreateInfo * pTessellationState_)
```

Границы Ctags · строки 70620–70625

```
70623 Записывает в pTessellationState значение pTessellationState_
70624 Возвращает *this
```

<a id="sym-1963910"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setPTessellationState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70627 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsShaderGroupCreateInfoNV && VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::setPTessellationState(const PipelineTessellationStateCreateInfo * pTessellationState_)
```

Границы Ctags · строки 70627–70632

```
70630 Записывает в pTessellationState значение pTessellationState_
70631 Возвращает std::move( *this )
```

<a id="sym-1963911"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator VkGraphicsShaderGroupCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70635 · function

```
VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator VkGraphicsShaderGroupCreateInfoNV const&() const
```

Границы Ctags · строки 70635–70638

```
70637 Возвращает *reinterpret_cast<const VkGraphicsShaderGroupCreateInfoNV *>( this )
```

<a id="sym-1963912"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator VkGraphicsShaderGroupCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70640 · function

```
VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator VkGraphicsShaderGroupCreateInfoNV&()
```

Границы Ctags · строки 70640–70643

```
70642 Возвращает *reinterpret_cast<VkGraphicsShaderGroupCreateInfoNV *>( this )
```

<a id="sym-1963913"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator VkGraphicsShaderGroupCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70645 · function

```
VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator VkGraphicsShaderGroupCreateInfoNV const*() const
```

Границы Ctags · строки 70645–70648

```
70647 Возвращает reinterpret_cast<const VkGraphicsShaderGroupCreateInfoNV *>( this )
```

<a id="sym-1963914"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator VkGraphicsShaderGroupCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70650 · function

```
VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator VkGraphicsShaderGroupCreateInfoNV*()
```

Границы Ctags · строки 70650–70653

```
70652 Возвращает reinterpret_cast<VkGraphicsShaderGroupCreateInfoNV *>( this )
```

<a id="sym-1963915"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70662 · function

```
VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stageCount, pStages, pVertexInputState, pTessellationState . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70662–70665

```
70664 Возвращает std::tie( sType, pNext, stageCount, pStages, pVertexInputState, pTessellationState )
```

<a id="sym-1963916"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70669 · prototype

```
auto VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator <=>(GraphicsShaderGroupCreateInfoNV const &) const
```

Явное объявление · строки 70669–70669

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963917"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70671 · function

```
bool VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator ==(GraphicsShaderGroupCreateInfoNV const & rhs) const
```

AST · строки 70671–70679

```
70673 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
70674   Возвращает this->reflect() == rhs.reflect()
70675   Ветка препроцессора — # else
70676     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( stageCount == rhs.stageCount ) && ( pStages == rhs.pStages ) && ( pVertexInputState == rhs.pVertexInputState ) && ( pTessellationState == rhs.pTessellationState )
```

<a id="sym-1963918"></a>

## VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70681 · function

```
bool VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV::operator !=(GraphicsShaderGroupCreateInfoNV const & rhs) const
```

AST · строки 70681–70684

```
70683 Возвращает !operator==( rhs )
```

<a id="sym-1963919"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::GraphicsPipelineShaderGroupsCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70720 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::GraphicsPipelineShaderGroupsCreateInfoNV(uint32_t groupCount_={},const GraphicsShaderGroupCreateInfoNV * pGroups_={},uint32_t pipelineCount_={},const Pipeline * pPipelines_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 70720–70731

```
70730 Пустое тело функции.
```

<a id="sym-1963920"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::GraphicsPipelineShaderGroupsCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70733 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::GraphicsPipelineShaderGroupsCreateInfoNV(GraphicsPipelineShaderGroupsCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963921"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::GraphicsPipelineShaderGroupsCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70735 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::GraphicsPipelineShaderGroupsCreateInfoNV(VkGraphicsPipelineShaderGroupsCreateInfoNV const & rhs)
```

AST · строки 70735–70738

```
70736 Инициализирует — : GraphicsPipelineShaderGroupsCreateInfoNV( *reinterpret_cast<GraphicsPipelineShaderGroupsCreateInfoNV const *>( &rhs ) )
70737 Пустое тело функции.
```

<a id="sym-1963922"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::GraphicsPipelineShaderGroupsCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70741 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::GraphicsPipelineShaderGroupsCreateInfoNV(ArrayProxyNoTemporaries<const GraphicsShaderGroupCreateInfoNV> const & groups_,ArrayProxyNoTemporaries<const Pipeline> const & pipelines_={},const void * pNext_=nullptr)
```

AST · строки 70741–70750

```
70744 Инициализирует — : pNext( pNext_ ) , groupCount( static_cast<uint32_t>( groups_.size() ) ) , pGroups( groups_.data() ) , pipelineCount( static_cast<uint32_t>( pipelines_.size() ) ) , pPipelines( pipelines_.data() )
70749 Пустое тело функции.
```

<a id="sym-1963923"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70753 · prototype

```
GraphicsPipelineShaderGroupsCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator =(GraphicsPipelineShaderGroupsCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963924"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70756 · function

```
GraphicsPipelineShaderGroupsCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator =(VkGraphicsPipelineShaderGroupsCreateInfoNV const & rhs)
```

Границы Ctags · строки 70756–70760

```
70758 Записывает в *this значение *reinterpret_cast<GraphicsPipelineShaderGroupsCreateInfoNV const *>( &rhs )
70759 Возвращает *this
```

<a id="sym-1963925"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70763 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineShaderGroupsCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 70763–70767

```
70765 Записывает в pNext значение pNext_
70766 Возвращает *this
```

<a id="sym-1963926"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70769 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineShaderGroupsCreateInfoNV && VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 70769–70773

```
70771 Записывает в pNext значение pNext_
70772 Возвращает std::move( *this )
```

<a id="sym-1963927"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setGroupCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70775 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineShaderGroupsCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setGroupCount(uint32_t groupCount_)
```

Границы Ctags · строки 70775–70779

```
70777 Записывает в groupCount значение groupCount_
70778 Возвращает *this
```

<a id="sym-1963928"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setGroupCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70781 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineShaderGroupsCreateInfoNV && VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setGroupCount(uint32_t groupCount_)
```

Границы Ctags · строки 70781–70785

```
70783 Записывает в groupCount значение groupCount_
70784 Возвращает std::move( *this )
```

<a id="sym-1963929"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPGroups

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70787 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineShaderGroupsCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPGroups(const GraphicsShaderGroupCreateInfoNV * pGroups_)
```

Границы Ctags · строки 70787–70791

```
70789 Записывает в pGroups значение pGroups_
70790 Возвращает *this
```

<a id="sym-1963930"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPGroups

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70793 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineShaderGroupsCreateInfoNV && VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPGroups(const GraphicsShaderGroupCreateInfoNV * pGroups_)
```

Границы Ctags · строки 70793–70797

```
70795 Записывает в pGroups значение pGroups_
70796 Возвращает std::move( *this )
```

<a id="sym-1963931"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setGroups

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70800 · function

```
GraphicsPipelineShaderGroupsCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setGroups(ArrayProxyNoTemporaries<const GraphicsShaderGroupCreateInfoNV> const & groups_)
```

Границы Ctags · строки 70800–70805

```
70802 Записывает в groupCount значение static_cast<uint32_t>( groups_.size() )
70803 Записывает в pGroups значение groups_.data()
70804 Возвращает *this
```

<a id="sym-1963932"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPipelineCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70808 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineShaderGroupsCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPipelineCount(uint32_t pipelineCount_)
```

Границы Ctags · строки 70808–70812

```
70810 Записывает в pipelineCount значение pipelineCount_
70811 Возвращает *this
```

<a id="sym-1963933"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPipelineCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70814 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineShaderGroupsCreateInfoNV && VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPipelineCount(uint32_t pipelineCount_)
```

Границы Ctags · строки 70814–70818

```
70816 Записывает в pipelineCount значение pipelineCount_
70817 Возвращает std::move( *this )
```

<a id="sym-1963934"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPPipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70820 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineShaderGroupsCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPPipelines(const Pipeline * pPipelines_)
```

Границы Ctags · строки 70820–70824

```
70822 Записывает в pPipelines значение pPipelines_
70823 Возвращает *this
```

<a id="sym-1963935"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPPipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70826 · function

```
VULKAN_HPP_CONSTEXPR_14 GraphicsPipelineShaderGroupsCreateInfoNV && VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPPipelines(const Pipeline * pPipelines_)
```

Границы Ctags · строки 70826–70830

```
70828 Записывает в pPipelines значение pPipelines_
70829 Возвращает std::move( *this )
```

<a id="sym-1963936"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70833 · function

```
GraphicsPipelineShaderGroupsCreateInfoNV & VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::setPipelines(ArrayProxyNoTemporaries<const Pipeline> const & pipelines_)
```

Границы Ctags · строки 70833–70838

```
70835 Записывает в pipelineCount значение static_cast<uint32_t>( pipelines_.size() )
70836 Записывает в pPipelines значение pipelines_.data()
70837 Возвращает *this
```

<a id="sym-1963937"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator VkGraphicsPipelineShaderGroupsCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70842 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator VkGraphicsPipelineShaderGroupsCreateInfoNV const&() const
```

Границы Ctags · строки 70842–70845

```
70844 Возвращает *reinterpret_cast<const VkGraphicsPipelineShaderGroupsCreateInfoNV *>( this )
```

<a id="sym-1963938"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator VkGraphicsPipelineShaderGroupsCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70847 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator VkGraphicsPipelineShaderGroupsCreateInfoNV&()
```

Границы Ctags · строки 70847–70850

```
70849 Возвращает *reinterpret_cast<VkGraphicsPipelineShaderGroupsCreateInfoNV *>( this )
```

<a id="sym-1963939"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator VkGraphicsPipelineShaderGroupsCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70852 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator VkGraphicsPipelineShaderGroupsCreateInfoNV const*() const
```

Границы Ctags · строки 70852–70855

```
70854 Возвращает reinterpret_cast<const VkGraphicsPipelineShaderGroupsCreateInfoNV *>( this )
```

<a id="sym-1963940"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator VkGraphicsPipelineShaderGroupsCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70857 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator VkGraphicsPipelineShaderGroupsCreateInfoNV*()
```

Границы Ctags · строки 70857–70860

```
70859 Возвращает reinterpret_cast<VkGraphicsPipelineShaderGroupsCreateInfoNV *>( this )
```

<a id="sym-1963941"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70869 · function

```
VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, groupCount, pGroups, pipelineCount, pPipelines . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70869–70872

```
70871 Возвращает std::tie( sType, pNext, groupCount, pGroups, pipelineCount, pPipelines )
```

<a id="sym-1963942"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70876 · prototype

```
auto VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator <=>(GraphicsPipelineShaderGroupsCreateInfoNV const &) const
```

Явное объявление · строки 70876–70876

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963943"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70878 · function

```
bool VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator ==(GraphicsPipelineShaderGroupsCreateInfoNV const & rhs) const
```

AST · строки 70878–70886

```
70880 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
70881   Возвращает this->reflect() == rhs.reflect()
70882   Ветка препроцессора — # else
70883     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( groupCount == rhs.groupCount ) && ( pGroups == rhs.pGroups ) && ( pipelineCount == rhs.pipelineCount ) && ( pPipelines == rhs.pPipelines )
```

<a id="sym-1963944"></a>

## VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70888 · function

```
bool VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV::operator !=(GraphicsPipelineShaderGroupsCreateInfoNV const & rhs) const
```

AST · строки 70888–70891

```
70890 Возвращает !operator==( rhs )
```

<a id="sym-1963945"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::XYColorEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70923 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::XYColorEXT::XYColorEXT(float x_={},float y_={} )
```

Границы Ctags · строки 70923–70927

```
70926 Пустое тело функции.
```

<a id="sym-1963946"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::XYColorEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70929 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::XYColorEXT::XYColorEXT(XYColorEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963947"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::XYColorEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70931 · function

```
VULKAN_HPP_NAMESPACE::XYColorEXT::XYColorEXT(VkXYColorEXT const & rhs)
```

AST · строки 70931–70931

```
70931 Инициализирует — : XYColorEXT( *reinterpret_cast<XYColorEXT const *>( &rhs ) )
70931 Пустое тело функции.
```

<a id="sym-1963948"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70933 · prototype

```
XYColorEXT & VULKAN_HPP_NAMESPACE::XYColorEXT::operator =(XYColorEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963949"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70936 · function

```
XYColorEXT & VULKAN_HPP_NAMESPACE::XYColorEXT::operator =(VkXYColorEXT const & rhs)
```

Границы Ctags · строки 70936–70940

```
70938 Записывает в *this значение *reinterpret_cast<XYColorEXT const *>( &rhs )
70939 Возвращает *this
```

<a id="sym-1963950"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::setX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70943 · function

```
VULKAN_HPP_CONSTEXPR_14 XYColorEXT & VULKAN_HPP_NAMESPACE::XYColorEXT::setX(float x_)
```

Границы Ctags · строки 70943–70947

```
70945 Записывает в x значение x_
70946 Возвращает *this
```

<a id="sym-1963951"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::setX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70949 · function

```
VULKAN_HPP_CONSTEXPR_14 XYColorEXT && VULKAN_HPP_NAMESPACE::XYColorEXT::setX(float x_)
```

Границы Ctags · строки 70949–70953

```
70951 Записывает в x значение x_
70952 Возвращает std::move( *this )
```

<a id="sym-1963952"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::setY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70955 · function

```
VULKAN_HPP_CONSTEXPR_14 XYColorEXT & VULKAN_HPP_NAMESPACE::XYColorEXT::setY(float y_)
```

Границы Ctags · строки 70955–70959

```
70957 Записывает в y значение y_
70958 Возвращает *this
```

<a id="sym-1963953"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::setY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70961 · function

```
VULKAN_HPP_CONSTEXPR_14 XYColorEXT && VULKAN_HPP_NAMESPACE::XYColorEXT::setY(float y_)
```

Границы Ctags · строки 70961–70965

```
70963 Записывает в y значение y_
70964 Возвращает std::move( *this )
```

<a id="sym-1963954"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::operator VkXYColorEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70968 · function

```
VULKAN_HPP_NAMESPACE::XYColorEXT::operator VkXYColorEXT const&() const
```

Границы Ctags · строки 70968–70971

```
70970 Возвращает *reinterpret_cast<const VkXYColorEXT *>( this )
```

<a id="sym-1963955"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::operator VkXYColorEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70973 · function

```
VULKAN_HPP_NAMESPACE::XYColorEXT::operator VkXYColorEXT&()
```

Границы Ctags · строки 70973–70976

```
70975 Возвращает *reinterpret_cast<VkXYColorEXT *>( this )
```

<a id="sym-1963956"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::operator VkXYColorEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70978 · function

```
VULKAN_HPP_NAMESPACE::XYColorEXT::operator VkXYColorEXT const*() const
```

Границы Ctags · строки 70978–70981

```
70980 Возвращает reinterpret_cast<const VkXYColorEXT *>( this )
```

<a id="sym-1963957"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::operator VkXYColorEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70983 · function

```
VULKAN_HPP_NAMESPACE::XYColorEXT::operator VkXYColorEXT*()
```

Границы Ctags · строки 70983–70986

```
70985 Возвращает reinterpret_cast<VkXYColorEXT *>( this )
```

<a id="sym-1963958"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70989 · function

```
std::tuple<float const &,float const &> VULKAN_HPP_NAMESPACE::XYColorEXT::reflect() const
```

Возвращает результат std::tie с аргументами  x, y . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 70989–70992

```
70991 Возвращает std::tie( x, y )
```

<a id="sym-1963959"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70996 · prototype

```
auto VULKAN_HPP_NAMESPACE::XYColorEXT::operator <=>(XYColorEXT const &) const
```

Явное объявление · строки 70996–70996

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963960"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 70998 · function

```
bool VULKAN_HPP_NAMESPACE::XYColorEXT::operator ==(XYColorEXT const & rhs) const
```

AST · строки 70998–71005

```
71000 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
71001   Возвращает this->reflect() == rhs.reflect()
71002   Ветка препроцессора — # else
71003     Возвращает ( x == rhs.x ) && ( y == rhs.y )
```

<a id="sym-1963961"></a>

## VULKAN_HPP_NAMESPACE::XYColorEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71007 · function

```
bool VULKAN_HPP_NAMESPACE::XYColorEXT::operator !=(XYColorEXT const & rhs) const
```

AST · строки 71007–71010

```
71009 Возвращает !operator==( rhs )
```

<a id="sym-1963962"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::HdrMetadataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71035 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::HdrMetadataEXT::HdrMetadataEXT(XYColorEXT displayPrimaryRed_={},XYColorEXT displayPrimaryGreen_={},XYColorEXT displayPrimaryBlue_={},XYColorEXT whitePoint_={},float maxLuminance_={},float minLuminance_={},float maxContentLightLevel_={},float maxFrameAverageLightLevel_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 71035–71054

```
71053 Пустое тело функции.
```

<a id="sym-1963963"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::HdrMetadataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71056 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::HdrMetadataEXT::HdrMetadataEXT(HdrMetadataEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963964"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::HdrMetadataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71058 · function

```
VULKAN_HPP_NAMESPACE::HdrMetadataEXT::HdrMetadataEXT(VkHdrMetadataEXT const & rhs)
```

AST · строки 71058–71058

```
71058 Инициализирует — : HdrMetadataEXT( *reinterpret_cast<HdrMetadataEXT const *>( &rhs ) )
71058 Пустое тело функции.
```

<a id="sym-1963965"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71060 · prototype

```
HdrMetadataEXT & VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator =(HdrMetadataEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963966"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71063 · function

```
HdrMetadataEXT & VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator =(VkHdrMetadataEXT const & rhs)
```

Границы Ctags · строки 71063–71067

```
71065 Записывает в *this значение *reinterpret_cast<HdrMetadataEXT const *>( &rhs )
71066 Возвращает *this
```

<a id="sym-1963967"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71070 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT & VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 71070–71074

```
71072 Записывает в pNext значение pNext_
71073 Возвращает *this
```

<a id="sym-1963968"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71076 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT && VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 71076–71080

```
71078 Записывает в pNext значение pNext_
71079 Возвращает std::move( *this )
```

<a id="sym-1963969"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setDisplayPrimaryRed

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71082 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT & VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setDisplayPrimaryRed(XYColorEXT const & displayPrimaryRed_)
```

Границы Ctags · строки 71082–71086

```
71084 Записывает в displayPrimaryRed значение displayPrimaryRed_
71085 Возвращает *this
```

<a id="sym-1963970"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setDisplayPrimaryRed

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71088 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT && VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setDisplayPrimaryRed(XYColorEXT const & displayPrimaryRed_)
```

Границы Ctags · строки 71088–71092

```
71090 Записывает в displayPrimaryRed значение displayPrimaryRed_
71091 Возвращает std::move( *this )
```

<a id="sym-1963971"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setDisplayPrimaryGreen

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71094 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT & VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setDisplayPrimaryGreen(XYColorEXT const & displayPrimaryGreen_)
```

Границы Ctags · строки 71094–71098

```
71096 Записывает в displayPrimaryGreen значение displayPrimaryGreen_
71097 Возвращает *this
```

<a id="sym-1963972"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setDisplayPrimaryGreen

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71100 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT && VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setDisplayPrimaryGreen(XYColorEXT const & displayPrimaryGreen_)
```

Границы Ctags · строки 71100–71104

```
71102 Записывает в displayPrimaryGreen значение displayPrimaryGreen_
71103 Возвращает std::move( *this )
```

<a id="sym-1963973"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setDisplayPrimaryBlue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71106 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT & VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setDisplayPrimaryBlue(XYColorEXT const & displayPrimaryBlue_)
```

Границы Ctags · строки 71106–71110

```
71108 Записывает в displayPrimaryBlue значение displayPrimaryBlue_
71109 Возвращает *this
```

<a id="sym-1963974"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setDisplayPrimaryBlue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71112 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT && VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setDisplayPrimaryBlue(XYColorEXT const & displayPrimaryBlue_)
```

Границы Ctags · строки 71112–71116

```
71114 Записывает в displayPrimaryBlue значение displayPrimaryBlue_
71115 Возвращает std::move( *this )
```

<a id="sym-1963975"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setWhitePoint

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71118 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT & VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setWhitePoint(XYColorEXT const & whitePoint_)
```

Границы Ctags · строки 71118–71122

```
71120 Записывает в whitePoint значение whitePoint_
71121 Возвращает *this
```

<a id="sym-1963976"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setWhitePoint

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71124 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT && VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setWhitePoint(XYColorEXT const & whitePoint_)
```

Границы Ctags · строки 71124–71128

```
71126 Записывает в whitePoint значение whitePoint_
71127 Возвращает std::move( *this )
```

<a id="sym-1963977"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setMaxLuminance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71130 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT & VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setMaxLuminance(float maxLuminance_)
```

Границы Ctags · строки 71130–71134

```
71132 Записывает в maxLuminance значение maxLuminance_
71133 Возвращает *this
```

<a id="sym-1963978"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setMaxLuminance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71136 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT && VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setMaxLuminance(float maxLuminance_)
```

Границы Ctags · строки 71136–71140

```
71138 Записывает в maxLuminance значение maxLuminance_
71139 Возвращает std::move( *this )
```

<a id="sym-1963979"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setMinLuminance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71142 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT & VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setMinLuminance(float minLuminance_)
```

Границы Ctags · строки 71142–71146

```
71144 Записывает в minLuminance значение minLuminance_
71145 Возвращает *this
```

<a id="sym-1963980"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setMinLuminance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71148 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT && VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setMinLuminance(float minLuminance_)
```

Границы Ctags · строки 71148–71152

```
71150 Записывает в minLuminance значение minLuminance_
71151 Возвращает std::move( *this )
```

<a id="sym-1963981"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setMaxContentLightLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71154 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT & VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setMaxContentLightLevel(float maxContentLightLevel_)
```

Границы Ctags · строки 71154–71158

```
71156 Записывает в maxContentLightLevel значение maxContentLightLevel_
71157 Возвращает *this
```

<a id="sym-1963982"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setMaxContentLightLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71160 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT && VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setMaxContentLightLevel(float maxContentLightLevel_)
```

Границы Ctags · строки 71160–71164

```
71162 Записывает в maxContentLightLevel значение maxContentLightLevel_
71163 Возвращает std::move( *this )
```

<a id="sym-1963983"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setMaxFrameAverageLightLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71166 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT & VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setMaxFrameAverageLightLevel(float maxFrameAverageLightLevel_)
```

Границы Ctags · строки 71166–71170

```
71168 Записывает в maxFrameAverageLightLevel значение maxFrameAverageLightLevel_
71169 Возвращает *this
```

<a id="sym-1963984"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setMaxFrameAverageLightLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71172 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrMetadataEXT && VULKAN_HPP_NAMESPACE::HdrMetadataEXT::setMaxFrameAverageLightLevel(float maxFrameAverageLightLevel_)
```

Границы Ctags · строки 71172–71176

```
71174 Записывает в maxFrameAverageLightLevel значение maxFrameAverageLightLevel_
71175 Возвращает std::move( *this )
```

<a id="sym-1963985"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator VkHdrMetadataEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71179 · function

```
VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator VkHdrMetadataEXT const&() const
```

Границы Ctags · строки 71179–71182

```
71181 Возвращает *reinterpret_cast<const VkHdrMetadataEXT *>( this )
```

<a id="sym-1963986"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator VkHdrMetadataEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71184 · function

```
VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator VkHdrMetadataEXT&()
```

Границы Ctags · строки 71184–71187

```
71186 Возвращает *reinterpret_cast<VkHdrMetadataEXT *>( this )
```

<a id="sym-1963987"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator VkHdrMetadataEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71189 · function

```
VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator VkHdrMetadataEXT const*() const
```

Границы Ctags · строки 71189–71192

```
71191 Возвращает reinterpret_cast<const VkHdrMetadataEXT *>( this )
```

<a id="sym-1963988"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator VkHdrMetadataEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71194 · function

```
VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator VkHdrMetadataEXT*()
```

Границы Ctags · строки 71194–71197

```
71196 Возвращает reinterpret_cast<VkHdrMetadataEXT *>( this )
```

<a id="sym-1963989"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71210 · function

```
VULKAN_HPP_NAMESPACE::HdrMetadataEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, displayPrimaryRed, displayPrimaryGreen, displayPrimaryBlue, whitePoint, maxLuminance, minLuminance, maxContentLightLevel, maxFrameAverageLightLevel . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71210–71222

```
71212 Возвращает std::tie( sType, pNext, displayPrimaryRed, displayPrimaryGreen, displayPrimaryBlue, whitePoint, maxLuminance, minLuminance, maxContentLightLevel, maxFrameAverageLightLevel )
```

<a id="sym-1963990"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71226 · prototype

```
auto VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator <=>(HdrMetadataEXT const &) const
```

Явное объявление · строки 71226–71226

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1963991"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71228 · function

```
bool VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator ==(HdrMetadataEXT const & rhs) const
```

AST · строки 71228–71238

```
71230 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
71231   Возвращает this->reflect() == rhs.reflect()
71232   Ветка препроцессора — # else
71233     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( displayPrimaryRed == rhs.displayPrimaryRed ) && ( displayPrimaryGreen == rhs.displayPrimaryGreen ) && ( displayPrimaryBlue == rhs.displayPrimaryBlue ) && ( whitePoint == rhs.whitePoint ) && ( maxLuminance == rhs.maxLuminance ) && ( minLuminance == rhs.minLuminance ) && ( maxContentLightLevel == rhs.maxContentLightLevel ) && ( maxFrameAverageLightLevel == rhs.maxFrameAverageLightLevel )
```

<a id="sym-1963992"></a>

## VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71240 · function

```
bool VULKAN_HPP_NAMESPACE::HdrMetadataEXT::operator !=(HdrMetadataEXT const & rhs) const
```

AST · строки 71240–71243

```
71242 Возвращает !operator==( rhs )
```

<a id="sym-1963993"></a>

## VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI::HdrVividDynamicMetadataHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71284 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI::HdrVividDynamicMetadataHUAWEI(size_t dynamicMetadataSize_={},const void * pDynamicMetadata_={},const void * pNext_=nullptr)
```

AST · строки 71284–71289

```
71285 Инициализирует — : pNext{ pNext_ } , dynamicMetadataSize{ dynamicMetadataSize_ } , pDynamicMetadata{ pDynamicMetadata_ }
71288 Пустое тело функции.
```

<a id="sym-1963994"></a>

## VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI::HdrVividDynamicMetadataHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71291 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI::HdrVividDynamicMetadataHUAWEI(HdrVividDynamicMetadataHUAWEI const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963995"></a>

## VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI::HdrVividDynamicMetadataHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71293 · function

```
VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI::HdrVividDynamicMetadataHUAWEI(VkHdrVividDynamicMetadataHUAWEI const & rhs)
```

AST · строки 71293–71296

```
71294 Инициализирует — : HdrVividDynamicMetadataHUAWEI( *reinterpret_cast<HdrVividDynamicMetadataHUAWEI const *>( &rhs ) )
71295 Пустое тело функции.
```

<a id="sym-1963996"></a>

## VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI::HdrVividDynamicMetadataHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71300 · function

```
VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI::HdrVividDynamicMetadataHUAWEI(ArrayProxyNoTemporaries<const T> const & dynamicMetadata_,const void * pNext_=nullptr)
```

AST · строки 71300–71303

```
71301 Инициализирует — : pNext( pNext_ ), dynamicMetadataSize( dynamicMetadata_.size() * sizeof( T ) ), pDynamicMetadata( dynamicMetadata_.data() )
71302 Пустое тело функции.
```

<a id="sym-1963997"></a>

## VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71306 · prototype

```
HdrVividDynamicMetadataHUAWEI & VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI::operator =(HdrVividDynamicMetadataHUAWEI const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1963998"></a>

## VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71309 · function

```
HdrVividDynamicMetadataHUAWEI & VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI::operator =(VkHdrVividDynamicMetadataHUAWEI const & rhs)
```

Границы Ctags · строки 71309–71313

```
71311 Записывает в *this значение *reinterpret_cast<HdrVividDynamicMetadataHUAWEI const *>( &rhs )
71312 Возвращает *this
```

<a id="sym-1963999"></a>

## VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71316 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrVividDynamicMetadataHUAWEI & VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI::setPNext(const void * pNext_)
```

Границы Ctags · строки 71316–71320

```
71318 Записывает в pNext значение pNext_
71319 Возвращает *this
```

<a id="sym-1964000"></a>

## VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 71322 · function

```
VULKAN_HPP_CONSTEXPR_14 HdrVividDynamicMetadataHUAWEI && VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI::setPNext(const void * pNext_)
```

Границы Ctags · строки 71322–71326

```
71324 Записывает в pNext значение pNext_
71325 Возвращает std::move( *this )
```

