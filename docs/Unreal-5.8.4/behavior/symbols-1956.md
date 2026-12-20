# Записи 1955001–1956000

[По модулям](README.md) · [Предыдущий том](symbols-1955.md) · [Следующий том](symbols-1957.md)

<a id="sym-1955001"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::AccelerationStructureInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2648 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::AccelerationStructureInfoNV(VkAccelerationStructureInfoNV const & rhs)
```

AST · строки 2648–2651

```
2649 Инициализирует — : AccelerationStructureInfoNV( *reinterpret_cast<AccelerationStructureInfoNV const *>( &rhs ) )
2650 Пустое тело функции.
```

<a id="sym-1955002"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::AccelerationStructureInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2654 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::AccelerationStructureInfoNV(AccelerationStructureTypeNV type_,BuildAccelerationStructureFlagsNV flags_,uint32_t instanceCount_,ArrayProxyNoTemporaries<const GeometryNV> const & geometries_,const void * pNext_=nullptr)
```

AST · строки 2654–2666

```
2659 Инициализирует — : pNext( pNext_ ) , type( type_ ) , flags( flags_ ) , instanceCount( instanceCount_ ) , geometryCount( static_cast<uint32_t>( geometries_.size() ) ) , pGeometries( geometries_.data() )
2665 Пустое тело функции.
```

<a id="sym-1955003"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2669 · prototype

```
AccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator =(AccelerationStructureInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955004"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2672 · function

```
AccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator =(VkAccelerationStructureInfoNV const & rhs)
```

Границы Ctags · строки 2672–2676

```
2674 Записывает в *this значение *reinterpret_cast<AccelerationStructureInfoNV const *>( &rhs )
2675 Возвращает *this
```

<a id="sym-1955005"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2679 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 2679–2683

```
2681 Записывает в pNext значение pNext_
2682 Возвращает *this
```

<a id="sym-1955006"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2685 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInfoNV && VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 2685–2689

```
2687 Записывает в pNext значение pNext_
2688 Возвращает std::move( *this )
```

<a id="sym-1955007"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2691 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setType(AccelerationStructureTypeNV type_)
```

Границы Ctags · строки 2691–2695

```
2693 Записывает в type значение type_
2694 Возвращает *this
```

<a id="sym-1955008"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2697 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInfoNV && VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setType(AccelerationStructureTypeNV type_)
```

Границы Ctags · строки 2697–2701

```
2699 Записывает в type значение type_
2700 Возвращает std::move( *this )
```

<a id="sym-1955009"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2703 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setFlags(BuildAccelerationStructureFlagsNV flags_)
```

Границы Ctags · строки 2703–2707

```
2705 Записывает в flags значение flags_
2706 Возвращает *this
```

<a id="sym-1955010"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2709 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInfoNV && VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setFlags(BuildAccelerationStructureFlagsNV flags_)
```

Границы Ctags · строки 2709–2713

```
2711 Записывает в flags значение flags_
2712 Возвращает std::move( *this )
```

<a id="sym-1955011"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setInstanceCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2715 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setInstanceCount(uint32_t instanceCount_)
```

Границы Ctags · строки 2715–2719

```
2717 Записывает в instanceCount значение instanceCount_
2718 Возвращает *this
```

<a id="sym-1955012"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setInstanceCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2721 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInfoNV && VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setInstanceCount(uint32_t instanceCount_)
```

Границы Ctags · строки 2721–2725

```
2723 Записывает в instanceCount значение instanceCount_
2724 Возвращает std::move( *this )
```

<a id="sym-1955013"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setGeometryCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2727 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setGeometryCount(uint32_t geometryCount_)
```

Границы Ctags · строки 2727–2731

```
2729 Записывает в geometryCount значение geometryCount_
2730 Возвращает *this
```

<a id="sym-1955014"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setGeometryCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2733 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInfoNV && VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setGeometryCount(uint32_t geometryCount_)
```

Границы Ctags · строки 2733–2737

```
2735 Записывает в geometryCount значение geometryCount_
2736 Возвращает std::move( *this )
```

<a id="sym-1955015"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setPGeometries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2739 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setPGeometries(const GeometryNV * pGeometries_)
```

Границы Ctags · строки 2739–2743

```
2741 Записывает в pGeometries значение pGeometries_
2742 Возвращает *this
```

<a id="sym-1955016"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setPGeometries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2745 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInfoNV && VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setPGeometries(const GeometryNV * pGeometries_)
```

Границы Ctags · строки 2745–2749

```
2747 Записывает в pGeometries значение pGeometries_
2748 Возвращает std::move( *this )
```

<a id="sym-1955017"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setGeometries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2752 · function

```
AccelerationStructureInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::setGeometries(ArrayProxyNoTemporaries<const GeometryNV> const & geometries_)
```

Границы Ctags · строки 2752–2757

```
2754 Записывает в geometryCount значение static_cast<uint32_t>( geometries_.size() )
2755 Записывает в pGeometries значение geometries_.data()
2756 Возвращает *this
```

<a id="sym-1955018"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator VkAccelerationStructureInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2761 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator VkAccelerationStructureInfoNV const&() const
```

Границы Ctags · строки 2761–2764

```
2763 Возвращает *reinterpret_cast<const VkAccelerationStructureInfoNV *>( this )
```

<a id="sym-1955019"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator VkAccelerationStructureInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2766 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator VkAccelerationStructureInfoNV&()
```

Границы Ctags · строки 2766–2769

```
2768 Возвращает *reinterpret_cast<VkAccelerationStructureInfoNV *>( this )
```

<a id="sym-1955020"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator VkAccelerationStructureInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2771 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator VkAccelerationStructureInfoNV const*() const
```

Границы Ctags · строки 2771–2774

```
2773 Возвращает reinterpret_cast<const VkAccelerationStructureInfoNV *>( this )
```

<a id="sym-1955021"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator VkAccelerationStructureInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2776 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator VkAccelerationStructureInfoNV*()
```

Границы Ctags · строки 2776–2779

```
2778 Возвращает reinterpret_cast<VkAccelerationStructureInfoNV *>( this )
```

<a id="sym-1955022"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2789 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, type, flags, instanceCount, geometryCount, pGeometries . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2789–2792

```
2791 Возвращает std::tie( sType, pNext, type, flags, instanceCount, geometryCount, pGeometries )
```

<a id="sym-1955023"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2796 · prototype

```
auto VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator <=>(AccelerationStructureInfoNV const &) const
```

Явное объявление · строки 2796–2796

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955024"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2798 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator ==(AccelerationStructureInfoNV const & rhs) const
```

AST · строки 2798–2806

```
2800 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
2801   Возвращает this->reflect() == rhs.reflect()
2802   Ветка препроцессора — # else
2803     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( type == rhs.type ) && ( flags == rhs.flags ) && ( instanceCount == rhs.instanceCount ) && ( geometryCount == rhs.geometryCount ) && ( pGeometries == rhs.pGeometries )
```

<a id="sym-1955025"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2808 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureInfoNV::operator !=(AccelerationStructureInfoNV const & rhs) const
```

AST · строки 2808–2811

```
2810 Возвращает !operator==( rhs )
```

<a id="sym-1955026"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::AccelerationStructureCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2848 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::AccelerationStructureCreateInfoNV(DeviceSize compactedSize_={},AccelerationStructureInfoNV info_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 2848–2855

```
2854 Пустое тело функции.
```

<a id="sym-1955027"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::AccelerationStructureCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2857 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::AccelerationStructureCreateInfoNV(AccelerationStructureCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955028"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::AccelerationStructureCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2859 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::AccelerationStructureCreateInfoNV(VkAccelerationStructureCreateInfoNV const & rhs)
```

AST · строки 2859–2862

```
2860 Инициализирует — : AccelerationStructureCreateInfoNV( *reinterpret_cast<AccelerationStructureCreateInfoNV const *>( &rhs ) )
2861 Пустое тело функции.
```

<a id="sym-1955029"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2864 · prototype

```
AccelerationStructureCreateInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator =(AccelerationStructureCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955030"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2867 · function

```
AccelerationStructureCreateInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator =(VkAccelerationStructureCreateInfoNV const & rhs)
```

Границы Ctags · строки 2867–2871

```
2869 Записывает в *this значение *reinterpret_cast<AccelerationStructureCreateInfoNV const *>( &rhs )
2870 Возвращает *this
```

<a id="sym-1955031"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2874 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 2874–2878

```
2876 Записывает в pNext значение pNext_
2877 Возвращает *this
```

<a id="sym-1955032"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2880 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoNV && VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 2880–2884

```
2882 Записывает в pNext значение pNext_
2883 Возвращает std::move( *this )
```

<a id="sym-1955033"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::setCompactedSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2886 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::setCompactedSize(DeviceSize compactedSize_)
```

Границы Ctags · строки 2886–2890

```
2888 Записывает в compactedSize значение compactedSize_
2889 Возвращает *this
```

<a id="sym-1955034"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::setCompactedSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2892 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoNV && VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::setCompactedSize(DeviceSize compactedSize_)
```

Границы Ctags · строки 2892–2896

```
2894 Записывает в compactedSize значение compactedSize_
2895 Возвращает std::move( *this )
```

<a id="sym-1955035"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::setInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2898 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::setInfo(AccelerationStructureInfoNV const & info_)
```

Границы Ctags · строки 2898–2902

```
2900 Записывает в info значение info_
2901 Возвращает *this
```

<a id="sym-1955036"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::setInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2904 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureCreateInfoNV && VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::setInfo(AccelerationStructureInfoNV const & info_)
```

Границы Ctags · строки 2904–2908

```
2906 Записывает в info значение info_
2907 Возвращает std::move( *this )
```

<a id="sym-1955037"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator VkAccelerationStructureCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2911 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator VkAccelerationStructureCreateInfoNV const&() const
```

Границы Ctags · строки 2911–2914

```
2913 Возвращает *reinterpret_cast<const VkAccelerationStructureCreateInfoNV *>( this )
```

<a id="sym-1955038"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator VkAccelerationStructureCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2916 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator VkAccelerationStructureCreateInfoNV&()
```

Границы Ctags · строки 2916–2919

```
2918 Возвращает *reinterpret_cast<VkAccelerationStructureCreateInfoNV *>( this )
```

<a id="sym-1955039"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator VkAccelerationStructureCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2921 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator VkAccelerationStructureCreateInfoNV const*() const
```

Границы Ctags · строки 2921–2924

```
2923 Возвращает reinterpret_cast<const VkAccelerationStructureCreateInfoNV *>( this )
```

<a id="sym-1955040"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator VkAccelerationStructureCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2926 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator VkAccelerationStructureCreateInfoNV*()
```

Границы Ctags · строки 2926–2929

```
2928 Возвращает reinterpret_cast<VkAccelerationStructureCreateInfoNV *>( this )
```

<a id="sym-1955041"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2932 · function

```
std::tuple<StructureType const &,const void * const &,DeviceSize const &,AccelerationStructureInfoNV const &> VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, compactedSize, info . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2932–2935

```
2934 Возвращает std::tie( sType, pNext, compactedSize, info )
```

<a id="sym-1955042"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2939 · prototype

```
auto VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator <=>(AccelerationStructureCreateInfoNV const &) const
```

Явное объявление · строки 2939–2939

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955043"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2941 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator ==(AccelerationStructureCreateInfoNV const & rhs) const
```

AST · строки 2941–2948

```
2943 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
2944   Возвращает this->reflect() == rhs.reflect()
2945   Ветка препроцессора — # else
2946     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( compactedSize == rhs.compactedSize ) && ( info == rhs.info )
```

<a id="sym-1955044"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2950 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureCreateInfoNV::operator !=(AccelerationStructureCreateInfoNV const & rhs) const
```

AST · строки 2950–2953

```
2952 Возвращает !operator==( rhs )
```

<a id="sym-1955045"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 2989 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX(DeviceOrHostAddressConstKHR compressedData_={},DeviceSize dataSize_={},uint32_t numTriangles_={},uint32_t numVertices_={},uint32_t maxPrimitiveIndex_={},uint32_t maxGeometryIndex_={},CompressedTriangleFormatAMDX format_=CompressedTriangleFormatAMDX::eDgf1,const void * pNext_=nullptr)
```

AST · строки 2989–3006

```
2997 Инициализирует — : pNext{ pNext_ } , compressedData{ compressedData_ } , dataSize{ dataSize_ } , numTriangles{ numTriangles_ } , numVertices{ numVertices_ } , maxPrimitiveIndex{ maxPrimitiveIndex_ } , maxGeometryIndex{ maxGeometryIndex_ } , format{ format_ }
3005 Пустое тело функции.
```

<a id="sym-1955046"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3008 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX(AccelerationStructureDenseGeometryFormatTrianglesDataAMDX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955047"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3011 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX(VkAccelerationStructureDenseGeometryFormatTrianglesDataAMDX const & rhs)
```

AST · строки 3011–3015

```
3012 Инициализирует — : AccelerationStructureDenseGeometryFormatTrianglesDataAMDX( *reinterpret_cast<AccelerationStructureDenseGeometryFormatTrianglesDataAMDX const *>( &rhs ) )
3014 Пустое тело функции.
```

<a id="sym-1955048"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3018 · prototype

```
AccelerationStructureDenseGeometryFormatTrianglesDataAMDX & VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::operator =(AccelerationStructureDenseGeometryFormatTrianglesDataAMDX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955049"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3022 · function

```
AccelerationStructureDenseGeometryFormatTrianglesDataAMDX & VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::operator =(VkAccelerationStructureDenseGeometryFormatTrianglesDataAMDX const & rhs)
```

AST · строки 3022–3026

```
3024 Записывает в *this значение *reinterpret_cast<AccelerationStructureDenseGeometryFormatTrianglesDataAMDX const *>( &rhs )
3025 Возвращает *this
```

<a id="sym-1955050"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3029 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDenseGeometryFormatTrianglesDataAMDX & VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setPNext(const void * pNext_)
```

Границы Ctags · строки 3029–3033

```
3031 Записывает в pNext значение pNext_
3032 Возвращает *this
```

<a id="sym-1955051"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3035 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDenseGeometryFormatTrianglesDataAMDX && VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setPNext(const void * pNext_)
```

Границы Ctags · строки 3035–3039

```
3037 Записывает в pNext значение pNext_
3038 Возвращает std::move( *this )
```

<a id="sym-1955052"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setCompressedData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3042 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDenseGeometryFormatTrianglesDataAMDX & VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setCompressedData(DeviceOrHostAddressConstKHR const & compressedData_)
```

AST · строки 3042–3047

```
3045 Записывает в compressedData значение compressedData_
3046 Возвращает *this
```

<a id="sym-1955053"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setCompressedData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3050 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDenseGeometryFormatTrianglesDataAMDX && VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setCompressedData(DeviceOrHostAddressConstKHR const & compressedData_)
```

AST · строки 3050–3055

```
3053 Записывает в compressedData значение compressedData_
3054 Возвращает std::move( *this )
```

<a id="sym-1955054"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setDataSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3057 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDenseGeometryFormatTrianglesDataAMDX & VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setDataSize(DeviceSize dataSize_)
```

Границы Ctags · строки 3057–3061

```
3059 Записывает в dataSize значение dataSize_
3060 Возвращает *this
```

<a id="sym-1955055"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setDataSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3063 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDenseGeometryFormatTrianglesDataAMDX && VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setDataSize(DeviceSize dataSize_)
```

Границы Ctags · строки 3063–3067

```
3065 Записывает в dataSize значение dataSize_
3066 Возвращает std::move( *this )
```

<a id="sym-1955056"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setNumTriangles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3069 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDenseGeometryFormatTrianglesDataAMDX & VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setNumTriangles(uint32_t numTriangles_)
```

Границы Ctags · строки 3069–3073

```
3071 Записывает в numTriangles значение numTriangles_
3072 Возвращает *this
```

<a id="sym-1955057"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setNumTriangles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3075 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDenseGeometryFormatTrianglesDataAMDX && VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setNumTriangles(uint32_t numTriangles_)
```

Границы Ctags · строки 3075–3079

```
3077 Записывает в numTriangles значение numTriangles_
3078 Возвращает std::move( *this )
```

<a id="sym-1955058"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setNumVertices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3081 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDenseGeometryFormatTrianglesDataAMDX & VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setNumVertices(uint32_t numVertices_)
```

Границы Ctags · строки 3081–3085

```
3083 Записывает в numVertices значение numVertices_
3084 Возвращает *this
```

<a id="sym-1955059"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setNumVertices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3087 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDenseGeometryFormatTrianglesDataAMDX && VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setNumVertices(uint32_t numVertices_)
```

Границы Ctags · строки 3087–3091

```
3089 Записывает в numVertices значение numVertices_
3090 Возвращает std::move( *this )
```

<a id="sym-1955060"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setMaxPrimitiveIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3093 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDenseGeometryFormatTrianglesDataAMDX & VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setMaxPrimitiveIndex(uint32_t maxPrimitiveIndex_)
```

Границы Ctags · строки 3093–3098

```
3096 Записывает в maxPrimitiveIndex значение maxPrimitiveIndex_
3097 Возвращает *this
```

<a id="sym-1955061"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setMaxPrimitiveIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3100 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDenseGeometryFormatTrianglesDataAMDX && VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setMaxPrimitiveIndex(uint32_t maxPrimitiveIndex_)
```

Границы Ctags · строки 3100–3105

```
3103 Записывает в maxPrimitiveIndex значение maxPrimitiveIndex_
3104 Возвращает std::move( *this )
```

<a id="sym-1955062"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setMaxGeometryIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3107 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDenseGeometryFormatTrianglesDataAMDX & VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setMaxGeometryIndex(uint32_t maxGeometryIndex_)
```

Границы Ctags · строки 3107–3111

```
3109 Записывает в maxGeometryIndex значение maxGeometryIndex_
3110 Возвращает *this
```

<a id="sym-1955063"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setMaxGeometryIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3113 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDenseGeometryFormatTrianglesDataAMDX && VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setMaxGeometryIndex(uint32_t maxGeometryIndex_)
```

Границы Ctags · строки 3113–3118

```
3116 Записывает в maxGeometryIndex значение maxGeometryIndex_
3117 Возвращает std::move( *this )
```

<a id="sym-1955064"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3120 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDenseGeometryFormatTrianglesDataAMDX & VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setFormat(CompressedTriangleFormatAMDX format_)
```

Границы Ctags · строки 3120–3124

```
3122 Записывает в format значение format_
3123 Возвращает *this
```

<a id="sym-1955065"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3126 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDenseGeometryFormatTrianglesDataAMDX && VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::setFormat(CompressedTriangleFormatAMDX format_)
```

Границы Ctags · строки 3126–3131

```
3129 Записывает в format значение format_
3130 Возвращает std::move( *this )
```

<a id="sym-1955066"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::operator VkAccelerationStructureDenseGeometryFormatTrianglesDataAMDX const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3134 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::operator VkAccelerationStructureDenseGeometryFormatTrianglesDataAMDX const&() const
```

Границы Ctags · строки 3134–3137

```
3136 Возвращает *reinterpret_cast<const VkAccelerationStructureDenseGeometryFormatTrianglesDataAMDX *>( this )
```

<a id="sym-1955067"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::operator VkAccelerationStructureDenseGeometryFormatTrianglesDataAMDX&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3139 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::operator VkAccelerationStructureDenseGeometryFormatTrianglesDataAMDX&()
```

Границы Ctags · строки 3139–3142

```
3141 Возвращает *reinterpret_cast<VkAccelerationStructureDenseGeometryFormatTrianglesDataAMDX *>( this )
```

<a id="sym-1955068"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::operator VkAccelerationStructureDenseGeometryFormatTrianglesDataAMDX const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3144 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::operator VkAccelerationStructureDenseGeometryFormatTrianglesDataAMDX const*() const
```

Границы Ctags · строки 3144–3147

```
3146 Возвращает reinterpret_cast<const VkAccelerationStructureDenseGeometryFormatTrianglesDataAMDX *>( this )
```

<a id="sym-1955069"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::operator VkAccelerationStructureDenseGeometryFormatTrianglesDataAMDX*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3149 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::operator VkAccelerationStructureDenseGeometryFormatTrianglesDataAMDX*()
```

Границы Ctags · строки 3149–3152

```
3151 Возвращает reinterpret_cast<VkAccelerationStructureDenseGeometryFormatTrianglesDataAMDX *>( this )
```

<a id="sym-1955070"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3164 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureDenseGeometryFormatTrianglesDataAMDX::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, compressedData, dataSize, numTriangles, numVertices, maxPrimitiveIndex, maxGeometryIndex, format . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3164–3167

```
3166 Возвращает std::tie( sType, pNext, compressedData, dataSize, numTriangles, numVertices, maxPrimitiveIndex, maxGeometryIndex, format )
```

<a id="sym-1955071"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::AccelerationStructureDeviceAddressInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3207 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::AccelerationStructureDeviceAddressInfoKHR(AccelerationStructureKHR accelerationStructure_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 3207–3212

```
3211 Пустое тело функции.
```

<a id="sym-1955072"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::AccelerationStructureDeviceAddressInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3214 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::AccelerationStructureDeviceAddressInfoKHR(AccelerationStructureDeviceAddressInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955073"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::AccelerationStructureDeviceAddressInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3216 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::AccelerationStructureDeviceAddressInfoKHR(VkAccelerationStructureDeviceAddressInfoKHR const & rhs)
```

AST · строки 3216–3219

```
3217 Инициализирует — : AccelerationStructureDeviceAddressInfoKHR( *reinterpret_cast<AccelerationStructureDeviceAddressInfoKHR const *>( &rhs ) )
3218 Пустое тело функции.
```

<a id="sym-1955074"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3221 · prototype

```
AccelerationStructureDeviceAddressInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator =(AccelerationStructureDeviceAddressInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955075"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3224 · function

```
AccelerationStructureDeviceAddressInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator =(VkAccelerationStructureDeviceAddressInfoKHR const & rhs)
```

Границы Ctags · строки 3224–3228

```
3226 Записывает в *this значение *reinterpret_cast<AccelerationStructureDeviceAddressInfoKHR const *>( &rhs )
3227 Возвращает *this
```

<a id="sym-1955076"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3231 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDeviceAddressInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 3231–3235

```
3233 Записывает в pNext значение pNext_
3234 Возвращает *this
```

<a id="sym-1955077"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3237 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDeviceAddressInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 3237–3241

```
3239 Записывает в pNext значение pNext_
3240 Возвращает std::move( *this )
```

<a id="sym-1955078"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::setAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3243 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDeviceAddressInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::setAccelerationStructure(AccelerationStructureKHR accelerationStructure_)
```

Границы Ctags · строки 3243–3248

```
3246 Записывает в accelerationStructure значение accelerationStructure_
3247 Возвращает *this
```

<a id="sym-1955079"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::setAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3250 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureDeviceAddressInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::setAccelerationStructure(AccelerationStructureKHR accelerationStructure_)
```

Границы Ctags · строки 3250–3255

```
3253 Записывает в accelerationStructure значение accelerationStructure_
3254 Возвращает std::move( *this )
```

<a id="sym-1955080"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator VkAccelerationStructureDeviceAddressInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3258 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator VkAccelerationStructureDeviceAddressInfoKHR const&() const
```

Границы Ctags · строки 3258–3261

```
3260 Возвращает *reinterpret_cast<const VkAccelerationStructureDeviceAddressInfoKHR *>( this )
```

<a id="sym-1955081"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator VkAccelerationStructureDeviceAddressInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3263 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator VkAccelerationStructureDeviceAddressInfoKHR&()
```

Границы Ctags · строки 3263–3266

```
3265 Возвращает *reinterpret_cast<VkAccelerationStructureDeviceAddressInfoKHR *>( this )
```

<a id="sym-1955082"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator VkAccelerationStructureDeviceAddressInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3268 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator VkAccelerationStructureDeviceAddressInfoKHR const*() const
```

Границы Ctags · строки 3268–3271

```
3270 Возвращает reinterpret_cast<const VkAccelerationStructureDeviceAddressInfoKHR *>( this )
```

<a id="sym-1955083"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator VkAccelerationStructureDeviceAddressInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3273 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator VkAccelerationStructureDeviceAddressInfoKHR*()
```

Границы Ctags · строки 3273–3276

```
3275 Возвращает reinterpret_cast<VkAccelerationStructureDeviceAddressInfoKHR *>( this )
```

<a id="sym-1955084"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3279 · function

```
std::tuple<StructureType const &,const void * const &,AccelerationStructureKHR const &> VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, accelerationStructure . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3279–3282

```
3281 Возвращает std::tie( sType, pNext, accelerationStructure )
```

<a id="sym-1955085"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3286 · prototype

```
auto VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator <=>(AccelerationStructureDeviceAddressInfoKHR const &) const
```

Явное объявление · строки 3286–3286

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955086"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3288 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator ==(AccelerationStructureDeviceAddressInfoKHR const & rhs) const
```

AST · строки 3288–3295

```
3290 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
3291   Возвращает this->reflect() == rhs.reflect()
3292   Ветка препроцессора — # else
3293     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( accelerationStructure == rhs.accelerationStructure )
```

<a id="sym-1955087"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3297 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureDeviceAddressInfoKHR::operator !=(AccelerationStructureDeviceAddressInfoKHR const & rhs) const
```

AST · строки 3297–3300

```
3299 Возвращает !operator==( rhs )
```

<a id="sym-1955088"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::AccelerationStructureGeometryLinearSweptSpheresDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3334 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::AccelerationStructureGeometryLinearSweptSpheresDataNV(Format vertexFormat_=Format::eUndefined,DeviceOrHostAddressConstKHR vertexData_={},DeviceSize vertexStride_={},Format radiusFormat_=Format::eUndefined,DeviceOrHostAddressConstKHR radiusData_={},DeviceSize radiusStride_={},IndexType indexType_=IndexType::eUint16,DeviceOrHostAddressConstKHR indexData_={},DeviceSize indexStride_={},RayTracingLssIndexingModeNV indexingMode_=RayTracingLssIndexingModeNV::eList,RayTracingLssPrimitiveEndCapsModeNV endCapsMode_=RayTracingLssPrimitiveEndCapsModeNV::eNone,const void * pNext_=nullptr)
```

AST · строки 3334–3359

```
3346 Инициализирует — : pNext{ pNext_ } , vertexFormat{ vertexFormat_ } , vertexData{ vertexData_ } , vertexStride{ vertexStride_ } , radiusFormat{ radiusFormat_ } , radiusData{ radiusData_ } , radiusStride{ radiusStride_ } , indexType{ indexType_ } , indexData{ indexData_ } , indexStride{ indexStride_ } , indexingMode{ indexingMode_ } , endCapsMode{ endCapsMode_ }
3358 Пустое тело функции.
```

<a id="sym-1955089"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::AccelerationStructureGeometryLinearSweptSpheresDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3362 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::AccelerationStructureGeometryLinearSweptSpheresDataNV(AccelerationStructureGeometryLinearSweptSpheresDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955090"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::AccelerationStructureGeometryLinearSweptSpheresDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3364 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::AccelerationStructureGeometryLinearSweptSpheresDataNV(VkAccelerationStructureGeometryLinearSweptSpheresDataNV const & rhs)
```

AST · строки 3364–3367

```
3365 Инициализирует — : AccelerationStructureGeometryLinearSweptSpheresDataNV( *reinterpret_cast<AccelerationStructureGeometryLinearSweptSpheresDataNV const *>( &rhs ) )
3366 Пустое тело функции.
```

<a id="sym-1955091"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3370 · prototype

```
AccelerationStructureGeometryLinearSweptSpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::operator =(AccelerationStructureGeometryLinearSweptSpheresDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955092"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3373 · function

```
AccelerationStructureGeometryLinearSweptSpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::operator =(VkAccelerationStructureGeometryLinearSweptSpheresDataNV const & rhs)
```

Границы Ctags · строки 3373–3377

```
3375 Записывает в *this значение *reinterpret_cast<AccelerationStructureGeometryLinearSweptSpheresDataNV const *>( &rhs )
3376 Возвращает *this
```

<a id="sym-1955093"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3380 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 3380–3384

```
3382 Записывает в pNext значение pNext_
3383 Возвращает *this
```

<a id="sym-1955094"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3386 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 3386–3390

```
3388 Записывает в pNext значение pNext_
3389 Возвращает std::move( *this )
```

<a id="sym-1955095"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setVertexFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3392 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setVertexFormat(Format vertexFormat_)
```

Границы Ctags · строки 3392–3396

```
3394 Записывает в vertexFormat значение vertexFormat_
3395 Возвращает *this
```

<a id="sym-1955096"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setVertexFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3398 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setVertexFormat(Format vertexFormat_)
```

Границы Ctags · строки 3398–3402

```
3400 Записывает в vertexFormat значение vertexFormat_
3401 Возвращает std::move( *this )
```

<a id="sym-1955097"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setVertexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3404 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setVertexData(DeviceOrHostAddressConstKHR const & vertexData_)
```

Границы Ctags · строки 3404–3409

```
3407 Записывает в vertexData значение vertexData_
3408 Возвращает *this
```

<a id="sym-1955098"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setVertexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3411 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setVertexData(DeviceOrHostAddressConstKHR const & vertexData_)
```

Границы Ctags · строки 3411–3416

```
3414 Записывает в vertexData значение vertexData_
3415 Возвращает std::move( *this )
```

<a id="sym-1955099"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setVertexStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3418 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setVertexStride(DeviceSize vertexStride_)
```

Границы Ctags · строки 3418–3422

```
3420 Записывает в vertexStride значение vertexStride_
3421 Возвращает *this
```

<a id="sym-1955100"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setVertexStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3424 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setVertexStride(DeviceSize vertexStride_)
```

Границы Ctags · строки 3424–3428

```
3426 Записывает в vertexStride значение vertexStride_
3427 Возвращает std::move( *this )
```

<a id="sym-1955101"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setRadiusFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3430 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setRadiusFormat(Format radiusFormat_)
```

Границы Ctags · строки 3430–3434

```
3432 Записывает в radiusFormat значение radiusFormat_
3433 Возвращает *this
```

<a id="sym-1955102"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setRadiusFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3436 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setRadiusFormat(Format radiusFormat_)
```

Границы Ctags · строки 3436–3440

```
3438 Записывает в radiusFormat значение radiusFormat_
3439 Возвращает std::move( *this )
```

<a id="sym-1955103"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setRadiusData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3442 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setRadiusData(DeviceOrHostAddressConstKHR const & radiusData_)
```

Границы Ctags · строки 3442–3447

```
3445 Записывает в radiusData значение radiusData_
3446 Возвращает *this
```

<a id="sym-1955104"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setRadiusData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3449 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setRadiusData(DeviceOrHostAddressConstKHR const & radiusData_)
```

Границы Ctags · строки 3449–3454

```
3452 Записывает в radiusData значение radiusData_
3453 Возвращает std::move( *this )
```

<a id="sym-1955105"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setRadiusStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3456 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setRadiusStride(DeviceSize radiusStride_)
```

Границы Ctags · строки 3456–3460

```
3458 Записывает в radiusStride значение radiusStride_
3459 Возвращает *this
```

<a id="sym-1955106"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setRadiusStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3462 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setRadiusStride(DeviceSize radiusStride_)
```

Границы Ctags · строки 3462–3466

```
3464 Записывает в radiusStride значение radiusStride_
3465 Возвращает std::move( *this )
```

<a id="sym-1955107"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3468 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setIndexType(IndexType indexType_)
```

Границы Ctags · строки 3468–3472

```
3470 Записывает в indexType значение indexType_
3471 Возвращает *this
```

<a id="sym-1955108"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3474 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setIndexType(IndexType indexType_)
```

Границы Ctags · строки 3474–3478

```
3476 Записывает в indexType значение indexType_
3477 Возвращает std::move( *this )
```

<a id="sym-1955109"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setIndexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3480 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setIndexData(DeviceOrHostAddressConstKHR const & indexData_)
```

Границы Ctags · строки 3480–3485

```
3483 Записывает в indexData значение indexData_
3484 Возвращает *this
```

<a id="sym-1955110"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setIndexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3487 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setIndexData(DeviceOrHostAddressConstKHR const & indexData_)
```

Границы Ctags · строки 3487–3492

```
3490 Записывает в indexData значение indexData_
3491 Возвращает std::move( *this )
```

<a id="sym-1955111"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setIndexStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3494 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setIndexStride(DeviceSize indexStride_)
```

Границы Ctags · строки 3494–3498

```
3496 Записывает в indexStride значение indexStride_
3497 Возвращает *this
```

<a id="sym-1955112"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setIndexStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3500 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setIndexStride(DeviceSize indexStride_)
```

Границы Ctags · строки 3500–3504

```
3502 Записывает в indexStride значение indexStride_
3503 Возвращает std::move( *this )
```

<a id="sym-1955113"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setIndexingMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3506 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setIndexingMode(RayTracingLssIndexingModeNV indexingMode_)
```

Границы Ctags · строки 3506–3511

```
3509 Записывает в indexingMode значение indexingMode_
3510 Возвращает *this
```

<a id="sym-1955114"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setIndexingMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3513 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setIndexingMode(RayTracingLssIndexingModeNV indexingMode_)
```

Границы Ctags · строки 3513–3518

```
3516 Записывает в indexingMode значение indexingMode_
3517 Возвращает std::move( *this )
```

<a id="sym-1955115"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setEndCapsMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3520 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setEndCapsMode(RayTracingLssPrimitiveEndCapsModeNV endCapsMode_)
```

Границы Ctags · строки 3520–3525

```
3523 Записывает в endCapsMode значение endCapsMode_
3524 Возвращает *this
```

<a id="sym-1955116"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setEndCapsMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3527 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryLinearSweptSpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::setEndCapsMode(RayTracingLssPrimitiveEndCapsModeNV endCapsMode_)
```

Границы Ctags · строки 3527–3532

```
3530 Записывает в endCapsMode значение endCapsMode_
3531 Возвращает std::move( *this )
```

<a id="sym-1955117"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::operator VkAccelerationStructureGeometryLinearSweptSpheresDataNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3535 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::operator VkAccelerationStructureGeometryLinearSweptSpheresDataNV const&() const
```

Границы Ctags · строки 3535–3538

```
3537 Возвращает *reinterpret_cast<const VkAccelerationStructureGeometryLinearSweptSpheresDataNV *>( this )
```

<a id="sym-1955118"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::operator VkAccelerationStructureGeometryLinearSweptSpheresDataNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3540 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::operator VkAccelerationStructureGeometryLinearSweptSpheresDataNV&()
```

Границы Ctags · строки 3540–3543

```
3542 Возвращает *reinterpret_cast<VkAccelerationStructureGeometryLinearSweptSpheresDataNV *>( this )
```

<a id="sym-1955119"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::operator VkAccelerationStructureGeometryLinearSweptSpheresDataNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3545 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::operator VkAccelerationStructureGeometryLinearSweptSpheresDataNV const*() const
```

Границы Ctags · строки 3545–3548

```
3547 Возвращает reinterpret_cast<const VkAccelerationStructureGeometryLinearSweptSpheresDataNV *>( this )
```

<a id="sym-1955120"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::operator VkAccelerationStructureGeometryLinearSweptSpheresDataNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3550 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::operator VkAccelerationStructureGeometryLinearSweptSpheresDataNV*()
```

Границы Ctags · строки 3550–3553

```
3552 Возвращает reinterpret_cast<VkAccelerationStructureGeometryLinearSweptSpheresDataNV *>( this )
```

<a id="sym-1955121"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3569 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryLinearSweptSpheresDataNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, vertexFormat, vertexData, vertexStride, radiusFormat, radiusData, radiusStride, indexType, indexData, indexStride, indexingMode, endCapsMode . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3569–3584

```
3571 Возвращает std::tie( sType, pNext, vertexFormat, vertexData, vertexStride, radiusFormat, radiusData, radiusStride, indexType, indexData, indexStride, indexingMode, endCapsMode )
```

<a id="sym-1955122"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::AccelerationStructureGeometryMotionTrianglesDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3627 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::AccelerationStructureGeometryMotionTrianglesDataNV(DeviceOrHostAddressConstKHR vertexData_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 3627–3632

```
3631 Пустое тело функции.
```

<a id="sym-1955123"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::AccelerationStructureGeometryMotionTrianglesDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3635 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::AccelerationStructureGeometryMotionTrianglesDataNV(AccelerationStructureGeometryMotionTrianglesDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955124"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::AccelerationStructureGeometryMotionTrianglesDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3637 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::AccelerationStructureGeometryMotionTrianglesDataNV(VkAccelerationStructureGeometryMotionTrianglesDataNV const & rhs)
```

AST · строки 3637–3640

```
3638 Инициализирует — : AccelerationStructureGeometryMotionTrianglesDataNV( *reinterpret_cast<AccelerationStructureGeometryMotionTrianglesDataNV const *>( &rhs ) )
3639 Пустое тело функции.
```

<a id="sym-1955125"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3643 · prototype

```
AccelerationStructureGeometryMotionTrianglesDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::operator =(AccelerationStructureGeometryMotionTrianglesDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955126"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3646 · function

```
AccelerationStructureGeometryMotionTrianglesDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::operator =(VkAccelerationStructureGeometryMotionTrianglesDataNV const & rhs)
```

Границы Ctags · строки 3646–3650

```
3648 Записывает в *this значение *reinterpret_cast<AccelerationStructureGeometryMotionTrianglesDataNV const *>( &rhs )
3649 Возвращает *this
```

<a id="sym-1955127"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3653 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryMotionTrianglesDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 3653–3657

```
3655 Записывает в pNext значение pNext_
3656 Возвращает *this
```

<a id="sym-1955128"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3659 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryMotionTrianglesDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 3659–3663

```
3661 Записывает в pNext значение pNext_
3662 Возвращает std::move( *this )
```

<a id="sym-1955129"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::setVertexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3665 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryMotionTrianglesDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::setVertexData(DeviceOrHostAddressConstKHR const & vertexData_)
```

Границы Ctags · строки 3665–3670

```
3668 Записывает в vertexData значение vertexData_
3669 Возвращает *this
```

<a id="sym-1955130"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::setVertexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3672 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometryMotionTrianglesDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::setVertexData(DeviceOrHostAddressConstKHR const & vertexData_)
```

Границы Ctags · строки 3672–3677

```
3675 Записывает в vertexData значение vertexData_
3676 Возвращает std::move( *this )
```

<a id="sym-1955131"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::operator VkAccelerationStructureGeometryMotionTrianglesDataNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3680 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::operator VkAccelerationStructureGeometryMotionTrianglesDataNV const&() const
```

Границы Ctags · строки 3680–3683

```
3682 Возвращает *reinterpret_cast<const VkAccelerationStructureGeometryMotionTrianglesDataNV *>( this )
```

<a id="sym-1955132"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::operator VkAccelerationStructureGeometryMotionTrianglesDataNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3685 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::operator VkAccelerationStructureGeometryMotionTrianglesDataNV&()
```

Границы Ctags · строки 3685–3688

```
3687 Возвращает *reinterpret_cast<VkAccelerationStructureGeometryMotionTrianglesDataNV *>( this )
```

<a id="sym-1955133"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::operator VkAccelerationStructureGeometryMotionTrianglesDataNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3690 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::operator VkAccelerationStructureGeometryMotionTrianglesDataNV const*() const
```

Границы Ctags · строки 3690–3693

```
3692 Возвращает reinterpret_cast<const VkAccelerationStructureGeometryMotionTrianglesDataNV *>( this )
```

<a id="sym-1955134"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::operator VkAccelerationStructureGeometryMotionTrianglesDataNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3695 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::operator VkAccelerationStructureGeometryMotionTrianglesDataNV*()
```

Границы Ctags · строки 3695–3698

```
3697 Возвращает reinterpret_cast<VkAccelerationStructureGeometryMotionTrianglesDataNV *>( this )
```

<a id="sym-1955135"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3701 · function

```
std::tuple<StructureType const &,const void * const &,DeviceOrHostAddressConstKHR const &> VULKAN_HPP_NAMESPACE::AccelerationStructureGeometryMotionTrianglesDataNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, vertexData . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3701–3704

```
3703 Возвращает std::tie( sType, pNext, vertexData )
```

<a id="sym-1955136"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::AccelerationStructureGeometrySpheresDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3737 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::AccelerationStructureGeometrySpheresDataNV(Format vertexFormat_=Format::eUndefined,DeviceOrHostAddressConstKHR vertexData_={},DeviceSize vertexStride_={},Format radiusFormat_=Format::eUndefined,DeviceOrHostAddressConstKHR radiusData_={},DeviceSize radiusStride_={},IndexType indexType_=IndexType::eUint16,DeviceOrHostAddressConstKHR indexData_={},DeviceSize indexStride_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 3737–3758

```
3757 Пустое тело функции.
```

<a id="sym-1955137"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::AccelerationStructureGeometrySpheresDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3760 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::AccelerationStructureGeometrySpheresDataNV(AccelerationStructureGeometrySpheresDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955138"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::AccelerationStructureGeometrySpheresDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3762 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::AccelerationStructureGeometrySpheresDataNV(VkAccelerationStructureGeometrySpheresDataNV const & rhs)
```

AST · строки 3762–3765

```
3763 Инициализирует — : AccelerationStructureGeometrySpheresDataNV( *reinterpret_cast<AccelerationStructureGeometrySpheresDataNV const *>( &rhs ) )
3764 Пустое тело функции.
```

<a id="sym-1955139"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3767 · prototype

```
AccelerationStructureGeometrySpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::operator =(AccelerationStructureGeometrySpheresDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955140"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3770 · function

```
AccelerationStructureGeometrySpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::operator =(VkAccelerationStructureGeometrySpheresDataNV const & rhs)
```

Границы Ctags · строки 3770–3774

```
3772 Записывает в *this значение *reinterpret_cast<AccelerationStructureGeometrySpheresDataNV const *>( &rhs )
3773 Возвращает *this
```

<a id="sym-1955141"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3777 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 3777–3781

```
3779 Записывает в pNext значение pNext_
3780 Возвращает *this
```

<a id="sym-1955142"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3783 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 3783–3787

```
3785 Записывает в pNext значение pNext_
3786 Возвращает std::move( *this )
```

<a id="sym-1955143"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setVertexFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3789 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setVertexFormat(Format vertexFormat_)
```

Границы Ctags · строки 3789–3793

```
3791 Записывает в vertexFormat значение vertexFormat_
3792 Возвращает *this
```

<a id="sym-1955144"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setVertexFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3795 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setVertexFormat(Format vertexFormat_)
```

Границы Ctags · строки 3795–3799

```
3797 Записывает в vertexFormat значение vertexFormat_
3798 Возвращает std::move( *this )
```

<a id="sym-1955145"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setVertexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3801 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setVertexData(DeviceOrHostAddressConstKHR const & vertexData_)
```

Границы Ctags · строки 3801–3805

```
3803 Записывает в vertexData значение vertexData_
3804 Возвращает *this
```

<a id="sym-1955146"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setVertexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3807 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setVertexData(DeviceOrHostAddressConstKHR const & vertexData_)
```

Границы Ctags · строки 3807–3812

```
3810 Записывает в vertexData значение vertexData_
3811 Возвращает std::move( *this )
```

<a id="sym-1955147"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setVertexStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3814 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setVertexStride(DeviceSize vertexStride_)
```

Границы Ctags · строки 3814–3818

```
3816 Записывает в vertexStride значение vertexStride_
3817 Возвращает *this
```

<a id="sym-1955148"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setVertexStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3820 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setVertexStride(DeviceSize vertexStride_)
```

Границы Ctags · строки 3820–3824

```
3822 Записывает в vertexStride значение vertexStride_
3823 Возвращает std::move( *this )
```

<a id="sym-1955149"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setRadiusFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3826 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setRadiusFormat(Format radiusFormat_)
```

Границы Ctags · строки 3826–3830

```
3828 Записывает в radiusFormat значение radiusFormat_
3829 Возвращает *this
```

<a id="sym-1955150"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setRadiusFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3832 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setRadiusFormat(Format radiusFormat_)
```

Границы Ctags · строки 3832–3836

```
3834 Записывает в radiusFormat значение radiusFormat_
3835 Возвращает std::move( *this )
```

<a id="sym-1955151"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setRadiusData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3838 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setRadiusData(DeviceOrHostAddressConstKHR const & radiusData_)
```

Границы Ctags · строки 3838–3842

```
3840 Записывает в radiusData значение radiusData_
3841 Возвращает *this
```

<a id="sym-1955152"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setRadiusData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3844 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setRadiusData(DeviceOrHostAddressConstKHR const & radiusData_)
```

Границы Ctags · строки 3844–3849

```
3847 Записывает в radiusData значение radiusData_
3848 Возвращает std::move( *this )
```

<a id="sym-1955153"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setRadiusStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3851 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setRadiusStride(DeviceSize radiusStride_)
```

Границы Ctags · строки 3851–3855

```
3853 Записывает в radiusStride значение radiusStride_
3854 Возвращает *this
```

<a id="sym-1955154"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setRadiusStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3857 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setRadiusStride(DeviceSize radiusStride_)
```

Границы Ctags · строки 3857–3861

```
3859 Записывает в radiusStride значение radiusStride_
3860 Возвращает std::move( *this )
```

<a id="sym-1955155"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3863 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setIndexType(IndexType indexType_)
```

Границы Ctags · строки 3863–3867

```
3865 Записывает в indexType значение indexType_
3866 Возвращает *this
```

<a id="sym-1955156"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3869 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setIndexType(IndexType indexType_)
```

Границы Ctags · строки 3869–3873

```
3871 Записывает в indexType значение indexType_
3872 Возвращает std::move( *this )
```

<a id="sym-1955157"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setIndexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3875 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setIndexData(DeviceOrHostAddressConstKHR const & indexData_)
```

Границы Ctags · строки 3875–3879

```
3877 Записывает в indexData значение indexData_
3878 Возвращает *this
```

<a id="sym-1955158"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setIndexData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3881 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setIndexData(DeviceOrHostAddressConstKHR const & indexData_)
```

Границы Ctags · строки 3881–3885

```
3883 Записывает в indexData значение indexData_
3884 Возвращает std::move( *this )
```

<a id="sym-1955159"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setIndexStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3887 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setIndexStride(DeviceSize indexStride_)
```

Границы Ctags · строки 3887–3891

```
3889 Записывает в indexStride значение indexStride_
3890 Возвращает *this
```

<a id="sym-1955160"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setIndexStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3893 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureGeometrySpheresDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::setIndexStride(DeviceSize indexStride_)
```

Границы Ctags · строки 3893–3897

```
3895 Записывает в indexStride значение indexStride_
3896 Возвращает std::move( *this )
```

<a id="sym-1955161"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::operator VkAccelerationStructureGeometrySpheresDataNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3900 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::operator VkAccelerationStructureGeometrySpheresDataNV const&() const
```

Границы Ctags · строки 3900–3903

```
3902 Возвращает *reinterpret_cast<const VkAccelerationStructureGeometrySpheresDataNV *>( this )
```

<a id="sym-1955162"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::operator VkAccelerationStructureGeometrySpheresDataNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3905 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::operator VkAccelerationStructureGeometrySpheresDataNV&()
```

Границы Ctags · строки 3905–3908

```
3907 Возвращает *reinterpret_cast<VkAccelerationStructureGeometrySpheresDataNV *>( this )
```

<a id="sym-1955163"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::operator VkAccelerationStructureGeometrySpheresDataNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3910 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::operator VkAccelerationStructureGeometrySpheresDataNV const*() const
```

Границы Ctags · строки 3910–3913

```
3912 Возвращает reinterpret_cast<const VkAccelerationStructureGeometrySpheresDataNV *>( this )
```

<a id="sym-1955164"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::operator VkAccelerationStructureGeometrySpheresDataNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3915 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::operator VkAccelerationStructureGeometrySpheresDataNV*()
```

Границы Ctags · строки 3915–3918

```
3917 Возвращает reinterpret_cast<VkAccelerationStructureGeometrySpheresDataNV *>( this )
```

<a id="sym-1955165"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3932 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureGeometrySpheresDataNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, vertexFormat, vertexData, vertexStride, radiusFormat, radiusData, radiusStride, indexType, indexData, indexStride . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3932–3935

```
3934 Возвращает std::tie( sType, pNext, vertexFormat, vertexData, vertexStride, radiusFormat, radiusData, radiusStride, indexType, indexData, indexStride )
```

<a id="sym-1955166"></a>

## VULKAN_HPP_NAMESPACE::TransformMatrixKHR::TransformMatrixKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3972 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::TransformMatrixKHR::TransformMatrixKHR(std::array<std::array<float,4>,3> const & matrix_={} )
```

Границы Ctags · строки 3972–3972

```
3972 Пустое тело функции.
```

<a id="sym-1955167"></a>

## VULKAN_HPP_NAMESPACE::TransformMatrixKHR::TransformMatrixKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3974 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::TransformMatrixKHR::TransformMatrixKHR(TransformMatrixKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955168"></a>

## VULKAN_HPP_NAMESPACE::TransformMatrixKHR::TransformMatrixKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3976 · function

```
VULKAN_HPP_NAMESPACE::TransformMatrixKHR::TransformMatrixKHR(VkTransformMatrixKHR const & rhs)
```

AST · строки 3976–3976

```
3976 Инициализирует — : TransformMatrixKHR( *reinterpret_cast<TransformMatrixKHR const *>( &rhs ) )
3976 Пустое тело функции.
```

<a id="sym-1955169"></a>

## VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3978 · prototype

```
TransformMatrixKHR & VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator =(TransformMatrixKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955170"></a>

## VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3981 · function

```
TransformMatrixKHR & VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator =(VkTransformMatrixKHR const & rhs)
```

Границы Ctags · строки 3981–3985

```
3983 Записывает в *this значение *reinterpret_cast<TransformMatrixKHR const *>( &rhs )
3984 Возвращает *this
```

<a id="sym-1955171"></a>

## VULKAN_HPP_NAMESPACE::TransformMatrixKHR::setMatrix

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3988 · function

```
VULKAN_HPP_CONSTEXPR_14 TransformMatrixKHR & VULKAN_HPP_NAMESPACE::TransformMatrixKHR::setMatrix(std::array<std::array<float,4>,3> matrix_)
```

Границы Ctags · строки 3988–3992

```
3990 Записывает в matrix значение matrix_
3991 Возвращает *this
```

<a id="sym-1955172"></a>

## VULKAN_HPP_NAMESPACE::TransformMatrixKHR::setMatrix

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 3994 · function

```
VULKAN_HPP_CONSTEXPR_14 TransformMatrixKHR && VULKAN_HPP_NAMESPACE::TransformMatrixKHR::setMatrix(std::array<std::array<float,4>,3> matrix_)
```

Границы Ctags · строки 3994–3998

```
3996 Записывает в matrix значение matrix_
3997 Возвращает std::move( *this )
```

<a id="sym-1955173"></a>

## VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator VkTransformMatrixKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4001 · function

```
VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator VkTransformMatrixKHR const&() const
```

Границы Ctags · строки 4001–4004

```
4003 Возвращает *reinterpret_cast<const VkTransformMatrixKHR *>( this )
```

<a id="sym-1955174"></a>

## VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator VkTransformMatrixKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4006 · function

```
VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator VkTransformMatrixKHR&()
```

Границы Ctags · строки 4006–4009

```
4008 Возвращает *reinterpret_cast<VkTransformMatrixKHR *>( this )
```

<a id="sym-1955175"></a>

## VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator VkTransformMatrixKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4011 · function

```
VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator VkTransformMatrixKHR const*() const
```

Границы Ctags · строки 4011–4014

```
4013 Возвращает reinterpret_cast<const VkTransformMatrixKHR *>( this )
```

<a id="sym-1955176"></a>

## VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator VkTransformMatrixKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4016 · function

```
VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator VkTransformMatrixKHR*()
```

Границы Ctags · строки 4016–4019

```
4018 Возвращает reinterpret_cast<VkTransformMatrixKHR *>( this )
```

<a id="sym-1955177"></a>

## VULKAN_HPP_NAMESPACE::TransformMatrixKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4022 · function

```
std::tuple<ArrayWrapper2D<float,3,4> const &> VULKAN_HPP_NAMESPACE::TransformMatrixKHR::reflect() const
```

Возвращает результат std::tie с аргументами  matrix . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4022–4025

```
4024 Возвращает std::tie( matrix )
```

<a id="sym-1955178"></a>

## VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4029 · prototype

```
auto VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator <=>(TransformMatrixKHR const &) const
```

Явное объявление · строки 4029–4029

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955179"></a>

## VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4031 · function

```
bool VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator ==(TransformMatrixKHR const & rhs) const
```

AST · строки 4031–4038

```
4033 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
4034   Возвращает this->reflect() == rhs.reflect()
4035   Ветка препроцессора — # else
4036     Возвращает ( matrix == rhs.matrix )
```

<a id="sym-1955180"></a>

## VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4040 · function

```
bool VULKAN_HPP_NAMESPACE::TransformMatrixKHR::operator !=(TransformMatrixKHR const & rhs) const
```

AST · строки 4040–4043

```
4042 Возвращает !operator==( rhs )
```

<a id="sym-1955181"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::AccelerationStructureInstanceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4066 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::AccelerationStructureInstanceKHR(TransformMatrixKHR transform_={},uint32_t instanceCustomIndex_={},uint32_t mask_={},uint32_t instanceShaderBindingTableRecordOffset_={},GeometryInstanceFlagsKHR flags_={},uint64_t accelerationStructureReference_={} )
```

Границы Ctags · строки 4066–4079

```
4078 Пустое тело функции.
```

<a id="sym-1955182"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::AccelerationStructureInstanceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4081 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::AccelerationStructureInstanceKHR(AccelerationStructureInstanceKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955183"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::AccelerationStructureInstanceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4083 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::AccelerationStructureInstanceKHR(VkAccelerationStructureInstanceKHR const & rhs)
```

AST · строки 4083–4086

```
4084 Инициализирует — : AccelerationStructureInstanceKHR( *reinterpret_cast<AccelerationStructureInstanceKHR const *>( &rhs ) )
4085 Пустое тело функции.
```

<a id="sym-1955184"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4088 · prototype

```
AccelerationStructureInstanceKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator =(AccelerationStructureInstanceKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955185"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4091 · function

```
AccelerationStructureInstanceKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator =(VkAccelerationStructureInstanceKHR const & rhs)
```

Границы Ctags · строки 4091–4095

```
4093 Записывает в *this значение *reinterpret_cast<AccelerationStructureInstanceKHR const *>( &rhs )
4094 Возвращает *this
```

<a id="sym-1955186"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setTransform

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4098 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInstanceKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setTransform(TransformMatrixKHR const & transform_)
```

Границы Ctags · строки 4098–4102

```
4100 Записывает в transform значение transform_
4101 Возвращает *this
```

<a id="sym-1955187"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setTransform

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4104 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInstanceKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setTransform(TransformMatrixKHR const & transform_)
```

Границы Ctags · строки 4104–4108

```
4106 Записывает в transform значение transform_
4107 Возвращает std::move( *this )
```

<a id="sym-1955188"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setInstanceCustomIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4110 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInstanceKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setInstanceCustomIndex(uint32_t instanceCustomIndex_)
```

Границы Ctags · строки 4110–4114

```
4112 Записывает в instanceCustomIndex значение instanceCustomIndex_
4113 Возвращает *this
```

<a id="sym-1955189"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setInstanceCustomIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4116 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInstanceKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setInstanceCustomIndex(uint32_t instanceCustomIndex_)
```

Границы Ctags · строки 4116–4120

```
4118 Записывает в instanceCustomIndex значение instanceCustomIndex_
4119 Возвращает std::move( *this )
```

<a id="sym-1955190"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4122 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInstanceKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setMask(uint32_t mask_)
```

Границы Ctags · строки 4122–4126

```
4124 Записывает в mask значение mask_
4125 Возвращает *this
```

<a id="sym-1955191"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4128 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInstanceKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setMask(uint32_t mask_)
```

Границы Ctags · строки 4128–4132

```
4130 Записывает в mask значение mask_
4131 Возвращает std::move( *this )
```

<a id="sym-1955192"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setInstanceShaderBindingTableRecordOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4134 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInstanceKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setInstanceShaderBindingTableRecordOffset(uint32_t instanceShaderBindingTableRecordOffset_)
```

Границы Ctags · строки 4134–4139

```
4137 Записывает в instanceShaderBindingTableRecordOffset значение instanceShaderBindingTableRecordOffset_
4138 Возвращает *this
```

<a id="sym-1955193"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setInstanceShaderBindingTableRecordOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4141 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInstanceKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setInstanceShaderBindingTableRecordOffset(uint32_t instanceShaderBindingTableRecordOffset_)
```

Границы Ctags · строки 4141–4146

```
4144 Записывает в instanceShaderBindingTableRecordOffset значение instanceShaderBindingTableRecordOffset_
4145 Возвращает std::move( *this )
```

<a id="sym-1955194"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4148 · function

```
AccelerationStructureInstanceKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setFlags(GeometryInstanceFlagsKHR flags_)
```

Границы Ctags · строки 4148–4152

```
4150 Записывает в flags значение *reinterpret_cast<VkGeometryInstanceFlagsKHR *>( &flags_ )
4151 Возвращает *this
```

<a id="sym-1955195"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4154 · function

```
AccelerationStructureInstanceKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setFlags(GeometryInstanceFlagsKHR flags_)
```

Границы Ctags · строки 4154–4158

```
4156 Записывает в flags значение *reinterpret_cast<VkGeometryInstanceFlagsKHR *>( &flags_ )
4157 Возвращает std::move( *this )
```

<a id="sym-1955196"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setAccelerationStructureReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4160 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInstanceKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setAccelerationStructureReference(uint64_t accelerationStructureReference_)
```

Границы Ctags · строки 4160–4165

```
4163 Записывает в accelerationStructureReference значение accelerationStructureReference_
4164 Возвращает *this
```

<a id="sym-1955197"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setAccelerationStructureReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4167 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureInstanceKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::setAccelerationStructureReference(uint64_t accelerationStructureReference_)
```

Границы Ctags · строки 4167–4172

```
4170 Записывает в accelerationStructureReference значение accelerationStructureReference_
4171 Возвращает std::move( *this )
```

<a id="sym-1955198"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator VkAccelerationStructureInstanceKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4175 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator VkAccelerationStructureInstanceKHR const&() const
```

Границы Ctags · строки 4175–4178

```
4177 Возвращает *reinterpret_cast<const VkAccelerationStructureInstanceKHR *>( this )
```

<a id="sym-1955199"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator VkAccelerationStructureInstanceKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4180 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator VkAccelerationStructureInstanceKHR&()
```

Границы Ctags · строки 4180–4183

```
4182 Возвращает *reinterpret_cast<VkAccelerationStructureInstanceKHR *>( this )
```

<a id="sym-1955200"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator VkAccelerationStructureInstanceKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4185 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator VkAccelerationStructureInstanceKHR const*() const
```

Границы Ctags · строки 4185–4188

```
4187 Возвращает reinterpret_cast<const VkAccelerationStructureInstanceKHR *>( this )
```

<a id="sym-1955201"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator VkAccelerationStructureInstanceKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4190 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator VkAccelerationStructureInstanceKHR*()
```

Границы Ctags · строки 4190–4193

```
4192 Возвращает reinterpret_cast<VkAccelerationStructureInstanceKHR *>( this )
```

<a id="sym-1955202"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4197 · function

```
std::tuple<TransformMatrixKHR const &,uint32_t const &,uint32_t const &,uint32_t const &,VkGeometryInstanceFlagsKHR const &,uint64_t const &> VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::reflect() const
```

Возвращает результат std::tie с аргументами  transform, instanceCustomIndex, mask, instanceShaderBindingTableRecordOffset, flags, accelerationStructureReference . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4197–4200

```
4199 Возвращает std::tie( transform, instanceCustomIndex, mask, instanceShaderBindingTableRecordOffset, flags, accelerationStructureReference )
```

<a id="sym-1955203"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4204 · prototype

```
auto VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator <=>(AccelerationStructureInstanceKHR const &) const
```

Явное объявление · строки 4204–4204

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955204"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4206 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator ==(AccelerationStructureInstanceKHR const & rhs) const
```

AST · строки 4206–4215

```
4208 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
4209   Возвращает this->reflect() == rhs.reflect()
4210   Ветка препроцессора — # else
4211     Возвращает ( transform == rhs.transform ) && ( instanceCustomIndex == rhs.instanceCustomIndex ) && ( mask == rhs.mask ) && ( instanceShaderBindingTableRecordOffset == rhs.instanceShaderBindingTableRecordOffset ) && ( flags == rhs.flags ) && ( accelerationStructureReference == rhs.accelerationStructureReference )
```

<a id="sym-1955205"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4217 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureInstanceKHR::operator !=(AccelerationStructureInstanceKHR const & rhs) const
```

AST · строки 4217–4220

```
4219 Возвращает !operator==( rhs )
```

<a id="sym-1955206"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::AccelerationStructureMatrixMotionInstanceNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4248 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::AccelerationStructureMatrixMotionInstanceNV(TransformMatrixKHR transformT0_={},TransformMatrixKHR transformT1_={},uint32_t instanceCustomIndex_={},uint32_t mask_={},uint32_t instanceShaderBindingTableRecordOffset_={},GeometryInstanceFlagsKHR flags_={},uint64_t accelerationStructureReference_={} )
```

Границы Ctags · строки 4248–4263

```
4262 Пустое тело функции.
```

<a id="sym-1955207"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::AccelerationStructureMatrixMotionInstanceNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4266 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::AccelerationStructureMatrixMotionInstanceNV(AccelerationStructureMatrixMotionInstanceNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955208"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::AccelerationStructureMatrixMotionInstanceNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4268 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::AccelerationStructureMatrixMotionInstanceNV(VkAccelerationStructureMatrixMotionInstanceNV const & rhs)
```

AST · строки 4268–4271

```
4269 Инициализирует — : AccelerationStructureMatrixMotionInstanceNV( *reinterpret_cast<AccelerationStructureMatrixMotionInstanceNV const *>( &rhs ) )
4270 Пустое тело функции.
```

<a id="sym-1955209"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4273 · prototype

```
AccelerationStructureMatrixMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator =(AccelerationStructureMatrixMotionInstanceNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955210"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4276 · function

```
AccelerationStructureMatrixMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator =(VkAccelerationStructureMatrixMotionInstanceNV const & rhs)
```

Границы Ctags · строки 4276–4280

```
4278 Записывает в *this значение *reinterpret_cast<AccelerationStructureMatrixMotionInstanceNV const *>( &rhs )
4279 Возвращает *this
```

<a id="sym-1955211"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setTransformT0

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4283 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMatrixMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setTransformT0(TransformMatrixKHR const & transformT0_)
```

Границы Ctags · строки 4283–4287

```
4285 Записывает в transformT0 значение transformT0_
4286 Возвращает *this
```

<a id="sym-1955212"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setTransformT0

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4289 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMatrixMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setTransformT0(TransformMatrixKHR const & transformT0_)
```

Границы Ctags · строки 4289–4293

```
4291 Записывает в transformT0 значение transformT0_
4292 Возвращает std::move( *this )
```

<a id="sym-1955213"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setTransformT1

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4295 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMatrixMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setTransformT1(TransformMatrixKHR const & transformT1_)
```

Границы Ctags · строки 4295–4299

```
4297 Записывает в transformT1 значение transformT1_
4298 Возвращает *this
```

<a id="sym-1955214"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setTransformT1

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4301 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMatrixMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setTransformT1(TransformMatrixKHR const & transformT1_)
```

Границы Ctags · строки 4301–4305

```
4303 Записывает в transformT1 значение transformT1_
4304 Возвращает std::move( *this )
```

<a id="sym-1955215"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setInstanceCustomIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4307 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMatrixMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setInstanceCustomIndex(uint32_t instanceCustomIndex_)
```

Границы Ctags · строки 4307–4311

```
4309 Записывает в instanceCustomIndex значение instanceCustomIndex_
4310 Возвращает *this
```

<a id="sym-1955216"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setInstanceCustomIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4313 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMatrixMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setInstanceCustomIndex(uint32_t instanceCustomIndex_)
```

Границы Ctags · строки 4313–4317

```
4315 Записывает в instanceCustomIndex значение instanceCustomIndex_
4316 Возвращает std::move( *this )
```

<a id="sym-1955217"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4319 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMatrixMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setMask(uint32_t mask_)
```

Границы Ctags · строки 4319–4323

```
4321 Записывает в mask значение mask_
4322 Возвращает *this
```

<a id="sym-1955218"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4325 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMatrixMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setMask(uint32_t mask_)
```

Границы Ctags · строки 4325–4329

```
4327 Записывает в mask значение mask_
4328 Возвращает std::move( *this )
```

<a id="sym-1955219"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setInstanceShaderBindingTableRecordOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4332 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMatrixMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setInstanceShaderBindingTableRecordOffset(uint32_t instanceShaderBindingTableRecordOffset_)
```

AST · строки 4332–4337

```
4335 Записывает в instanceShaderBindingTableRecordOffset значение instanceShaderBindingTableRecordOffset_
4336 Возвращает *this
```

<a id="sym-1955220"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setInstanceShaderBindingTableRecordOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4340 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMatrixMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setInstanceShaderBindingTableRecordOffset(uint32_t instanceShaderBindingTableRecordOffset_)
```

AST · строки 4340–4345

```
4343 Записывает в instanceShaderBindingTableRecordOffset значение instanceShaderBindingTableRecordOffset_
4344 Возвращает std::move( *this )
```

<a id="sym-1955221"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4347 · function

```
AccelerationStructureMatrixMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setFlags(GeometryInstanceFlagsKHR flags_)
```

Границы Ctags · строки 4347–4351

```
4349 Записывает в flags значение *reinterpret_cast<VkGeometryInstanceFlagsKHR *>( &flags_ )
4350 Возвращает *this
```

<a id="sym-1955222"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4353 · function

```
AccelerationStructureMatrixMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setFlags(GeometryInstanceFlagsKHR flags_)
```

Границы Ctags · строки 4353–4357

```
4355 Записывает в flags значение *reinterpret_cast<VkGeometryInstanceFlagsKHR *>( &flags_ )
4356 Возвращает std::move( *this )
```

<a id="sym-1955223"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setAccelerationStructureReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4359 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMatrixMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setAccelerationStructureReference(uint64_t accelerationStructureReference_)
```

Границы Ctags · строки 4359–4364

```
4362 Записывает в accelerationStructureReference значение accelerationStructureReference_
4363 Возвращает *this
```

<a id="sym-1955224"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setAccelerationStructureReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4366 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMatrixMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::setAccelerationStructureReference(uint64_t accelerationStructureReference_)
```

Границы Ctags · строки 4366–4371

```
4369 Записывает в accelerationStructureReference значение accelerationStructureReference_
4370 Возвращает std::move( *this )
```

<a id="sym-1955225"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator VkAccelerationStructureMatrixMotionInstanceNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4374 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator VkAccelerationStructureMatrixMotionInstanceNV const&() const
```

Границы Ctags · строки 4374–4377

```
4376 Возвращает *reinterpret_cast<const VkAccelerationStructureMatrixMotionInstanceNV *>( this )
```

<a id="sym-1955226"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator VkAccelerationStructureMatrixMotionInstanceNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4379 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator VkAccelerationStructureMatrixMotionInstanceNV&()
```

Границы Ctags · строки 4379–4382

```
4381 Возвращает *reinterpret_cast<VkAccelerationStructureMatrixMotionInstanceNV *>( this )
```

<a id="sym-1955227"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator VkAccelerationStructureMatrixMotionInstanceNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4384 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator VkAccelerationStructureMatrixMotionInstanceNV const*() const
```

Границы Ctags · строки 4384–4387

```
4386 Возвращает reinterpret_cast<const VkAccelerationStructureMatrixMotionInstanceNV *>( this )
```

<a id="sym-1955228"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator VkAccelerationStructureMatrixMotionInstanceNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4389 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator VkAccelerationStructureMatrixMotionInstanceNV*()
```

Границы Ctags · строки 4389–4392

```
4391 Возвращает reinterpret_cast<VkAccelerationStructureMatrixMotionInstanceNV *>( this )
```

<a id="sym-1955229"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4402 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::reflect() const
```

Возвращает результат std::tie с аргументами  transformT0, transformT1, instanceCustomIndex, mask, instanceShaderBindingTableRecordOffset, flags, accelerationStructureReference . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4402–4405

```
4404 Возвращает std::tie( transformT0, transformT1, instanceCustomIndex, mask, instanceShaderBindingTableRecordOffset, flags, accelerationStructureReference )
```

<a id="sym-1955230"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4409 · prototype

```
auto VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator <=>(AccelerationStructureMatrixMotionInstanceNV const &) const
```

Явное объявление · строки 4409–4409

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955231"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4411 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator ==(AccelerationStructureMatrixMotionInstanceNV const & rhs) const
```

AST · строки 4411–4420

```
4413 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
4414   Возвращает this->reflect() == rhs.reflect()
4415   Ветка препроцессора — # else
4416     Возвращает ( transformT0 == rhs.transformT0 ) && ( transformT1 == rhs.transformT1 ) && ( instanceCustomIndex == rhs.instanceCustomIndex ) && ( mask == rhs.mask ) && ( instanceShaderBindingTableRecordOffset == rhs.instanceShaderBindingTableRecordOffset ) && ( flags == rhs.flags ) && ( accelerationStructureReference == rhs.accelerationStructureReference )
```

<a id="sym-1955232"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4422 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureMatrixMotionInstanceNV::operator !=(AccelerationStructureMatrixMotionInstanceNV const & rhs) const
```

AST · строки 4422–4425

```
4424 Возвращает !operator==( rhs )
```

<a id="sym-1955233"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::AccelerationStructureMemoryRequirementsInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4456 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::AccelerationStructureMemoryRequirementsInfoNV(AccelerationStructureMemoryRequirementsTypeNV type_=AccelerationStructureMemoryRequirementsTypeNV::eObject,AccelerationStructureNV accelerationStructure_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 4456–4464

```
4463 Пустое тело функции.
```

<a id="sym-1955234"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::AccelerationStructureMemoryRequirementsInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4467 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::AccelerationStructureMemoryRequirementsInfoNV(AccelerationStructureMemoryRequirementsInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955235"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::AccelerationStructureMemoryRequirementsInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4469 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::AccelerationStructureMemoryRequirementsInfoNV(VkAccelerationStructureMemoryRequirementsInfoNV const & rhs)
```

AST · строки 4469–4472

```
4470 Инициализирует — : AccelerationStructureMemoryRequirementsInfoNV( *reinterpret_cast<AccelerationStructureMemoryRequirementsInfoNV const *>( &rhs ) )
4471 Пустое тело функции.
```

<a id="sym-1955236"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4474 · prototype

```
AccelerationStructureMemoryRequirementsInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator =(AccelerationStructureMemoryRequirementsInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955237"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4477 · function

```
AccelerationStructureMemoryRequirementsInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator =(VkAccelerationStructureMemoryRequirementsInfoNV const & rhs)
```

Границы Ctags · строки 4477–4481

```
4479 Записывает в *this значение *reinterpret_cast<AccelerationStructureMemoryRequirementsInfoNV const *>( &rhs )
4480 Возвращает *this
```

<a id="sym-1955238"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4484 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMemoryRequirementsInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 4484–4488

```
4486 Записывает в pNext значение pNext_
4487 Возвращает *this
```

<a id="sym-1955239"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4490 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMemoryRequirementsInfoNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 4490–4494

```
4492 Записывает в pNext значение pNext_
4493 Возвращает std::move( *this )
```

<a id="sym-1955240"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4496 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMemoryRequirementsInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::setType(AccelerationStructureMemoryRequirementsTypeNV type_)
```

Границы Ctags · строки 4496–4500

```
4498 Записывает в type значение type_
4499 Возвращает *this
```

<a id="sym-1955241"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4502 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMemoryRequirementsInfoNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::setType(AccelerationStructureMemoryRequirementsTypeNV type_)
```

Границы Ctags · строки 4502–4507

```
4505 Записывает в type значение type_
4506 Возвращает std::move( *this )
```

<a id="sym-1955242"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::setAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4509 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMemoryRequirementsInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::setAccelerationStructure(AccelerationStructureNV accelerationStructure_)
```

Границы Ctags · строки 4509–4514

```
4512 Записывает в accelerationStructure значение accelerationStructure_
4513 Возвращает *this
```

<a id="sym-1955243"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::setAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4516 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMemoryRequirementsInfoNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::setAccelerationStructure(AccelerationStructureNV accelerationStructure_)
```

Границы Ctags · строки 4516–4521

```
4519 Записывает в accelerationStructure значение accelerationStructure_
4520 Возвращает std::move( *this )
```

<a id="sym-1955244"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator VkAccelerationStructureMemoryRequirementsInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4524 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator VkAccelerationStructureMemoryRequirementsInfoNV const&() const
```

Границы Ctags · строки 4524–4527

```
4526 Возвращает *reinterpret_cast<const VkAccelerationStructureMemoryRequirementsInfoNV *>( this )
```

<a id="sym-1955245"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator VkAccelerationStructureMemoryRequirementsInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4529 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator VkAccelerationStructureMemoryRequirementsInfoNV&()
```

Границы Ctags · строки 4529–4532

```
4531 Возвращает *reinterpret_cast<VkAccelerationStructureMemoryRequirementsInfoNV *>( this )
```

<a id="sym-1955246"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator VkAccelerationStructureMemoryRequirementsInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4534 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator VkAccelerationStructureMemoryRequirementsInfoNV const*() const
```

Границы Ctags · строки 4534–4537

```
4536 Возвращает reinterpret_cast<const VkAccelerationStructureMemoryRequirementsInfoNV *>( this )
```

<a id="sym-1955247"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator VkAccelerationStructureMemoryRequirementsInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4539 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator VkAccelerationStructureMemoryRequirementsInfoNV*()
```

Границы Ctags · строки 4539–4542

```
4541 Возвращает reinterpret_cast<VkAccelerationStructureMemoryRequirementsInfoNV *>( this )
```

<a id="sym-1955248"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4546 · function

```
std::tuple<StructureType const &,const void * const &,AccelerationStructureMemoryRequirementsTypeNV const &,AccelerationStructureNV const &> VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, type, accelerationStructure . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4546–4549

```
4548 Возвращает std::tie( sType, pNext, type, accelerationStructure )
```

<a id="sym-1955249"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4553 · prototype

```
auto VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator <=>(AccelerationStructureMemoryRequirementsInfoNV const &) const
```

Явное объявление · строки 4553–4553

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955250"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4555 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator ==(AccelerationStructureMemoryRequirementsInfoNV const & rhs) const
```

AST · строки 4555–4562

```
4557 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
4558   Возвращает this->reflect() == rhs.reflect()
4559   Ветка препроцессора — # else
4560     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( type == rhs.type ) && ( accelerationStructure == rhs.accelerationStructure )
```

<a id="sym-1955251"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4564 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureMemoryRequirementsInfoNV::operator !=(AccelerationStructureMemoryRequirementsInfoNV const & rhs) const
```

AST · строки 4564–4567

```
4566 Возвращает !operator==( rhs )
```

<a id="sym-1955252"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::AccelerationStructureMotionInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4601 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::AccelerationStructureMotionInfoNV(uint32_t maxInstances_={},AccelerationStructureMotionInfoFlagsNV flags_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 4601–4608

```
4607 Пустое тело функции.
```

<a id="sym-1955253"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::AccelerationStructureMotionInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4610 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::AccelerationStructureMotionInfoNV(AccelerationStructureMotionInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955254"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::AccelerationStructureMotionInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4612 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::AccelerationStructureMotionInfoNV(VkAccelerationStructureMotionInfoNV const & rhs)
```

AST · строки 4612–4615

```
4613 Инициализирует — : AccelerationStructureMotionInfoNV( *reinterpret_cast<AccelerationStructureMotionInfoNV const *>( &rhs ) )
4614 Пустое тело функции.
```

<a id="sym-1955255"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4617 · prototype

```
AccelerationStructureMotionInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator =(AccelerationStructureMotionInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955256"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4620 · function

```
AccelerationStructureMotionInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator =(VkAccelerationStructureMotionInfoNV const & rhs)
```

Границы Ctags · строки 4620–4624

```
4622 Записывает в *this значение *reinterpret_cast<AccelerationStructureMotionInfoNV const *>( &rhs )
4623 Возвращает *this
```

<a id="sym-1955257"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4627 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 4627–4631

```
4629 Записывает в pNext значение pNext_
4630 Возвращает *this
```

<a id="sym-1955258"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4633 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInfoNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 4633–4637

```
4635 Записывает в pNext значение pNext_
4636 Возвращает std::move( *this )
```

<a id="sym-1955259"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::setMaxInstances

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4639 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::setMaxInstances(uint32_t maxInstances_)
```

Границы Ctags · строки 4639–4643

```
4641 Записывает в maxInstances значение maxInstances_
4642 Возвращает *this
```

<a id="sym-1955260"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::setMaxInstances

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4645 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInfoNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::setMaxInstances(uint32_t maxInstances_)
```

Границы Ctags · строки 4645–4649

```
4647 Записывает в maxInstances значение maxInstances_
4648 Возвращает std::move( *this )
```

<a id="sym-1955261"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4651 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInfoNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::setFlags(AccelerationStructureMotionInfoFlagsNV flags_)
```

Границы Ctags · строки 4651–4655

```
4653 Записывает в flags значение flags_
4654 Возвращает *this
```

<a id="sym-1955262"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4657 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInfoNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::setFlags(AccelerationStructureMotionInfoFlagsNV flags_)
```

Границы Ctags · строки 4657–4661

```
4659 Записывает в flags значение flags_
4660 Возвращает std::move( *this )
```

<a id="sym-1955263"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator VkAccelerationStructureMotionInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4664 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator VkAccelerationStructureMotionInfoNV const&() const
```

Границы Ctags · строки 4664–4667

```
4666 Возвращает *reinterpret_cast<const VkAccelerationStructureMotionInfoNV *>( this )
```

<a id="sym-1955264"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator VkAccelerationStructureMotionInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4669 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator VkAccelerationStructureMotionInfoNV&()
```

Границы Ctags · строки 4669–4672

```
4671 Возвращает *reinterpret_cast<VkAccelerationStructureMotionInfoNV *>( this )
```

<a id="sym-1955265"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator VkAccelerationStructureMotionInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4674 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator VkAccelerationStructureMotionInfoNV const*() const
```

Границы Ctags · строки 4674–4677

```
4676 Возвращает reinterpret_cast<const VkAccelerationStructureMotionInfoNV *>( this )
```

<a id="sym-1955266"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator VkAccelerationStructureMotionInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4679 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator VkAccelerationStructureMotionInfoNV*()
```

Границы Ctags · строки 4679–4682

```
4681 Возвращает reinterpret_cast<VkAccelerationStructureMotionInfoNV *>( this )
```

<a id="sym-1955267"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4686 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,AccelerationStructureMotionInfoFlagsNV const &> VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxInstances, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4686–4689

```
4688 Возвращает std::tie( sType, pNext, maxInstances, flags )
```

<a id="sym-1955268"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4693 · prototype

```
auto VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator <=>(AccelerationStructureMotionInfoNV const &) const
```

Явное объявление · строки 4693–4693

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955269"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4695 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator ==(AccelerationStructureMotionInfoNV const & rhs) const
```

AST · строки 4695–4702

```
4697 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
4698   Возвращает this->reflect() == rhs.reflect()
4699   Ветка препроцессора — # else
4700     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( maxInstances == rhs.maxInstances ) && ( flags == rhs.flags )
```

<a id="sym-1955270"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4704 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInfoNV::operator !=(AccelerationStructureMotionInfoNV const & rhs) const
```

AST · строки 4704–4707

```
4706 Возвращает !operator==( rhs )
```

<a id="sym-1955271"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::SRTDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4737 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SRTDataNV::SRTDataNV(float sx_={},float a_={},float b_={},float pvx_={},float sy_={},float c_={},float pvy_={},float sz_={},float pvz_={},float qx_={},float qy_={},float qz_={},float qw_={},float tx_={},float ty_={},float tz_={} )
```

Границы Ctags · строки 4737–4770

```
4769 Пустое тело функции.
```

<a id="sym-1955272"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::SRTDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4772 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SRTDataNV::SRTDataNV(SRTDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955273"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::SRTDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4774 · function

```
VULKAN_HPP_NAMESPACE::SRTDataNV::SRTDataNV(VkSRTDataNV const & rhs)
```

AST · строки 4774–4774

```
4774 Инициализирует — : SRTDataNV( *reinterpret_cast<SRTDataNV const *>( &rhs ) )
4774 Пустое тело функции.
```

<a id="sym-1955274"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4776 · prototype

```
SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::operator =(SRTDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955275"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4779 · function

```
SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::operator =(VkSRTDataNV const & rhs)
```

Границы Ctags · строки 4779–4783

```
4781 Записывает в *this значение *reinterpret_cast<SRTDataNV const *>( &rhs )
4782 Возвращает *this
```

<a id="sym-1955276"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setSx

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4786 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::setSx(float sx_)
```

Границы Ctags · строки 4786–4790

```
4788 Записывает в sx значение sx_
4789 Возвращает *this
```

<a id="sym-1955277"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setSx

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4792 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV && VULKAN_HPP_NAMESPACE::SRTDataNV::setSx(float sx_)
```

Границы Ctags · строки 4792–4796

```
4794 Записывает в sx значение sx_
4795 Возвращает std::move( *this )
```

<a id="sym-1955278"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4798 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::setA(float a_)
```

Границы Ctags · строки 4798–4802

```
4800 Записывает в a значение a_
4801 Возвращает *this
```

<a id="sym-1955279"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4804 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV && VULKAN_HPP_NAMESPACE::SRTDataNV::setA(float a_)
```

Границы Ctags · строки 4804–4808

```
4806 Записывает в a значение a_
4807 Возвращает std::move( *this )
```

<a id="sym-1955280"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setB

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4810 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::setB(float b_)
```

Границы Ctags · строки 4810–4814

```
4812 Записывает в b значение b_
4813 Возвращает *this
```

<a id="sym-1955281"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setB

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4816 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV && VULKAN_HPP_NAMESPACE::SRTDataNV::setB(float b_)
```

Границы Ctags · строки 4816–4820

```
4818 Записывает в b значение b_
4819 Возвращает std::move( *this )
```

<a id="sym-1955282"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setPvx

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4822 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::setPvx(float pvx_)
```

Границы Ctags · строки 4822–4826

```
4824 Записывает в pvx значение pvx_
4825 Возвращает *this
```

<a id="sym-1955283"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setPvx

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4828 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV && VULKAN_HPP_NAMESPACE::SRTDataNV::setPvx(float pvx_)
```

Границы Ctags · строки 4828–4832

```
4830 Записывает в pvx значение pvx_
4831 Возвращает std::move( *this )
```

<a id="sym-1955284"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setSy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4834 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::setSy(float sy_)
```

Границы Ctags · строки 4834–4838

```
4836 Записывает в sy значение sy_
4837 Возвращает *this
```

<a id="sym-1955285"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setSy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4840 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV && VULKAN_HPP_NAMESPACE::SRTDataNV::setSy(float sy_)
```

Границы Ctags · строки 4840–4844

```
4842 Записывает в sy значение sy_
4843 Возвращает std::move( *this )
```

<a id="sym-1955286"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setC

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4846 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::setC(float c_)
```

Границы Ctags · строки 4846–4850

```
4848 Записывает в c значение c_
4849 Возвращает *this
```

<a id="sym-1955287"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setC

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4852 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV && VULKAN_HPP_NAMESPACE::SRTDataNV::setC(float c_)
```

Границы Ctags · строки 4852–4856

```
4854 Записывает в c значение c_
4855 Возвращает std::move( *this )
```

<a id="sym-1955288"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setPvy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4858 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::setPvy(float pvy_)
```

Границы Ctags · строки 4858–4862

```
4860 Записывает в pvy значение pvy_
4861 Возвращает *this
```

<a id="sym-1955289"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setPvy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4864 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV && VULKAN_HPP_NAMESPACE::SRTDataNV::setPvy(float pvy_)
```

Границы Ctags · строки 4864–4868

```
4866 Записывает в pvy значение pvy_
4867 Возвращает std::move( *this )
```

<a id="sym-1955290"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setSz

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4870 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::setSz(float sz_)
```

Границы Ctags · строки 4870–4874

```
4872 Записывает в sz значение sz_
4873 Возвращает *this
```

<a id="sym-1955291"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setSz

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4876 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV && VULKAN_HPP_NAMESPACE::SRTDataNV::setSz(float sz_)
```

Границы Ctags · строки 4876–4880

```
4878 Записывает в sz значение sz_
4879 Возвращает std::move( *this )
```

<a id="sym-1955292"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setPvz

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4882 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::setPvz(float pvz_)
```

Границы Ctags · строки 4882–4886

```
4884 Записывает в pvz значение pvz_
4885 Возвращает *this
```

<a id="sym-1955293"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setPvz

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4888 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV && VULKAN_HPP_NAMESPACE::SRTDataNV::setPvz(float pvz_)
```

Границы Ctags · строки 4888–4892

```
4890 Записывает в pvz значение pvz_
4891 Возвращает std::move( *this )
```

<a id="sym-1955294"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setQx

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4894 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::setQx(float qx_)
```

Границы Ctags · строки 4894–4898

```
4896 Записывает в qx значение qx_
4897 Возвращает *this
```

<a id="sym-1955295"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setQx

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4900 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV && VULKAN_HPP_NAMESPACE::SRTDataNV::setQx(float qx_)
```

Границы Ctags · строки 4900–4904

```
4902 Записывает в qx значение qx_
4903 Возвращает std::move( *this )
```

<a id="sym-1955296"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setQy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4906 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::setQy(float qy_)
```

Границы Ctags · строки 4906–4910

```
4908 Записывает в qy значение qy_
4909 Возвращает *this
```

<a id="sym-1955297"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setQy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4912 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV && VULKAN_HPP_NAMESPACE::SRTDataNV::setQy(float qy_)
```

Границы Ctags · строки 4912–4916

```
4914 Записывает в qy значение qy_
4915 Возвращает std::move( *this )
```

<a id="sym-1955298"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setQz

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4918 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::setQz(float qz_)
```

Границы Ctags · строки 4918–4922

```
4920 Записывает в qz значение qz_
4921 Возвращает *this
```

<a id="sym-1955299"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setQz

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4924 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV && VULKAN_HPP_NAMESPACE::SRTDataNV::setQz(float qz_)
```

Границы Ctags · строки 4924–4928

```
4926 Записывает в qz значение qz_
4927 Возвращает std::move( *this )
```

<a id="sym-1955300"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setQw

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4930 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::setQw(float qw_)
```

Границы Ctags · строки 4930–4934

```
4932 Записывает в qw значение qw_
4933 Возвращает *this
```

<a id="sym-1955301"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setQw

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4936 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV && VULKAN_HPP_NAMESPACE::SRTDataNV::setQw(float qw_)
```

Границы Ctags · строки 4936–4940

```
4938 Записывает в qw значение qw_
4939 Возвращает std::move( *this )
```

<a id="sym-1955302"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setTx

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4942 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::setTx(float tx_)
```

Границы Ctags · строки 4942–4946

```
4944 Записывает в tx значение tx_
4945 Возвращает *this
```

<a id="sym-1955303"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setTx

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4948 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV && VULKAN_HPP_NAMESPACE::SRTDataNV::setTx(float tx_)
```

Границы Ctags · строки 4948–4952

```
4950 Записывает в tx значение tx_
4951 Возвращает std::move( *this )
```

<a id="sym-1955304"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setTy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4954 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::setTy(float ty_)
```

Границы Ctags · строки 4954–4958

```
4956 Записывает в ty значение ty_
4957 Возвращает *this
```

<a id="sym-1955305"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setTy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4960 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV && VULKAN_HPP_NAMESPACE::SRTDataNV::setTy(float ty_)
```

Границы Ctags · строки 4960–4964

```
4962 Записывает в ty значение ty_
4963 Возвращает std::move( *this )
```

<a id="sym-1955306"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setTz

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4966 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV & VULKAN_HPP_NAMESPACE::SRTDataNV::setTz(float tz_)
```

Границы Ctags · строки 4966–4970

```
4968 Записывает в tz значение tz_
4969 Возвращает *this
```

<a id="sym-1955307"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::setTz

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4972 · function

```
VULKAN_HPP_CONSTEXPR_14 SRTDataNV && VULKAN_HPP_NAMESPACE::SRTDataNV::setTz(float tz_)
```

Границы Ctags · строки 4972–4976

```
4974 Записывает в tz значение tz_
4975 Возвращает std::move( *this )
```

<a id="sym-1955308"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::operator VkSRTDataNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4979 · function

```
VULKAN_HPP_NAMESPACE::SRTDataNV::operator VkSRTDataNV const&() const
```

Границы Ctags · строки 4979–4982

```
4981 Возвращает *reinterpret_cast<const VkSRTDataNV *>( this )
```

<a id="sym-1955309"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::operator VkSRTDataNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4984 · function

```
VULKAN_HPP_NAMESPACE::SRTDataNV::operator VkSRTDataNV&()
```

Границы Ctags · строки 4984–4987

```
4986 Возвращает *reinterpret_cast<VkSRTDataNV *>( this )
```

<a id="sym-1955310"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::operator VkSRTDataNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4989 · function

```
VULKAN_HPP_NAMESPACE::SRTDataNV::operator VkSRTDataNV const*() const
```

Границы Ctags · строки 4989–4992

```
4991 Возвращает reinterpret_cast<const VkSRTDataNV *>( this )
```

<a id="sym-1955311"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::operator VkSRTDataNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 4994 · function

```
VULKAN_HPP_NAMESPACE::SRTDataNV::operator VkSRTDataNV*()
```

Границы Ctags · строки 4994–4997

```
4996 Возвращает reinterpret_cast<VkSRTDataNV *>( this )
```

<a id="sym-1955312"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5016 · function

```
VULKAN_HPP_NAMESPACE::SRTDataNV::reflect() const
```

Возвращает результат std::tie с аргументами  sx, a, b, pvx, sy, c, pvy, sz, pvz, qx, qy, qz, qw, tx, ty, tz . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5016–5019

```
5018 Возвращает std::tie( sx, a, b, pvx, sy, c, pvy, sz, pvz, qx, qy, qz, qw, tx, ty, tz )
```

<a id="sym-1955313"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5023 · prototype

```
auto VULKAN_HPP_NAMESPACE::SRTDataNV::operator <=>(SRTDataNV const &) const
```

Явное объявление · строки 5023–5023

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955314"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5025 · function

```
bool VULKAN_HPP_NAMESPACE::SRTDataNV::operator ==(SRTDataNV const & rhs) const
```

AST · строки 5025–5034

```
5027 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
5028   Возвращает this->reflect() == rhs.reflect()
5029   Ветка препроцессора — # else
5030     Возвращает ( sx == rhs.sx ) && ( a == rhs.a ) && ( b == rhs.b ) && ( pvx == rhs.pvx ) && ( sy == rhs.sy ) && ( c == rhs.c ) && ( pvy == rhs.pvy ) && ( sz == rhs.sz ) && ( pvz == rhs.pvz ) && ( qx == rhs.qx ) && ( qy == rhs.qy ) && ( qz == rhs.qz ) && ( qw == rhs.qw ) && ( tx == rhs.tx ) && ( ty == rhs.ty ) && ( tz == rhs.tz )
```

<a id="sym-1955315"></a>

## VULKAN_HPP_NAMESPACE::SRTDataNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5036 · function

```
bool VULKAN_HPP_NAMESPACE::SRTDataNV::operator !=(SRTDataNV const & rhs) const
```

AST · строки 5036–5039

```
5038 Возвращает !operator==( rhs )
```

<a id="sym-1955316"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::AccelerationStructureSRTMotionInstanceNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5076 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::AccelerationStructureSRTMotionInstanceNV(SRTDataNV transformT0_={},SRTDataNV transformT1_={},uint32_t instanceCustomIndex_={},uint32_t mask_={},uint32_t instanceShaderBindingTableRecordOffset_={},GeometryInstanceFlagsKHR flags_={},uint64_t accelerationStructureReference_={} )
```

Границы Ctags · строки 5076–5091

```
5090 Пустое тело функции.
```

<a id="sym-1955317"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::AccelerationStructureSRTMotionInstanceNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5093 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::AccelerationStructureSRTMotionInstanceNV(AccelerationStructureSRTMotionInstanceNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955318"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::AccelerationStructureSRTMotionInstanceNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5095 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::AccelerationStructureSRTMotionInstanceNV(VkAccelerationStructureSRTMotionInstanceNV const & rhs)
```

AST · строки 5095–5098

```
5096 Инициализирует — : AccelerationStructureSRTMotionInstanceNV( *reinterpret_cast<AccelerationStructureSRTMotionInstanceNV const *>( &rhs ) )
5097 Пустое тело функции.
```

<a id="sym-1955319"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5100 · prototype

```
AccelerationStructureSRTMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator =(AccelerationStructureSRTMotionInstanceNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955320"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5103 · function

```
AccelerationStructureSRTMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator =(VkAccelerationStructureSRTMotionInstanceNV const & rhs)
```

Границы Ctags · строки 5103–5107

```
5105 Записывает в *this значение *reinterpret_cast<AccelerationStructureSRTMotionInstanceNV const *>( &rhs )
5106 Возвращает *this
```

<a id="sym-1955321"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setTransformT0

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5110 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureSRTMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setTransformT0(SRTDataNV const & transformT0_)
```

Границы Ctags · строки 5110–5114

```
5112 Записывает в transformT0 значение transformT0_
5113 Возвращает *this
```

<a id="sym-1955322"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setTransformT0

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5116 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureSRTMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setTransformT0(SRTDataNV const & transformT0_)
```

Границы Ctags · строки 5116–5120

```
5118 Записывает в transformT0 значение transformT0_
5119 Возвращает std::move( *this )
```

<a id="sym-1955323"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setTransformT1

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5122 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureSRTMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setTransformT1(SRTDataNV const & transformT1_)
```

Границы Ctags · строки 5122–5126

```
5124 Записывает в transformT1 значение transformT1_
5125 Возвращает *this
```

<a id="sym-1955324"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setTransformT1

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5128 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureSRTMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setTransformT1(SRTDataNV const & transformT1_)
```

Границы Ctags · строки 5128–5132

```
5130 Записывает в transformT1 значение transformT1_
5131 Возвращает std::move( *this )
```

<a id="sym-1955325"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setInstanceCustomIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5134 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureSRTMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setInstanceCustomIndex(uint32_t instanceCustomIndex_)
```

Границы Ctags · строки 5134–5138

```
5136 Записывает в instanceCustomIndex значение instanceCustomIndex_
5137 Возвращает *this
```

<a id="sym-1955326"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setInstanceCustomIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5140 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureSRTMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setInstanceCustomIndex(uint32_t instanceCustomIndex_)
```

Границы Ctags · строки 5140–5144

```
5142 Записывает в instanceCustomIndex значение instanceCustomIndex_
5143 Возвращает std::move( *this )
```

<a id="sym-1955327"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5146 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureSRTMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setMask(uint32_t mask_)
```

Границы Ctags · строки 5146–5150

```
5148 Записывает в mask значение mask_
5149 Возвращает *this
```

<a id="sym-1955328"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5152 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureSRTMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setMask(uint32_t mask_)
```

Границы Ctags · строки 5152–5156

```
5154 Записывает в mask значение mask_
5155 Возвращает std::move( *this )
```

<a id="sym-1955329"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setInstanceShaderBindingTableRecordOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5159 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureSRTMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setInstanceShaderBindingTableRecordOffset(uint32_t instanceShaderBindingTableRecordOffset_)
```

AST · строки 5159–5164

```
5162 Записывает в instanceShaderBindingTableRecordOffset значение instanceShaderBindingTableRecordOffset_
5163 Возвращает *this
```

<a id="sym-1955330"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setInstanceShaderBindingTableRecordOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5167 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureSRTMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setInstanceShaderBindingTableRecordOffset(uint32_t instanceShaderBindingTableRecordOffset_)
```

AST · строки 5167–5172

```
5170 Записывает в instanceShaderBindingTableRecordOffset значение instanceShaderBindingTableRecordOffset_
5171 Возвращает std::move( *this )
```

<a id="sym-1955331"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5174 · function

```
AccelerationStructureSRTMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setFlags(GeometryInstanceFlagsKHR flags_)
```

Границы Ctags · строки 5174–5178

```
5176 Записывает в flags значение *reinterpret_cast<VkGeometryInstanceFlagsKHR *>( &flags_ )
5177 Возвращает *this
```

<a id="sym-1955332"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5180 · function

```
AccelerationStructureSRTMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setFlags(GeometryInstanceFlagsKHR flags_)
```

Границы Ctags · строки 5180–5184

```
5182 Записывает в flags значение *reinterpret_cast<VkGeometryInstanceFlagsKHR *>( &flags_ )
5183 Возвращает std::move( *this )
```

<a id="sym-1955333"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setAccelerationStructureReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5186 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureSRTMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setAccelerationStructureReference(uint64_t accelerationStructureReference_)
```

Границы Ctags · строки 5186–5191

```
5189 Записывает в accelerationStructureReference значение accelerationStructureReference_
5190 Возвращает *this
```

<a id="sym-1955334"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setAccelerationStructureReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5193 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureSRTMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::setAccelerationStructureReference(uint64_t accelerationStructureReference_)
```

Границы Ctags · строки 5193–5198

```
5196 Записывает в accelerationStructureReference значение accelerationStructureReference_
5197 Возвращает std::move( *this )
```

<a id="sym-1955335"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator VkAccelerationStructureSRTMotionInstanceNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5201 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator VkAccelerationStructureSRTMotionInstanceNV const&() const
```

Границы Ctags · строки 5201–5204

```
5203 Возвращает *reinterpret_cast<const VkAccelerationStructureSRTMotionInstanceNV *>( this )
```

<a id="sym-1955336"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator VkAccelerationStructureSRTMotionInstanceNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5206 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator VkAccelerationStructureSRTMotionInstanceNV&()
```

Границы Ctags · строки 5206–5209

```
5208 Возвращает *reinterpret_cast<VkAccelerationStructureSRTMotionInstanceNV *>( this )
```

<a id="sym-1955337"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator VkAccelerationStructureSRTMotionInstanceNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5211 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator VkAccelerationStructureSRTMotionInstanceNV const*() const
```

Границы Ctags · строки 5211–5214

```
5213 Возвращает reinterpret_cast<const VkAccelerationStructureSRTMotionInstanceNV *>( this )
```

<a id="sym-1955338"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator VkAccelerationStructureSRTMotionInstanceNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5216 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator VkAccelerationStructureSRTMotionInstanceNV*()
```

Границы Ctags · строки 5216–5219

```
5218 Возвращает reinterpret_cast<VkAccelerationStructureSRTMotionInstanceNV *>( this )
```

<a id="sym-1955339"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5223 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::reflect() const
```

Возвращает результат std::tie с аргументами  transformT0, transformT1, instanceCustomIndex, mask, instanceShaderBindingTableRecordOffset, flags, accelerationStructureReference . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5223–5226

```
5225 Возвращает std::tie( transformT0, transformT1, instanceCustomIndex, mask, instanceShaderBindingTableRecordOffset, flags, accelerationStructureReference )
```

<a id="sym-1955340"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5230 · prototype

```
auto VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator <=>(AccelerationStructureSRTMotionInstanceNV const &) const
```

Явное объявление · строки 5230–5230

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955341"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5232 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator ==(AccelerationStructureSRTMotionInstanceNV const & rhs) const
```

AST · строки 5232–5241

```
5234 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
5235   Возвращает this->reflect() == rhs.reflect()
5236   Ветка препроцессора — # else
5237     Возвращает ( transformT0 == rhs.transformT0 ) && ( transformT1 == rhs.transformT1 ) && ( instanceCustomIndex == rhs.instanceCustomIndex ) && ( mask == rhs.mask ) && ( instanceShaderBindingTableRecordOffset == rhs.instanceShaderBindingTableRecordOffset ) && ( flags == rhs.flags ) && ( accelerationStructureReference == rhs.accelerationStructureReference )
```

<a id="sym-1955342"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5243 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureSRTMotionInstanceNV::operator !=(AccelerationStructureSRTMotionInstanceNV const & rhs) const
```

AST · строки 5243–5246

```
5245 Возвращает !operator==( rhs )
```

<a id="sym-1955343"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::AccelerationStructureMotionInstanceDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5272 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::AccelerationStructureMotionInstanceDataNV(AccelerationStructureInstanceKHR staticInstance_={} )
```

Границы Ctags · строки 5272–5275

```
5274 Пустое тело функции.
```

<a id="sym-1955344"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::AccelerationStructureMotionInstanceDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5277 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::AccelerationStructureMotionInstanceDataNV(AccelerationStructureMatrixMotionInstanceNV matrixMotionInstance_)
```

Границы Ctags · строки 5277–5280

```
5279 Пустое тело функции.
```

<a id="sym-1955345"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::AccelerationStructureMotionInstanceDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5282 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::AccelerationStructureMotionInstanceDataNV(AccelerationStructureSRTMotionInstanceNV srtMotionInstance_)
```

Границы Ctags · строки 5282–5285

```
5284 Пустое тело функции.
```

<a id="sym-1955346"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::setStaticInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5289 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInstanceDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::setStaticInstance(AccelerationStructureInstanceKHR const & staticInstance_)
```

Границы Ctags · строки 5289–5294

```
5292 Записывает в staticInstance значение staticInstance_
5293 Возвращает *this
```

<a id="sym-1955347"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::setStaticInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5296 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInstanceDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::setStaticInstance(AccelerationStructureInstanceKHR const & staticInstance_)
```

Границы Ctags · строки 5296–5301

```
5299 Записывает в staticInstance значение staticInstance_
5300 Возвращает std::move( *this )
```

<a id="sym-1955348"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::setMatrixMotionInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5304 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInstanceDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::setMatrixMotionInstance(AccelerationStructureMatrixMotionInstanceNV const & matrixMotionInstance_)
```

AST · строки 5304–5309

```
5307 Записывает в matrixMotionInstance значение matrixMotionInstance_
5308 Возвращает *this
```

<a id="sym-1955349"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::setMatrixMotionInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5312 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInstanceDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::setMatrixMotionInstance(AccelerationStructureMatrixMotionInstanceNV const & matrixMotionInstance_)
```

AST · строки 5312–5317

```
5315 Записывает в matrixMotionInstance значение matrixMotionInstance_
5316 Возвращает std::move( *this )
```

<a id="sym-1955350"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::setSrtMotionInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5320 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInstanceDataNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::setSrtMotionInstance(AccelerationStructureSRTMotionInstanceNV const & srtMotionInstance_)
```

AST · строки 5320–5325

```
5323 Записывает в srtMotionInstance значение srtMotionInstance_
5324 Возвращает *this
```

<a id="sym-1955351"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::setSrtMotionInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5328 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInstanceDataNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::setSrtMotionInstance(AccelerationStructureSRTMotionInstanceNV const & srtMotionInstance_)
```

AST · строки 5328–5333

```
5331 Записывает в srtMotionInstance значение srtMotionInstance_
5332 Возвращает std::move( *this )
```

<a id="sym-1955352"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::operator VkAccelerationStructureMotionInstanceDataNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5336 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::operator VkAccelerationStructureMotionInstanceDataNV const&() const
```

Границы Ctags · строки 5336–5339

```
5338 Возвращает *reinterpret_cast<const VkAccelerationStructureMotionInstanceDataNV *>( this )
```

<a id="sym-1955353"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::operator VkAccelerationStructureMotionInstanceDataNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5341 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceDataNV::operator VkAccelerationStructureMotionInstanceDataNV&()
```

Границы Ctags · строки 5341–5344

```
5343 Возвращает *reinterpret_cast<VkAccelerationStructureMotionInstanceDataNV *>( this )
```

<a id="sym-1955354"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::AccelerationStructureMotionInstanceNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5373 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::AccelerationStructureMotionInstanceNV(AccelerationStructureMotionInstanceTypeNV type_=AccelerationStructureMotionInstanceTypeNV::eStatic,AccelerationStructureMotionInstanceFlagsNV flags_={},AccelerationStructureMotionInstanceDataNV data_={} )
```

AST · строки 5373–5380

```
5376 Инициализирует — : type{ type_ } , flags{ flags_ } , data{ data_ }
5379 Пустое тело функции.
```

<a id="sym-1955355"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::AccelerationStructureMotionInstanceNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5382 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::AccelerationStructureMotionInstanceNV(AccelerationStructureMotionInstanceNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955356"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::AccelerationStructureMotionInstanceNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5384 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::AccelerationStructureMotionInstanceNV(VkAccelerationStructureMotionInstanceNV const & rhs)
```

AST · строки 5384–5387

```
5385 Инициализирует — : AccelerationStructureMotionInstanceNV( *reinterpret_cast<AccelerationStructureMotionInstanceNV const *>( &rhs ) )
5386 Пустое тело функции.
```

<a id="sym-1955357"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5389 · prototype

```
AccelerationStructureMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::operator =(AccelerationStructureMotionInstanceNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955358"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5392 · function

```
AccelerationStructureMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::operator =(VkAccelerationStructureMotionInstanceNV const & rhs)
```

Границы Ctags · строки 5392–5396

```
5394 Записывает в *this значение *reinterpret_cast<AccelerationStructureMotionInstanceNV const *>( &rhs )
5395 Возвращает *this
```

<a id="sym-1955359"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5399 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::setType(AccelerationStructureMotionInstanceTypeNV type_)
```

Границы Ctags · строки 5399–5403

```
5401 Записывает в type значение type_
5402 Возвращает *this
```

<a id="sym-1955360"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5405 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::setType(AccelerationStructureMotionInstanceTypeNV type_)
```

Границы Ctags · строки 5405–5409

```
5407 Записывает в type значение type_
5408 Возвращает std::move( *this )
```

<a id="sym-1955361"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5411 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::setFlags(AccelerationStructureMotionInstanceFlagsNV flags_)
```

Границы Ctags · строки 5411–5415

```
5413 Записывает в flags значение flags_
5414 Возвращает *this
```

<a id="sym-1955362"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5417 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::setFlags(AccelerationStructureMotionInstanceFlagsNV flags_)
```

Границы Ctags · строки 5417–5421

```
5419 Записывает в flags значение flags_
5420 Возвращает std::move( *this )
```

<a id="sym-1955363"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5423 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInstanceNV & VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::setData(AccelerationStructureMotionInstanceDataNV const & data_)
```

Границы Ctags · строки 5423–5427

```
5425 Записывает в data значение data_
5426 Возвращает *this
```

<a id="sym-1955364"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5429 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureMotionInstanceNV && VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::setData(AccelerationStructureMotionInstanceDataNV const & data_)
```

Границы Ctags · строки 5429–5433

```
5431 Записывает в data значение data_
5432 Возвращает std::move( *this )
```

<a id="sym-1955365"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::operator VkAccelerationStructureMotionInstanceNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5436 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::operator VkAccelerationStructureMotionInstanceNV const&() const
```

Границы Ctags · строки 5436–5439

```
5438 Возвращает *reinterpret_cast<const VkAccelerationStructureMotionInstanceNV *>( this )
```

<a id="sym-1955366"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::operator VkAccelerationStructureMotionInstanceNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5441 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::operator VkAccelerationStructureMotionInstanceNV&()
```

Границы Ctags · строки 5441–5444

```
5443 Возвращает *reinterpret_cast<VkAccelerationStructureMotionInstanceNV *>( this )
```

<a id="sym-1955367"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::operator VkAccelerationStructureMotionInstanceNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5446 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::operator VkAccelerationStructureMotionInstanceNV const*() const
```

Границы Ctags · строки 5446–5449

```
5448 Возвращает reinterpret_cast<const VkAccelerationStructureMotionInstanceNV *>( this )
```

<a id="sym-1955368"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::operator VkAccelerationStructureMotionInstanceNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5451 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::operator VkAccelerationStructureMotionInstanceNV*()
```

Границы Ctags · строки 5451–5454

```
5453 Возвращает reinterpret_cast<VkAccelerationStructureMotionInstanceNV *>( this )
```

<a id="sym-1955369"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5460 · function

```
std::tuple<AccelerationStructureMotionInstanceTypeNV const &,AccelerationStructureMotionInstanceFlagsNV const &,AccelerationStructureMotionInstanceDataNV const &> VULKAN_HPP_NAMESPACE::AccelerationStructureMotionInstanceNV::reflect() const
```

Возвращает результат std::tie с аргументами  type, flags, data . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5460–5463

```
5462 Возвращает std::tie( type, flags, data )
```

<a id="sym-1955370"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::MicromapUsageEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5486 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MicromapUsageEXT::MicromapUsageEXT(uint32_t count_={},uint32_t subdivisionLevel_={},uint32_t format_={} )
```

Границы Ctags · строки 5486–5491

```
5490 Пустое тело функции.
```

<a id="sym-1955371"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::MicromapUsageEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5493 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MicromapUsageEXT::MicromapUsageEXT(MicromapUsageEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955372"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::MicromapUsageEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5495 · function

```
VULKAN_HPP_NAMESPACE::MicromapUsageEXT::MicromapUsageEXT(VkMicromapUsageEXT const & rhs)
```

AST · строки 5495–5495

```
5495 Инициализирует — : MicromapUsageEXT( *reinterpret_cast<MicromapUsageEXT const *>( &rhs ) )
5495 Пустое тело функции.
```

<a id="sym-1955373"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5497 · prototype

```
MicromapUsageEXT & VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator =(MicromapUsageEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955374"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5500 · function

```
MicromapUsageEXT & VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator =(VkMicromapUsageEXT const & rhs)
```

Границы Ctags · строки 5500–5504

```
5502 Записывает в *this значение *reinterpret_cast<MicromapUsageEXT const *>( &rhs )
5503 Возвращает *this
```

<a id="sym-1955375"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::setCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5507 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapUsageEXT & VULKAN_HPP_NAMESPACE::MicromapUsageEXT::setCount(uint32_t count_)
```

Границы Ctags · строки 5507–5511

```
5509 Записывает в count значение count_
5510 Возвращает *this
```

<a id="sym-1955376"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::setCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5513 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapUsageEXT && VULKAN_HPP_NAMESPACE::MicromapUsageEXT::setCount(uint32_t count_)
```

Границы Ctags · строки 5513–5517

```
5515 Записывает в count значение count_
5516 Возвращает std::move( *this )
```

<a id="sym-1955377"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::setSubdivisionLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5519 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapUsageEXT & VULKAN_HPP_NAMESPACE::MicromapUsageEXT::setSubdivisionLevel(uint32_t subdivisionLevel_)
```

Границы Ctags · строки 5519–5523

```
5521 Записывает в subdivisionLevel значение subdivisionLevel_
5522 Возвращает *this
```

<a id="sym-1955378"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::setSubdivisionLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5525 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapUsageEXT && VULKAN_HPP_NAMESPACE::MicromapUsageEXT::setSubdivisionLevel(uint32_t subdivisionLevel_)
```

Границы Ctags · строки 5525–5529

```
5527 Записывает в subdivisionLevel значение subdivisionLevel_
5528 Возвращает std::move( *this )
```

<a id="sym-1955379"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5531 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapUsageEXT & VULKAN_HPP_NAMESPACE::MicromapUsageEXT::setFormat(uint32_t format_)
```

Границы Ctags · строки 5531–5535

```
5533 Записывает в format значение format_
5534 Возвращает *this
```

<a id="sym-1955380"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5537 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapUsageEXT && VULKAN_HPP_NAMESPACE::MicromapUsageEXT::setFormat(uint32_t format_)
```

Границы Ctags · строки 5537–5541

```
5539 Записывает в format значение format_
5540 Возвращает std::move( *this )
```

<a id="sym-1955381"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator VkMicromapUsageEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5544 · function

```
VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator VkMicromapUsageEXT const&() const
```

Границы Ctags · строки 5544–5547

```
5546 Возвращает *reinterpret_cast<const VkMicromapUsageEXT *>( this )
```

<a id="sym-1955382"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator VkMicromapUsageEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5549 · function

```
VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator VkMicromapUsageEXT&()
```

Границы Ctags · строки 5549–5552

```
5551 Возвращает *reinterpret_cast<VkMicromapUsageEXT *>( this )
```

<a id="sym-1955383"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator VkMicromapUsageEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5554 · function

```
VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator VkMicromapUsageEXT const*() const
```

Границы Ctags · строки 5554–5557

```
5556 Возвращает reinterpret_cast<const VkMicromapUsageEXT *>( this )
```

<a id="sym-1955384"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator VkMicromapUsageEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5559 · function

```
VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator VkMicromapUsageEXT*()
```

Границы Ctags · строки 5559–5562

```
5561 Возвращает reinterpret_cast<VkMicromapUsageEXT *>( this )
```

<a id="sym-1955385"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5565 · function

```
std::tuple<uint32_t const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::MicromapUsageEXT::reflect() const
```

Возвращает результат std::tie с аргументами  count, subdivisionLevel, format . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 5565–5568

```
5567 Возвращает std::tie( count, subdivisionLevel, format )
```

<a id="sym-1955386"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5572 · prototype

```
auto VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator <=>(MicromapUsageEXT const &) const
```

Явное объявление · строки 5572–5572

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955387"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5574 · function

```
bool VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator ==(MicromapUsageEXT const & rhs) const
```

AST · строки 5574–5581

```
5576 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
5577   Возвращает this->reflect() == rhs.reflect()
5578   Ветка препроцессора — # else
5579     Возвращает ( count == rhs.count ) && ( subdivisionLevel == rhs.subdivisionLevel ) && ( format == rhs.format )
```

<a id="sym-1955388"></a>

## VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5583 · function

```
bool VULKAN_HPP_NAMESPACE::MicromapUsageEXT::operator !=(MicromapUsageEXT const & rhs) const
```

AST · строки 5583–5586

```
5585 Возвращает !operator==( rhs )
```

<a id="sym-1955389"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::AccelerationStructureTrianglesDisplacementMicromapNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5614 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::AccelerationStructureTrianglesDisplacementMicromapNV(Format displacementBiasAndScaleFormat_=Format::eUndefined,Format displacementVectorFormat_=Format::eUndefined,DeviceOrHostAddressConstKHR displacementBiasAndScaleBuffer_={},DeviceSize displacementBiasAndScaleStride_={},DeviceOrHostAddressConstKHR displacementVectorBuffer_={},DeviceSize displacementVectorStride_={},DeviceOrHostAddressConstKHR displacedMicromapPrimitiveFlags_={},DeviceSize displacedMicromapPrimitiveFlagsStride_={},IndexType indexType_=IndexType::eUint16,DeviceOrHostAddressConstKHR indexBuffer_={},DeviceSize indexStride_={},uint32_t baseTriangle_={},uint32_t usageCountsCount_={},const MicromapUsageEXT * pUsageCounts_={},const MicromapUsageEXT * const * ppUsageCounts_={},MicromapEXT micromap_={},void * pNext_=nullptr)
```

Границы Ctags · строки 5614–5649

```
5648 Пустое тело функции.
```

<a id="sym-1955390"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::AccelerationStructureTrianglesDisplacementMicromapNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5652 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::AccelerationStructureTrianglesDisplacementMicromapNV(AccelerationStructureTrianglesDisplacementMicromapNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955391"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::AccelerationStructureTrianglesDisplacementMicromapNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5654 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::AccelerationStructureTrianglesDisplacementMicromapNV(VkAccelerationStructureTrianglesDisplacementMicromapNV const & rhs)
```

AST · строки 5654–5657

```
5655 Инициализирует — : AccelerationStructureTrianglesDisplacementMicromapNV( *reinterpret_cast<AccelerationStructureTrianglesDisplacementMicromapNV const *>( &rhs ) )
5656 Пустое тело функции.
```

<a id="sym-1955392"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::AccelerationStructureTrianglesDisplacementMicromapNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5660 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::AccelerationStructureTrianglesDisplacementMicromapNV(Format displacementBiasAndScaleFormat_,Format displacementVectorFormat_,DeviceOrHostAddressConstKHR displacementBiasAndScaleBuffer_,DeviceSize displacementBiasAndScaleStride_,DeviceOrHostAddressConstKHR displacementVectorBuffer_,DeviceSize displacementVectorStride_,DeviceOrHostAddressConstKHR displacedMicromapPrimitiveFlags_,DeviceSize displacedMicromapPrimitiveFlagsStride_,IndexType indexType_,DeviceOrHostAddressConstKHR indexBuffer_,DeviceSize indexStride_,uint32_t baseTriangle_,ArrayProxyNoTemporaries<const MicromapUsageEXT> const & usageCounts_,ArrayProxyNoTemporaries<const MicromapUsageEXT * const> const & pUsageCounts_={},MicromapEXT micromap_={},void * pNext_=nullptr)
```

AST · строки 5660–5704

```
5676 Инициализирует — : pNext( pNext_ ) , displacementBiasAndScaleFormat( displacementBiasAndScaleFormat_ ) , displacementVectorFormat( displacementVectorFormat_ ) , displacementBiasAndScaleBuffer( displacementBiasAndScaleBuffer_ ) , displacementBiasAndScaleStride( displacementBiasAndScaleStride_ ) , displacementVectorBuffer( displacementVectorBuffer_ ) , displacementVectorStride( displacementVectorStride_ ) , displacedMicromapPrimitiveFlags( displacedMicromapPrimitiveFlags_ ) , displacedMicromapPrimitiveFlagsStride( displacedMicromapPrimitiveFlagsStride_ ) , indexType( indexType_ ) , indexBuffer( indexBuffer_ ) , indexStride( indexStride_ ) , baseTriangle( baseTriangle_ ) , usageCountsCount( static_cast<uint32_t>( usageCounts_.size() ) ) , pUsageCounts( usageCounts_.data() ) , ppUsageCounts( pUsageCounts_.data() ) , micromap( micromap_ )
5694 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
5695   Вызывает VULKAN_HPP_ASSERT( usageCounts_.empty() || pUsageCounts_.empty() || ( usageCounts_.size() == pUsageCounts_.size() ) )
5696   Ветка препроцессора — # else
5697     Если ( !usageCounts_.empty() && !pUsageCounts_.empty() && ( usageCounts_.size() != pUsageCounts_.size() ) )
5699       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::AccelerationStructureTrianglesDisplacementMicromapNV::AccelerationStructureTrianglesDisplacementMicromapNV: !usageCounts_.empty() && !pUsageCounts_.empty() && ( usageCounts_.size() != pUsageCounts_.size() )" );
```

<a id="sym-1955393"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5708 · prototype

```
AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::operator =(AccelerationStructureTrianglesDisplacementMicromapNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955394"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5711 · function

```
AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::operator =(VkAccelerationStructureTrianglesDisplacementMicromapNV const & rhs)
```

Границы Ctags · строки 5711–5715

```
5713 Записывает в *this значение *reinterpret_cast<AccelerationStructureTrianglesDisplacementMicromapNV const *>( &rhs )
5714 Возвращает *this
```

<a id="sym-1955395"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5718 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setPNext(void * pNext_)
```

Границы Ctags · строки 5718–5722

```
5720 Записывает в pNext значение pNext_
5721 Возвращает *this
```

<a id="sym-1955396"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5724 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setPNext(void * pNext_)
```

Границы Ctags · строки 5724–5728

```
5726 Записывает в pNext значение pNext_
5727 Возвращает std::move( *this )
```

<a id="sym-1955397"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementBiasAndScaleFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5730 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementBiasAndScaleFormat(Format displacementBiasAndScaleFormat_)
```

Границы Ctags · строки 5730–5735

```
5733 Записывает в displacementBiasAndScaleFormat значение displacementBiasAndScaleFormat_
5734 Возвращает *this
```

<a id="sym-1955398"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementBiasAndScaleFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5738 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementBiasAndScaleFormat(Format displacementBiasAndScaleFormat_)
```

AST · строки 5738–5743

```
5741 Записывает в displacementBiasAndScaleFormat значение displacementBiasAndScaleFormat_
5742 Возвращает std::move( *this )
```

<a id="sym-1955399"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementVectorFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5745 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementVectorFormat(Format displacementVectorFormat_)
```

Границы Ctags · строки 5745–5750

```
5748 Записывает в displacementVectorFormat значение displacementVectorFormat_
5749 Возвращает *this
```

<a id="sym-1955400"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementVectorFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5752 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementVectorFormat(Format displacementVectorFormat_)
```

Границы Ctags · строки 5752–5757

```
5755 Записывает в displacementVectorFormat значение displacementVectorFormat_
5756 Возвращает std::move( *this )
```

<a id="sym-1955401"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementBiasAndScaleBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5760 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementBiasAndScaleBuffer(DeviceOrHostAddressConstKHR const & displacementBiasAndScaleBuffer_)
```

AST · строки 5760–5765

```
5763 Записывает в displacementBiasAndScaleBuffer значение displacementBiasAndScaleBuffer_
5764 Возвращает *this
```

<a id="sym-1955402"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementBiasAndScaleBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5768 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementBiasAndScaleBuffer(DeviceOrHostAddressConstKHR const & displacementBiasAndScaleBuffer_)
```

AST · строки 5768–5773

```
5771 Записывает в displacementBiasAndScaleBuffer значение displacementBiasAndScaleBuffer_
5772 Возвращает std::move( *this )
```

<a id="sym-1955403"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementBiasAndScaleStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5776 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementBiasAndScaleStride(DeviceSize displacementBiasAndScaleStride_)
```

AST · строки 5776–5781

```
5779 Записывает в displacementBiasAndScaleStride значение displacementBiasAndScaleStride_
5780 Возвращает *this
```

<a id="sym-1955404"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementBiasAndScaleStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5784 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementBiasAndScaleStride(DeviceSize displacementBiasAndScaleStride_)
```

AST · строки 5784–5789

```
5787 Записывает в displacementBiasAndScaleStride значение displacementBiasAndScaleStride_
5788 Возвращает std::move( *this )
```

<a id="sym-1955405"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementVectorBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5792 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementVectorBuffer(DeviceOrHostAddressConstKHR const & displacementVectorBuffer_)
```

AST · строки 5792–5797

```
5795 Записывает в displacementVectorBuffer значение displacementVectorBuffer_
5796 Возвращает *this
```

<a id="sym-1955406"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementVectorBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5800 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementVectorBuffer(DeviceOrHostAddressConstKHR const & displacementVectorBuffer_)
```

AST · строки 5800–5805

```
5803 Записывает в displacementVectorBuffer значение displacementVectorBuffer_
5804 Возвращает std::move( *this )
```

<a id="sym-1955407"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementVectorStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5807 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementVectorStride(DeviceSize displacementVectorStride_)
```

Границы Ctags · строки 5807–5812

```
5810 Записывает в displacementVectorStride значение displacementVectorStride_
5811 Возвращает *this
```

<a id="sym-1955408"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementVectorStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5814 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacementVectorStride(DeviceSize displacementVectorStride_)
```

Границы Ctags · строки 5814–5819

```
5817 Записывает в displacementVectorStride значение displacementVectorStride_
5818 Возвращает std::move( *this )
```

<a id="sym-1955409"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacedMicromapPrimitiveFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5822 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacedMicromapPrimitiveFlags(DeviceOrHostAddressConstKHR const & displacedMicromapPrimitiveFlags_)
```

AST · строки 5822–5827

```
5825 Записывает в displacedMicromapPrimitiveFlags значение displacedMicromapPrimitiveFlags_
5826 Возвращает *this
```

<a id="sym-1955410"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacedMicromapPrimitiveFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5830 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacedMicromapPrimitiveFlags(DeviceOrHostAddressConstKHR const & displacedMicromapPrimitiveFlags_)
```

AST · строки 5830–5835

```
5833 Записывает в displacedMicromapPrimitiveFlags значение displacedMicromapPrimitiveFlags_
5834 Возвращает std::move( *this )
```

<a id="sym-1955411"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacedMicromapPrimitiveFlagsStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5838 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacedMicromapPrimitiveFlagsStride(DeviceSize displacedMicromapPrimitiveFlagsStride_)
```

AST · строки 5838–5843

```
5841 Записывает в displacedMicromapPrimitiveFlagsStride значение displacedMicromapPrimitiveFlagsStride_
5842 Возвращает *this
```

<a id="sym-1955412"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacedMicromapPrimitiveFlagsStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5846 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setDisplacedMicromapPrimitiveFlagsStride(DeviceSize displacedMicromapPrimitiveFlagsStride_)
```

AST · строки 5846–5851

```
5849 Записывает в displacedMicromapPrimitiveFlagsStride значение displacedMicromapPrimitiveFlagsStride_
5850 Возвращает std::move( *this )
```

<a id="sym-1955413"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5853 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setIndexType(IndexType indexType_)
```

Границы Ctags · строки 5853–5857

```
5855 Записывает в indexType значение indexType_
5856 Возвращает *this
```

<a id="sym-1955414"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5859 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setIndexType(IndexType indexType_)
```

Границы Ctags · строки 5859–5863

```
5861 Записывает в indexType значение indexType_
5862 Возвращает std::move( *this )
```

<a id="sym-1955415"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5865 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setIndexBuffer(DeviceOrHostAddressConstKHR const & indexBuffer_)
```

Границы Ctags · строки 5865–5870

```
5868 Записывает в indexBuffer значение indexBuffer_
5869 Возвращает *this
```

<a id="sym-1955416"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5872 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setIndexBuffer(DeviceOrHostAddressConstKHR const & indexBuffer_)
```

Границы Ctags · строки 5872–5877

```
5875 Записывает в indexBuffer значение indexBuffer_
5876 Возвращает std::move( *this )
```

<a id="sym-1955417"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setIndexStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5879 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setIndexStride(DeviceSize indexStride_)
```

Границы Ctags · строки 5879–5883

```
5881 Записывает в indexStride значение indexStride_
5882 Возвращает *this
```

<a id="sym-1955418"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setIndexStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5885 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setIndexStride(DeviceSize indexStride_)
```

Границы Ctags · строки 5885–5889

```
5887 Записывает в indexStride значение indexStride_
5888 Возвращает std::move( *this )
```

<a id="sym-1955419"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setBaseTriangle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5891 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setBaseTriangle(uint32_t baseTriangle_)
```

Границы Ctags · строки 5891–5895

```
5893 Записывает в baseTriangle значение baseTriangle_
5894 Возвращает *this
```

<a id="sym-1955420"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setBaseTriangle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5897 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setBaseTriangle(uint32_t baseTriangle_)
```

Границы Ctags · строки 5897–5901

```
5899 Записывает в baseTriangle значение baseTriangle_
5900 Возвращает std::move( *this )
```

<a id="sym-1955421"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setUsageCountsCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5903 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setUsageCountsCount(uint32_t usageCountsCount_)
```

Границы Ctags · строки 5903–5907

```
5905 Записывает в usageCountsCount значение usageCountsCount_
5906 Возвращает *this
```

<a id="sym-1955422"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setUsageCountsCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5909 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setUsageCountsCount(uint32_t usageCountsCount_)
```

Границы Ctags · строки 5909–5913

```
5911 Записывает в usageCountsCount значение usageCountsCount_
5912 Возвращает std::move( *this )
```

<a id="sym-1955423"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setPUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5915 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setPUsageCounts(const MicromapUsageEXT * pUsageCounts_)
```

Границы Ctags · строки 5915–5920

```
5918 Записывает в pUsageCounts значение pUsageCounts_
5919 Возвращает *this
```

<a id="sym-1955424"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setPUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5922 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setPUsageCounts(const MicromapUsageEXT * pUsageCounts_)
```

Границы Ctags · строки 5922–5927

```
5925 Записывает в pUsageCounts значение pUsageCounts_
5926 Возвращает std::move( *this )
```

<a id="sym-1955425"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5931 · function

```
AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setUsageCounts(ArrayProxyNoTemporaries<const MicromapUsageEXT> const & usageCounts_)
```

AST · строки 5931–5936

```
5933 Записывает в usageCountsCount значение static_cast<uint32_t>( usageCounts_.size() )
5934 Записывает в pUsageCounts значение usageCounts_.data()
5935 Возвращает *this
```

<a id="sym-1955426"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setPpUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5939 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setPpUsageCounts(const MicromapUsageEXT * const * ppUsageCounts_)
```

Границы Ctags · строки 5939–5944

```
5942 Записывает в ppUsageCounts значение ppUsageCounts_
5943 Возвращает *this
```

<a id="sym-1955427"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setPpUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5946 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setPpUsageCounts(const MicromapUsageEXT * const * ppUsageCounts_)
```

Границы Ctags · строки 5946–5951

```
5949 Записывает в ppUsageCounts значение ppUsageCounts_
5950 Возвращает std::move( *this )
```

<a id="sym-1955428"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setPUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5955 · function

```
AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setPUsageCounts(ArrayProxyNoTemporaries<const MicromapUsageEXT * const> const & pUsageCounts_)
```

AST · строки 5955–5960

```
5957 Записывает в usageCountsCount значение static_cast<uint32_t>( pUsageCounts_.size() )
5958 Записывает в ppUsageCounts значение pUsageCounts_.data()
5959 Возвращает *this
```

<a id="sym-1955429"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setMicromap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5963 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setMicromap(MicromapEXT micromap_)
```

Границы Ctags · строки 5963–5967

```
5965 Записывает в micromap значение micromap_
5966 Возвращает *this
```

<a id="sym-1955430"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setMicromap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5969 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesDisplacementMicromapNV && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::setMicromap(MicromapEXT micromap_)
```

Границы Ctags · строки 5969–5973

```
5971 Записывает в micromap значение micromap_
5972 Возвращает std::move( *this )
```

<a id="sym-1955431"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::operator VkAccelerationStructureTrianglesDisplacementMicromapNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5976 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::operator VkAccelerationStructureTrianglesDisplacementMicromapNV const&() const
```

Границы Ctags · строки 5976–5979

```
5978 Возвращает *reinterpret_cast<const VkAccelerationStructureTrianglesDisplacementMicromapNV *>( this )
```

<a id="sym-1955432"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::operator VkAccelerationStructureTrianglesDisplacementMicromapNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5981 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::operator VkAccelerationStructureTrianglesDisplacementMicromapNV&()
```

Границы Ctags · строки 5981–5984

```
5983 Возвращает *reinterpret_cast<VkAccelerationStructureTrianglesDisplacementMicromapNV *>( this )
```

<a id="sym-1955433"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::operator VkAccelerationStructureTrianglesDisplacementMicromapNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5986 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::operator VkAccelerationStructureTrianglesDisplacementMicromapNV const*() const
```

Границы Ctags · строки 5986–5989

```
5988 Возвращает reinterpret_cast<const VkAccelerationStructureTrianglesDisplacementMicromapNV *>( this )
```

<a id="sym-1955434"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::operator VkAccelerationStructureTrianglesDisplacementMicromapNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 5991 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::operator VkAccelerationStructureTrianglesDisplacementMicromapNV*()
```

Границы Ctags · строки 5991–5994

```
5993 Возвращает reinterpret_cast<VkAccelerationStructureTrianglesDisplacementMicromapNV *>( this )
```

<a id="sym-1955435"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6015 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesDisplacementMicromapNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, displacementBiasAndScaleFormat, displacementVectorFormat, displacementBiasAndScaleBuffer, displacementBiasAndScaleStride, displacementVectorBuffer, displacementVectorStride, displacedMicromapPrimitiveFlags, displacedMicromapPrimitiveFlagsStride, indexType, indexBuffer, indexStride, baseTriangle, usageCountsCount, pUsageCounts, ppUsageCounts, micromap . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6015–6035

```
6017 Возвращает std::tie( sType, pNext, displacementBiasAndScaleFormat, displacementVectorFormat, displacementBiasAndScaleBuffer, displacementBiasAndScaleStride, displacementVectorBuffer, displacementVectorStride, displacedMicromapPrimitiveFlags, displacedMicromapPrimitiveFlagsStride, indexType, indexBuffer, indexStride, baseTriangle, usageCountsCount, pUsageCounts, ppUsageCounts, micromap )
```

<a id="sym-1955436"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::AccelerationStructureTrianglesOpacityMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6084 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::AccelerationStructureTrianglesOpacityMicromapEXT(IndexType indexType_=IndexType::eUint16,DeviceOrHostAddressConstKHR indexBuffer_={},DeviceSize indexStride_={},uint32_t baseTriangle_={},uint32_t usageCountsCount_={},const MicromapUsageEXT * pUsageCounts_={},const MicromapUsageEXT * const * ppUsageCounts_={},MicromapEXT micromap_={},void * pNext_=nullptr)
```

Границы Ctags · строки 6084–6103

```
6102 Пустое тело функции.
```

<a id="sym-1955437"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::AccelerationStructureTrianglesOpacityMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6106 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::AccelerationStructureTrianglesOpacityMicromapEXT(AccelerationStructureTrianglesOpacityMicromapEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955438"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::AccelerationStructureTrianglesOpacityMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6108 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::AccelerationStructureTrianglesOpacityMicromapEXT(VkAccelerationStructureTrianglesOpacityMicromapEXT const & rhs)
```

AST · строки 6108–6111

```
6109 Инициализирует — : AccelerationStructureTrianglesOpacityMicromapEXT( *reinterpret_cast<AccelerationStructureTrianglesOpacityMicromapEXT const *>( &rhs ) )
6110 Пустое тело функции.
```

<a id="sym-1955439"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::AccelerationStructureTrianglesOpacityMicromapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6114 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::AccelerationStructureTrianglesOpacityMicromapEXT(IndexType indexType_,DeviceOrHostAddressConstKHR indexBuffer_,DeviceSize indexStride_,uint32_t baseTriangle_,ArrayProxyNoTemporaries<const MicromapUsageEXT> const & usageCounts_,ArrayProxyNoTemporaries<const MicromapUsageEXT * const> const & pUsageCounts_={},MicromapEXT micromap_={},void * pNext_=nullptr)
```

AST · строки 6114–6142

```
6122 Инициализирует — : pNext( pNext_ ) , indexType( indexType_ ) , indexBuffer( indexBuffer_ ) , indexStride( indexStride_ ) , baseTriangle( baseTriangle_ ) , usageCountsCount( static_cast<uint32_t>( !usageCounts_.empty() ? usageCounts_.size() : pUsageCounts_.size() ) ) , pUsageCounts( usageCounts_.data() ) , ppUsageCounts( pUsageCounts_.data() ) , micromap( micromap_ )
6132 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
6133   Вызывает VULKAN_HPP_ASSERT( ( !usageCounts_.empty() + !pUsageCounts_.empty() ) <= 1 )
6134   Ветка препроцессора — # else
6135     Если ( 1 < ( !usageCounts_.empty() + !pUsageCounts_.empty() ) )
6137       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::AccelerationStructureTrianglesOpacityMicromapEXT::AccelerationStructureTrianglesOpacityMicromapEXT: 1 < ( !usageCounts_.empty() + !pUsageCounts_.empty() )" );
```

<a id="sym-1955440"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6145 · prototype

```
AccelerationStructureTrianglesOpacityMicromapEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::operator =(AccelerationStructureTrianglesOpacityMicromapEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955441"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6148 · function

```
AccelerationStructureTrianglesOpacityMicromapEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::operator =(VkAccelerationStructureTrianglesOpacityMicromapEXT const & rhs)
```

Границы Ctags · строки 6148–6152

```
6150 Записывает в *this значение *reinterpret_cast<AccelerationStructureTrianglesOpacityMicromapEXT const *>( &rhs )
6151 Возвращает *this
```

<a id="sym-1955442"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6155 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 6155–6159

```
6157 Записывает в pNext значение pNext_
6158 Возвращает *this
```

<a id="sym-1955443"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6161 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 6161–6165

```
6163 Записывает в pNext значение pNext_
6164 Возвращает std::move( *this )
```

<a id="sym-1955444"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6167 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setIndexType(IndexType indexType_)
```

Границы Ctags · строки 6167–6171

```
6169 Записывает в indexType значение indexType_
6170 Возвращает *this
```

<a id="sym-1955445"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6173 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setIndexType(IndexType indexType_)
```

Границы Ctags · строки 6173–6177

```
6175 Записывает в indexType значение indexType_
6176 Возвращает std::move( *this )
```

<a id="sym-1955446"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6179 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setIndexBuffer(DeviceOrHostAddressConstKHR const & indexBuffer_)
```

Границы Ctags · строки 6179–6184

```
6182 Записывает в indexBuffer значение indexBuffer_
6183 Возвращает *this
```

<a id="sym-1955447"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6186 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setIndexBuffer(DeviceOrHostAddressConstKHR const & indexBuffer_)
```

Границы Ctags · строки 6186–6191

```
6189 Записывает в indexBuffer значение indexBuffer_
6190 Возвращает std::move( *this )
```

<a id="sym-1955448"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setIndexStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6193 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setIndexStride(DeviceSize indexStride_)
```

Границы Ctags · строки 6193–6197

```
6195 Записывает в indexStride значение indexStride_
6196 Возвращает *this
```

<a id="sym-1955449"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setIndexStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6199 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setIndexStride(DeviceSize indexStride_)
```

Границы Ctags · строки 6199–6203

```
6201 Записывает в indexStride значение indexStride_
6202 Возвращает std::move( *this )
```

<a id="sym-1955450"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setBaseTriangle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6205 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setBaseTriangle(uint32_t baseTriangle_)
```

Границы Ctags · строки 6205–6209

```
6207 Записывает в baseTriangle значение baseTriangle_
6208 Возвращает *this
```

<a id="sym-1955451"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setBaseTriangle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6211 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setBaseTriangle(uint32_t baseTriangle_)
```

Границы Ctags · строки 6211–6215

```
6213 Записывает в baseTriangle значение baseTriangle_
6214 Возвращает std::move( *this )
```

<a id="sym-1955452"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setUsageCountsCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6217 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setUsageCountsCount(uint32_t usageCountsCount_)
```

Границы Ctags · строки 6217–6221

```
6219 Записывает в usageCountsCount значение usageCountsCount_
6220 Возвращает *this
```

<a id="sym-1955453"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setUsageCountsCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6223 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setUsageCountsCount(uint32_t usageCountsCount_)
```

Границы Ctags · строки 6223–6227

```
6225 Записывает в usageCountsCount значение usageCountsCount_
6226 Возвращает std::move( *this )
```

<a id="sym-1955454"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setPUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6229 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setPUsageCounts(const MicromapUsageEXT * pUsageCounts_)
```

Границы Ctags · строки 6229–6233

```
6231 Записывает в pUsageCounts значение pUsageCounts_
6232 Возвращает *this
```

<a id="sym-1955455"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setPUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6235 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setPUsageCounts(const MicromapUsageEXT * pUsageCounts_)
```

Границы Ctags · строки 6235–6239

```
6237 Записывает в pUsageCounts значение pUsageCounts_
6238 Возвращает std::move( *this )
```

<a id="sym-1955456"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6243 · function

```
AccelerationStructureTrianglesOpacityMicromapEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setUsageCounts(ArrayProxyNoTemporaries<const MicromapUsageEXT> const & usageCounts_)
```

AST · строки 6243–6248

```
6245 Записывает в usageCountsCount значение static_cast<uint32_t>( usageCounts_.size() )
6246 Записывает в pUsageCounts значение usageCounts_.data()
6247 Возвращает *this
```

<a id="sym-1955457"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setPpUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6251 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setPpUsageCounts(const MicromapUsageEXT * const * ppUsageCounts_)
```

Границы Ctags · строки 6251–6256

```
6254 Записывает в ppUsageCounts значение ppUsageCounts_
6255 Возвращает *this
```

<a id="sym-1955458"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setPpUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6258 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setPpUsageCounts(const MicromapUsageEXT * const * ppUsageCounts_)
```

Границы Ctags · строки 6258–6263

```
6261 Записывает в ppUsageCounts значение ppUsageCounts_
6262 Возвращает std::move( *this )
```

<a id="sym-1955459"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setPUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6267 · function

```
AccelerationStructureTrianglesOpacityMicromapEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setPUsageCounts(ArrayProxyNoTemporaries<const MicromapUsageEXT * const> const & pUsageCounts_)
```

AST · строки 6267–6272

```
6269 Записывает в usageCountsCount значение static_cast<uint32_t>( pUsageCounts_.size() )
6270 Записывает в ppUsageCounts значение pUsageCounts_.data()
6271 Возвращает *this
```

<a id="sym-1955460"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setMicromap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6275 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT & VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setMicromap(MicromapEXT micromap_)
```

Границы Ctags · строки 6275–6279

```
6277 Записывает в micromap значение micromap_
6278 Возвращает *this
```

<a id="sym-1955461"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setMicromap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6281 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureTrianglesOpacityMicromapEXT && VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::setMicromap(MicromapEXT micromap_)
```

Границы Ctags · строки 6281–6285

```
6283 Записывает в micromap значение micromap_
6284 Возвращает std::move( *this )
```

<a id="sym-1955462"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::operator VkAccelerationStructureTrianglesOpacityMicromapEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6288 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::operator VkAccelerationStructureTrianglesOpacityMicromapEXT const&() const
```

Границы Ctags · строки 6288–6291

```
6290 Возвращает *reinterpret_cast<const VkAccelerationStructureTrianglesOpacityMicromapEXT *>( this )
```

<a id="sym-1955463"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::operator VkAccelerationStructureTrianglesOpacityMicromapEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6293 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::operator VkAccelerationStructureTrianglesOpacityMicromapEXT&()
```

Границы Ctags · строки 6293–6296

```
6295 Возвращает *reinterpret_cast<VkAccelerationStructureTrianglesOpacityMicromapEXT *>( this )
```

<a id="sym-1955464"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::operator VkAccelerationStructureTrianglesOpacityMicromapEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6298 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::operator VkAccelerationStructureTrianglesOpacityMicromapEXT const*() const
```

Границы Ctags · строки 6298–6301

```
6300 Возвращает reinterpret_cast<const VkAccelerationStructureTrianglesOpacityMicromapEXT *>( this )
```

<a id="sym-1955465"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::operator VkAccelerationStructureTrianglesOpacityMicromapEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6303 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::operator VkAccelerationStructureTrianglesOpacityMicromapEXT*()
```

Границы Ctags · строки 6303–6306

```
6305 Возвращает reinterpret_cast<VkAccelerationStructureTrianglesOpacityMicromapEXT *>( this )
```

<a id="sym-1955466"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6319 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureTrianglesOpacityMicromapEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, indexType, indexBuffer, indexStride, baseTriangle, usageCountsCount, pUsageCounts, ppUsageCounts, micromap . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6319–6322

```
6321 Возвращает std::tie( sType, pNext, indexType, indexBuffer, indexStride, baseTriangle, usageCountsCount, pUsageCounts, ppUsageCounts, micromap )
```

<a id="sym-1955467"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::AccelerationStructureVersionInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6362 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::AccelerationStructureVersionInfoKHR(const uint8_t * pVersionData_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 6362–6366

```
6365 Пустое тело функции.
```

<a id="sym-1955468"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::AccelerationStructureVersionInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6368 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::AccelerationStructureVersionInfoKHR(AccelerationStructureVersionInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955469"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::AccelerationStructureVersionInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6370 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::AccelerationStructureVersionInfoKHR(VkAccelerationStructureVersionInfoKHR const & rhs)
```

AST · строки 6370–6373

```
6371 Инициализирует — : AccelerationStructureVersionInfoKHR( *reinterpret_cast<AccelerationStructureVersionInfoKHR const *>( &rhs ) )
6372 Пустое тело функции.
```

<a id="sym-1955470"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6375 · prototype

```
AccelerationStructureVersionInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator =(AccelerationStructureVersionInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955471"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6378 · function

```
AccelerationStructureVersionInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator =(VkAccelerationStructureVersionInfoKHR const & rhs)
```

Границы Ctags · строки 6378–6382

```
6380 Записывает в *this значение *reinterpret_cast<AccelerationStructureVersionInfoKHR const *>( &rhs )
6381 Возвращает *this
```

<a id="sym-1955472"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6385 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureVersionInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 6385–6389

```
6387 Записывает в pNext значение pNext_
6388 Возвращает *this
```

<a id="sym-1955473"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6391 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureVersionInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 6391–6395

```
6393 Записывает в pNext значение pNext_
6394 Возвращает std::move( *this )
```

<a id="sym-1955474"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::setPVersionData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6397 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureVersionInfoKHR & VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::setPVersionData(const uint8_t * pVersionData_)
```

Границы Ctags · строки 6397–6401

```
6399 Записывает в pVersionData значение pVersionData_
6400 Возвращает *this
```

<a id="sym-1955475"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::setPVersionData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6403 · function

```
VULKAN_HPP_CONSTEXPR_14 AccelerationStructureVersionInfoKHR && VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::setPVersionData(const uint8_t * pVersionData_)
```

Границы Ctags · строки 6403–6407

```
6405 Записывает в pVersionData значение pVersionData_
6406 Возвращает std::move( *this )
```

<a id="sym-1955476"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator VkAccelerationStructureVersionInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6410 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator VkAccelerationStructureVersionInfoKHR const&() const
```

Границы Ctags · строки 6410–6413

```
6412 Возвращает *reinterpret_cast<const VkAccelerationStructureVersionInfoKHR *>( this )
```

<a id="sym-1955477"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator VkAccelerationStructureVersionInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6415 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator VkAccelerationStructureVersionInfoKHR&()
```

Границы Ctags · строки 6415–6418

```
6417 Возвращает *reinterpret_cast<VkAccelerationStructureVersionInfoKHR *>( this )
```

<a id="sym-1955478"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator VkAccelerationStructureVersionInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6420 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator VkAccelerationStructureVersionInfoKHR const*() const
```

Границы Ctags · строки 6420–6423

```
6422 Возвращает reinterpret_cast<const VkAccelerationStructureVersionInfoKHR *>( this )
```

<a id="sym-1955479"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator VkAccelerationStructureVersionInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6425 · function

```
VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator VkAccelerationStructureVersionInfoKHR*()
```

Границы Ctags · строки 6425–6428

```
6427 Возвращает reinterpret_cast<VkAccelerationStructureVersionInfoKHR *>( this )
```

<a id="sym-1955480"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6431 · function

```
std::tuple<StructureType const &,const void * const &,const uint8_t * const &> VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pVersionData . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6431–6434

```
6433 Возвращает std::tie( sType, pNext, pVersionData )
```

<a id="sym-1955481"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6438 · prototype

```
auto VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator <=>(AccelerationStructureVersionInfoKHR const &) const
```

Явное объявление · строки 6438–6438

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955482"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6440 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator ==(AccelerationStructureVersionInfoKHR const & rhs) const
```

AST · строки 6440–6447

```
6442 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
6443   Возвращает this->reflect() == rhs.reflect()
6444   Ветка препроцессора — # else
6445     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pVersionData == rhs.pVersionData )
```

<a id="sym-1955483"></a>

## VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6449 · function

```
bool VULKAN_HPP_NAMESPACE::AccelerationStructureVersionInfoKHR::operator !=(AccelerationStructureVersionInfoKHR const & rhs) const
```

AST · строки 6449–6452

```
6451 Возвращает !operator==( rhs )
```

<a id="sym-1955484"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::AcquireNextImageInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6484 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::AcquireNextImageInfoKHR(SwapchainKHR swapchain_={},uint64_t timeout_={},Semaphore semaphore_={},Fence fence_={},uint32_t deviceMask_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 6484–6497

```
6496 Пустое тело функции.
```

<a id="sym-1955485"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::AcquireNextImageInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6499 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::AcquireNextImageInfoKHR(AcquireNextImageInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955486"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::AcquireNextImageInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6501 · function

```
VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::AcquireNextImageInfoKHR(VkAcquireNextImageInfoKHR const & rhs)
```

AST · строки 6501–6504

```
6502 Инициализирует — : AcquireNextImageInfoKHR( *reinterpret_cast<AcquireNextImageInfoKHR const *>( &rhs ) )
6503 Пустое тело функции.
```

<a id="sym-1955487"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6506 · prototype

```
AcquireNextImageInfoKHR & VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator =(AcquireNextImageInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955488"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6509 · function

```
AcquireNextImageInfoKHR & VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator =(VkAcquireNextImageInfoKHR const & rhs)
```

Границы Ctags · строки 6509–6513

```
6511 Записывает в *this значение *reinterpret_cast<AcquireNextImageInfoKHR const *>( &rhs )
6512 Возвращает *this
```

<a id="sym-1955489"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6516 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireNextImageInfoKHR & VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 6516–6520

```
6518 Записывает в pNext значение pNext_
6519 Возвращает *this
```

<a id="sym-1955490"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6522 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireNextImageInfoKHR && VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 6522–6526

```
6524 Записывает в pNext значение pNext_
6525 Возвращает std::move( *this )
```

<a id="sym-1955491"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setSwapchain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6528 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireNextImageInfoKHR & VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setSwapchain(SwapchainKHR swapchain_)
```

Границы Ctags · строки 6528–6532

```
6530 Записывает в swapchain значение swapchain_
6531 Возвращает *this
```

<a id="sym-1955492"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setSwapchain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6534 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireNextImageInfoKHR && VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setSwapchain(SwapchainKHR swapchain_)
```

Границы Ctags · строки 6534–6538

```
6536 Записывает в swapchain значение swapchain_
6537 Возвращает std::move( *this )
```

<a id="sym-1955493"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setTimeout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6540 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireNextImageInfoKHR & VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setTimeout(uint64_t timeout_)
```

Границы Ctags · строки 6540–6544

```
6542 Записывает в timeout значение timeout_
6543 Возвращает *this
```

<a id="sym-1955494"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setTimeout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6546 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireNextImageInfoKHR && VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setTimeout(uint64_t timeout_)
```

Границы Ctags · строки 6546–6550

```
6548 Записывает в timeout значение timeout_
6549 Возвращает std::move( *this )
```

<a id="sym-1955495"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6552 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireNextImageInfoKHR & VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 6552–6556

```
6554 Записывает в semaphore значение semaphore_
6555 Возвращает *this
```

<a id="sym-1955496"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6558 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireNextImageInfoKHR && VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 6558–6562

```
6560 Записывает в semaphore значение semaphore_
6561 Возвращает std::move( *this )
```

<a id="sym-1955497"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setFence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6564 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireNextImageInfoKHR & VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setFence(Fence fence_)
```

Границы Ctags · строки 6564–6568

```
6566 Записывает в fence значение fence_
6567 Возвращает *this
```

<a id="sym-1955498"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setFence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6570 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireNextImageInfoKHR && VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setFence(Fence fence_)
```

Границы Ctags · строки 6570–6574

```
6572 Записывает в fence значение fence_
6573 Возвращает std::move( *this )
```

<a id="sym-1955499"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setDeviceMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6576 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireNextImageInfoKHR & VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setDeviceMask(uint32_t deviceMask_)
```

Границы Ctags · строки 6576–6580

```
6578 Записывает в deviceMask значение deviceMask_
6579 Возвращает *this
```

<a id="sym-1955500"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setDeviceMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6582 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireNextImageInfoKHR && VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::setDeviceMask(uint32_t deviceMask_)
```

Границы Ctags · строки 6582–6586

```
6584 Записывает в deviceMask значение deviceMask_
6585 Возвращает std::move( *this )
```

<a id="sym-1955501"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator VkAcquireNextImageInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6589 · function

```
VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator VkAcquireNextImageInfoKHR const&() const
```

Границы Ctags · строки 6589–6592

```
6591 Возвращает *reinterpret_cast<const VkAcquireNextImageInfoKHR *>( this )
```

<a id="sym-1955502"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator VkAcquireNextImageInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6594 · function

```
VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator VkAcquireNextImageInfoKHR&()
```

Границы Ctags · строки 6594–6597

```
6596 Возвращает *reinterpret_cast<VkAcquireNextImageInfoKHR *>( this )
```

<a id="sym-1955503"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator VkAcquireNextImageInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6599 · function

```
VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator VkAcquireNextImageInfoKHR const*() const
```

Границы Ctags · строки 6599–6602

```
6601 Возвращает reinterpret_cast<const VkAcquireNextImageInfoKHR *>( this )
```

<a id="sym-1955504"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator VkAcquireNextImageInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6604 · function

```
VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator VkAcquireNextImageInfoKHR*()
```

Границы Ctags · строки 6604–6607

```
6606 Возвращает reinterpret_cast<VkAcquireNextImageInfoKHR *>( this )
```

<a id="sym-1955505"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6611 · function

```
VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, swapchain, timeout, semaphore, fence, deviceMask . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6611–6614

```
6613 Возвращает std::tie( sType, pNext, swapchain, timeout, semaphore, fence, deviceMask )
```

<a id="sym-1955506"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6618 · prototype

```
auto VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator <=>(AcquireNextImageInfoKHR const &) const
```

Явное объявление · строки 6618–6618

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955507"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6620 · function

```
bool VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator ==(AcquireNextImageInfoKHR const & rhs) const
```

AST · строки 6620–6628

```
6622 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
6623   Возвращает this->reflect() == rhs.reflect()
6624   Ветка препроцессора — # else
6625     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( swapchain == rhs.swapchain ) && ( timeout == rhs.timeout ) && ( semaphore == rhs.semaphore ) && ( fence == rhs.fence ) && ( deviceMask == rhs.deviceMask )
```

<a id="sym-1955508"></a>

## VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6630 · function

```
bool VULKAN_HPP_NAMESPACE::AcquireNextImageInfoKHR::operator !=(AcquireNextImageInfoKHR const & rhs) const
```

AST · строки 6630–6633

```
6632 Возвращает !operator==( rhs )
```

<a id="sym-1955509"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::AcquireProfilingLockInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6670 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::AcquireProfilingLockInfoKHR(AcquireProfilingLockFlagsKHR flags_={},uint64_t timeout_={},const void * pNext_=nullptr)
```

AST · строки 6670–6675

```
6671 Инициализирует — : pNext{ pNext_ } , flags{ flags_ } , timeout{ timeout_ }
6674 Пустое тело функции.
```

<a id="sym-1955510"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::AcquireProfilingLockInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6677 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::AcquireProfilingLockInfoKHR(AcquireProfilingLockInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955511"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::AcquireProfilingLockInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6679 · function

```
VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::AcquireProfilingLockInfoKHR(VkAcquireProfilingLockInfoKHR const & rhs)
```

AST · строки 6679–6682

```
6680 Инициализирует — : AcquireProfilingLockInfoKHR( *reinterpret_cast<AcquireProfilingLockInfoKHR const *>( &rhs ) )
6681 Пустое тело функции.
```

<a id="sym-1955512"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6684 · prototype

```
AcquireProfilingLockInfoKHR & VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator =(AcquireProfilingLockInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955513"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6687 · function

```
AcquireProfilingLockInfoKHR & VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator =(VkAcquireProfilingLockInfoKHR const & rhs)
```

Границы Ctags · строки 6687–6691

```
6689 Записывает в *this значение *reinterpret_cast<AcquireProfilingLockInfoKHR const *>( &rhs )
6690 Возвращает *this
```

<a id="sym-1955514"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6694 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireProfilingLockInfoKHR & VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 6694–6698

```
6696 Записывает в pNext значение pNext_
6697 Возвращает *this
```

<a id="sym-1955515"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6700 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireProfilingLockInfoKHR && VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 6700–6704

```
6702 Записывает в pNext значение pNext_
6703 Возвращает std::move( *this )
```

<a id="sym-1955516"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6706 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireProfilingLockInfoKHR & VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::setFlags(AcquireProfilingLockFlagsKHR flags_)
```

Границы Ctags · строки 6706–6710

```
6708 Записывает в flags значение flags_
6709 Возвращает *this
```

<a id="sym-1955517"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6712 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireProfilingLockInfoKHR && VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::setFlags(AcquireProfilingLockFlagsKHR flags_)
```

Границы Ctags · строки 6712–6716

```
6714 Записывает в flags значение flags_
6715 Возвращает std::move( *this )
```

<a id="sym-1955518"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::setTimeout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6718 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireProfilingLockInfoKHR & VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::setTimeout(uint64_t timeout_)
```

Границы Ctags · строки 6718–6722

```
6720 Записывает в timeout значение timeout_
6721 Возвращает *this
```

<a id="sym-1955519"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::setTimeout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6724 · function

```
VULKAN_HPP_CONSTEXPR_14 AcquireProfilingLockInfoKHR && VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::setTimeout(uint64_t timeout_)
```

Границы Ctags · строки 6724–6728

```
6726 Записывает в timeout значение timeout_
6727 Возвращает std::move( *this )
```

<a id="sym-1955520"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator VkAcquireProfilingLockInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6731 · function

```
VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator VkAcquireProfilingLockInfoKHR const&() const
```

Границы Ctags · строки 6731–6734

```
6733 Возвращает *reinterpret_cast<const VkAcquireProfilingLockInfoKHR *>( this )
```

<a id="sym-1955521"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator VkAcquireProfilingLockInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6736 · function

```
VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator VkAcquireProfilingLockInfoKHR&()
```

Границы Ctags · строки 6736–6739

```
6738 Возвращает *reinterpret_cast<VkAcquireProfilingLockInfoKHR *>( this )
```

<a id="sym-1955522"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator VkAcquireProfilingLockInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6741 · function

```
VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator VkAcquireProfilingLockInfoKHR const*() const
```

Границы Ctags · строки 6741–6744

```
6743 Возвращает reinterpret_cast<const VkAcquireProfilingLockInfoKHR *>( this )
```

<a id="sym-1955523"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator VkAcquireProfilingLockInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6746 · function

```
VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator VkAcquireProfilingLockInfoKHR*()
```

Границы Ctags · строки 6746–6749

```
6748 Возвращает reinterpret_cast<VkAcquireProfilingLockInfoKHR *>( this )
```

<a id="sym-1955524"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6752 · function

```
std::tuple<StructureType const &,const void * const &,AcquireProfilingLockFlagsKHR const &,uint64_t const &> VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, timeout . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6752–6755

```
6754 Возвращает std::tie( sType, pNext, flags, timeout )
```

<a id="sym-1955525"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6759 · prototype

```
auto VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator <=>(AcquireProfilingLockInfoKHR const &) const
```

Явное объявление · строки 6759–6759

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955526"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6761 · function

```
bool VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator ==(AcquireProfilingLockInfoKHR const & rhs) const
```

AST · строки 6761–6768

```
6763 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
6764   Возвращает this->reflect() == rhs.reflect()
6765   Ветка препроцессора — # else
6766     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( timeout == rhs.timeout )
```

<a id="sym-1955527"></a>

## VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6770 · function

```
bool VULKAN_HPP_NAMESPACE::AcquireProfilingLockInfoKHR::operator !=(AcquireProfilingLockInfoKHR const & rhs) const
```

AST · строки 6770–6773

```
6772 Возвращает !operator==( rhs )
```

<a id="sym-1955528"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::AllocationCallbacks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6820 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AllocationCallbacks::AllocationCallbacks(void * pUserData_={},PFN_AllocationFunction pfnAllocation_={},PFN_ReallocationFunction pfnReallocation_={},PFN_FreeFunction pfnFree_={},PFN_InternalAllocationNotification pfnInternalAllocation_={},PFN_InternalFreeNotification pfnInternalFree_={} )
```

Границы Ctags · строки 6820–6833

```
6832 Пустое тело функции.
```

<a id="sym-1955529"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::AllocationCallbacks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6835 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AllocationCallbacks::AllocationCallbacks(AllocationCallbacks const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955530"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::AllocationCallbacks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6837 · function

```
VULKAN_HPP_NAMESPACE::AllocationCallbacks::AllocationCallbacks(VkAllocationCallbacks const & rhs)
```

AST · строки 6837–6839

```
6837 Инициализирует — : AllocationCallbacks( *reinterpret_cast<AllocationCallbacks const *>( &rhs ) )
6838 Пустое тело функции.
```

<a id="sym-1955531"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::AllocationCallbacks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6850 · function

```
VULKAN_HPP_NAMESPACE::AllocationCallbacks::AllocationCallbacks(void * pUserData_,PFN_vkAllocationFunction pfnAllocation_,PFN_vkReallocationFunction pfnReallocation_={},PFN_vkFreeFunction pfnFree_={},PFN_vkInternalAllocationNotification pfnInternalAllocation_={},PFN_vkInternalFreeNotification pfnInternalFree_={} )
```

AST · строки 6850–6863

```
6856 Инициализирует — : AllocationCallbacks( pUserData_, reinterpret_cast<PFN_AllocationFunction>( pfnAllocation_ ), reinterpret_cast<PFN_ReallocationFunction>( pfnReallocation_ ), reinterpret_cast<PFN_FreeFunction>( pfnFree_ ), reinterpret_cast<PFN_InternalAllocationNotification>( pfnInternalAllocation_ ), reinterpret_cast<PFN_InternalFreeNotification>( pfnInternalFree_ ) )
6862 Пустое тело функции.
```

<a id="sym-1955532"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6868 · prototype

```
AllocationCallbacks & VULKAN_HPP_NAMESPACE::AllocationCallbacks::operator =(AllocationCallbacks const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955533"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6871 · function

```
AllocationCallbacks & VULKAN_HPP_NAMESPACE::AllocationCallbacks::operator =(VkAllocationCallbacks const & rhs)
```

Границы Ctags · строки 6871–6875

```
6873 Записывает в *this значение *reinterpret_cast<AllocationCallbacks const *>( &rhs )
6874 Возвращает *this
```

<a id="sym-1955534"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPUserData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6878 · function

```
VULKAN_HPP_CONSTEXPR_14 AllocationCallbacks & VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPUserData(void * pUserData_)
```

Границы Ctags · строки 6878–6882

```
6880 Записывает в pUserData значение pUserData_
6881 Возвращает *this
```

<a id="sym-1955535"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPUserData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6884 · function

```
VULKAN_HPP_CONSTEXPR_14 AllocationCallbacks && VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPUserData(void * pUserData_)
```

Границы Ctags · строки 6884–6888

```
6886 Записывает в pUserData значение pUserData_
6887 Возвращает std::move( *this )
```

<a id="sym-1955536"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnAllocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6890 · function

```
VULKAN_HPP_CONSTEXPR_14 AllocationCallbacks & VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnAllocation(PFN_AllocationFunction pfnAllocation_)
```

Границы Ctags · строки 6890–6894

```
6892 Записывает в pfnAllocation значение pfnAllocation_
6893 Возвращает *this
```

<a id="sym-1955537"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnAllocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6896 · function

```
VULKAN_HPP_CONSTEXPR_14 AllocationCallbacks && VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnAllocation(PFN_AllocationFunction pfnAllocation_)
```

Границы Ctags · строки 6896–6900

```
6898 Записывает в pfnAllocation значение pfnAllocation_
6899 Возвращает std::move( *this )
```

<a id="sym-1955538"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnReallocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6902 · function

```
VULKAN_HPP_CONSTEXPR_14 AllocationCallbacks & VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnReallocation(PFN_ReallocationFunction pfnReallocation_)
```

Границы Ctags · строки 6902–6906

```
6904 Записывает в pfnReallocation значение pfnReallocation_
6905 Возвращает *this
```

<a id="sym-1955539"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnReallocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6908 · function

```
VULKAN_HPP_CONSTEXPR_14 AllocationCallbacks && VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnReallocation(PFN_ReallocationFunction pfnReallocation_)
```

Границы Ctags · строки 6908–6912

```
6910 Записывает в pfnReallocation значение pfnReallocation_
6911 Возвращает std::move( *this )
```

<a id="sym-1955540"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnFree

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6914 · function

```
VULKAN_HPP_CONSTEXPR_14 AllocationCallbacks & VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnFree(PFN_FreeFunction pfnFree_)
```

Границы Ctags · строки 6914–6918

```
6916 Записывает в pfnFree значение pfnFree_
6917 Возвращает *this
```

<a id="sym-1955541"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnFree

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6920 · function

```
VULKAN_HPP_CONSTEXPR_14 AllocationCallbacks && VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnFree(PFN_FreeFunction pfnFree_)
```

Границы Ctags · строки 6920–6924

```
6922 Записывает в pfnFree значение pfnFree_
6923 Возвращает std::move( *this )
```

<a id="sym-1955542"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnInternalAllocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6926 · function

```
VULKAN_HPP_CONSTEXPR_14 AllocationCallbacks & VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnInternalAllocation(PFN_InternalAllocationNotification pfnInternalAllocation_)
```

Границы Ctags · строки 6926–6930

```
6928 Записывает в pfnInternalAllocation значение pfnInternalAllocation_
6929 Возвращает *this
```

<a id="sym-1955543"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnInternalAllocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6932 · function

```
VULKAN_HPP_CONSTEXPR_14 AllocationCallbacks && VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnInternalAllocation(PFN_InternalAllocationNotification pfnInternalAllocation_)
```

Границы Ctags · строки 6932–6936

```
6934 Записывает в pfnInternalAllocation значение pfnInternalAllocation_
6935 Возвращает std::move( *this )
```

<a id="sym-1955544"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnInternalFree

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6938 · function

```
VULKAN_HPP_CONSTEXPR_14 AllocationCallbacks & VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnInternalFree(PFN_InternalFreeNotification pfnInternalFree_)
```

Границы Ctags · строки 6938–6942

```
6940 Записывает в pfnInternalFree значение pfnInternalFree_
6941 Возвращает *this
```

<a id="sym-1955545"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnInternalFree

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6944 · function

```
VULKAN_HPP_CONSTEXPR_14 AllocationCallbacks && VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnInternalFree(PFN_InternalFreeNotification pfnInternalFree_)
```

Границы Ctags · строки 6944–6948

```
6946 Записывает в pfnInternalFree значение pfnInternalFree_
6947 Возвращает std::move( *this )
```

<a id="sym-1955546"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnAllocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6959 · function

```
VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnAllocation(PFN_vkAllocationFunction pfnAllocation_)
```

Границы Ctags · строки 6959–6962

```
6961 Возвращает setPfnAllocation( reinterpret_cast<PFN_AllocationFunction>( pfnAllocation_ ) )
```

<a id="sym-1955547"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnReallocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6966 · function

```
VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnReallocation(PFN_vkReallocationFunction pfnReallocation_)
```

Границы Ctags · строки 6966–6969

```
6968 Возвращает setPfnReallocation( reinterpret_cast<PFN_ReallocationFunction>( pfnReallocation_ ) )
```

<a id="sym-1955548"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnInternalAllocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6973 · function

```
VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnInternalAllocation(PFN_vkInternalAllocationNotification pfnInternalAllocation_)
```

Границы Ctags · строки 6973–6976

```
6975 Возвращает setPfnInternalAllocation( reinterpret_cast<PFN_InternalAllocationNotification>( pfnInternalAllocation_ ) )
```

<a id="sym-1955549"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnInternalFree

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6980 · function

```
VULKAN_HPP_NAMESPACE::AllocationCallbacks::setPfnInternalFree(PFN_vkInternalFreeNotification pfnInternalFree_)
```

Границы Ctags · строки 6980–6983

```
6982 Возвращает setPfnInternalFree( reinterpret_cast<PFN_InternalFreeNotification>( pfnInternalFree_ ) )
```

<a id="sym-1955550"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::operator VkAllocationCallbacks const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6989 · function

```
VULKAN_HPP_NAMESPACE::AllocationCallbacks::operator VkAllocationCallbacks const&() const
```

Границы Ctags · строки 6989–6992

```
6991 Возвращает *reinterpret_cast<const VkAllocationCallbacks *>( this )
```

<a id="sym-1955551"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::operator VkAllocationCallbacks&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6994 · function

```
VULKAN_HPP_NAMESPACE::AllocationCallbacks::operator VkAllocationCallbacks&()
```

Границы Ctags · строки 6994–6997

```
6996 Возвращает *reinterpret_cast<VkAllocationCallbacks *>( this )
```

<a id="sym-1955552"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::operator VkAllocationCallbacks const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 6999 · function

```
VULKAN_HPP_NAMESPACE::AllocationCallbacks::operator VkAllocationCallbacks const*() const
```

Границы Ctags · строки 6999–7002

```
7001 Возвращает reinterpret_cast<const VkAllocationCallbacks *>( this )
```

<a id="sym-1955553"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::operator VkAllocationCallbacks*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7004 · function

```
VULKAN_HPP_NAMESPACE::AllocationCallbacks::operator VkAllocationCallbacks*()
```

Границы Ctags · строки 7004–7007

```
7006 Возвращает reinterpret_cast<VkAllocationCallbacks *>( this )
```

<a id="sym-1955554"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7016 · function

```
std::tuple<void * const &,PFN_AllocationFunction const &,PFN_ReallocationFunction const &,PFN_FreeFunction const &,PFN_InternalAllocationNotification const &,PFN_InternalFreeNotification const &> VULKAN_HPP_NAMESPACE::AllocationCallbacks::reflect() const
```

Возвращает результат std::tie с аргументами  pUserData, pfnAllocation, pfnReallocation, pfnFree, pfnInternalAllocation, pfnInternalFree . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7016–7019

```
7018 Возвращает std::tie( pUserData, pfnAllocation, pfnReallocation, pfnFree, pfnInternalAllocation, pfnInternalFree )
```

<a id="sym-1955555"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7022 · function

```
bool VULKAN_HPP_NAMESPACE::AllocationCallbacks::operator ==(AllocationCallbacks const & rhs) const
```

AST · строки 7022–7030

```
7024 Ветка препроцессора — #if defined( VULKAN_HPP_USE_REFLECT )
7025   Возвращает this->reflect() == rhs.reflect()
7026   Ветка препроцессора — #else
7027     Возвращает ( pUserData == rhs.pUserData ) && ( pfnAllocation == rhs.pfnAllocation ) && ( pfnReallocation == rhs.pfnReallocation ) && ( pfnFree == rhs.pfnFree ) && ( pfnInternalAllocation == rhs.pfnInternalAllocation ) && ( pfnInternalFree == rhs.pfnInternalFree )
```

<a id="sym-1955556"></a>

## VULKAN_HPP_NAMESPACE::AllocationCallbacks::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7032 · function

```
bool VULKAN_HPP_NAMESPACE::AllocationCallbacks::operator !=(AllocationCallbacks const & rhs) const
```

AST · строки 7032–7035

```
7034 Возвращает !operator==( rhs )
```

<a id="sym-1955557"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::AmigoProfilingSubmitInfoSEC

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7064 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::AmigoProfilingSubmitInfoSEC(uint64_t firstDrawTimestamp_={},uint64_t swapBufferTimestamp_={},const void * pNext_=nullptr)
```

AST · строки 7064–7069

```
7065 Инициализирует — : pNext{ pNext_ } , firstDrawTimestamp{ firstDrawTimestamp_ } , swapBufferTimestamp{ swapBufferTimestamp_ }
7068 Пустое тело функции.
```

<a id="sym-1955558"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::AmigoProfilingSubmitInfoSEC

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7071 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::AmigoProfilingSubmitInfoSEC(AmigoProfilingSubmitInfoSEC const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955559"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::AmigoProfilingSubmitInfoSEC

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7073 · function

```
VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::AmigoProfilingSubmitInfoSEC(VkAmigoProfilingSubmitInfoSEC const & rhs)
```

AST · строки 7073–7076

```
7074 Инициализирует — : AmigoProfilingSubmitInfoSEC( *reinterpret_cast<AmigoProfilingSubmitInfoSEC const *>( &rhs ) )
7075 Пустое тело функции.
```

<a id="sym-1955560"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7078 · prototype

```
AmigoProfilingSubmitInfoSEC & VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator =(AmigoProfilingSubmitInfoSEC const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955561"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7081 · function

```
AmigoProfilingSubmitInfoSEC & VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator =(VkAmigoProfilingSubmitInfoSEC const & rhs)
```

Границы Ctags · строки 7081–7085

```
7083 Записывает в *this значение *reinterpret_cast<AmigoProfilingSubmitInfoSEC const *>( &rhs )
7084 Возвращает *this
```

<a id="sym-1955562"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7088 · function

```
VULKAN_HPP_CONSTEXPR_14 AmigoProfilingSubmitInfoSEC & VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::setPNext(const void * pNext_)
```

Границы Ctags · строки 7088–7092

```
7090 Записывает в pNext значение pNext_
7091 Возвращает *this
```

<a id="sym-1955563"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7094 · function

```
VULKAN_HPP_CONSTEXPR_14 AmigoProfilingSubmitInfoSEC && VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::setPNext(const void * pNext_)
```

Границы Ctags · строки 7094–7098

```
7096 Записывает в pNext значение pNext_
7097 Возвращает std::move( *this )
```

<a id="sym-1955564"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::setFirstDrawTimestamp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7100 · function

```
VULKAN_HPP_CONSTEXPR_14 AmigoProfilingSubmitInfoSEC & VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::setFirstDrawTimestamp(uint64_t firstDrawTimestamp_)
```

Границы Ctags · строки 7100–7104

```
7102 Записывает в firstDrawTimestamp значение firstDrawTimestamp_
7103 Возвращает *this
```

<a id="sym-1955565"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::setFirstDrawTimestamp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7106 · function

```
VULKAN_HPP_CONSTEXPR_14 AmigoProfilingSubmitInfoSEC && VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::setFirstDrawTimestamp(uint64_t firstDrawTimestamp_)
```

Границы Ctags · строки 7106–7110

```
7108 Записывает в firstDrawTimestamp значение firstDrawTimestamp_
7109 Возвращает std::move( *this )
```

<a id="sym-1955566"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::setSwapBufferTimestamp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7112 · function

```
VULKAN_HPP_CONSTEXPR_14 AmigoProfilingSubmitInfoSEC & VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::setSwapBufferTimestamp(uint64_t swapBufferTimestamp_)
```

Границы Ctags · строки 7112–7116

```
7114 Записывает в swapBufferTimestamp значение swapBufferTimestamp_
7115 Возвращает *this
```

<a id="sym-1955567"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::setSwapBufferTimestamp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7118 · function

```
VULKAN_HPP_CONSTEXPR_14 AmigoProfilingSubmitInfoSEC && VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::setSwapBufferTimestamp(uint64_t swapBufferTimestamp_)
```

Границы Ctags · строки 7118–7122

```
7120 Записывает в swapBufferTimestamp значение swapBufferTimestamp_
7121 Возвращает std::move( *this )
```

<a id="sym-1955568"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator VkAmigoProfilingSubmitInfoSEC const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7125 · function

```
VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator VkAmigoProfilingSubmitInfoSEC const&() const
```

Границы Ctags · строки 7125–7128

```
7127 Возвращает *reinterpret_cast<const VkAmigoProfilingSubmitInfoSEC *>( this )
```

<a id="sym-1955569"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator VkAmigoProfilingSubmitInfoSEC&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7130 · function

```
VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator VkAmigoProfilingSubmitInfoSEC&()
```

Границы Ctags · строки 7130–7133

```
7132 Возвращает *reinterpret_cast<VkAmigoProfilingSubmitInfoSEC *>( this )
```

<a id="sym-1955570"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator VkAmigoProfilingSubmitInfoSEC const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7135 · function

```
VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator VkAmigoProfilingSubmitInfoSEC const*() const
```

Границы Ctags · строки 7135–7138

```
7137 Возвращает reinterpret_cast<const VkAmigoProfilingSubmitInfoSEC *>( this )
```

<a id="sym-1955571"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator VkAmigoProfilingSubmitInfoSEC*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7140 · function

```
VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator VkAmigoProfilingSubmitInfoSEC*()
```

Границы Ctags · строки 7140–7143

```
7142 Возвращает reinterpret_cast<VkAmigoProfilingSubmitInfoSEC *>( this )
```

<a id="sym-1955572"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7146 · function

```
std::tuple<StructureType const &,const void * const &,uint64_t const &,uint64_t const &> VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, firstDrawTimestamp, swapBufferTimestamp . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7146–7149

```
7148 Возвращает std::tie( sType, pNext, firstDrawTimestamp, swapBufferTimestamp )
```

<a id="sym-1955573"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7153 · prototype

```
auto VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator <=>(AmigoProfilingSubmitInfoSEC const &) const
```

Явное объявление · строки 7153–7153

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955574"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7155 · function

```
bool VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator ==(AmigoProfilingSubmitInfoSEC const & rhs) const
```

AST · строки 7155–7163

```
7157 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
7158   Возвращает this->reflect() == rhs.reflect()
7159   Ветка препроцессора — # else
7160     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( firstDrawTimestamp == rhs.firstDrawTimestamp ) && ( swapBufferTimestamp == rhs.swapBufferTimestamp )
```

<a id="sym-1955575"></a>

## VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7165 · function

```
bool VULKAN_HPP_NAMESPACE::AmigoProfilingSubmitInfoSEC::operator !=(AmigoProfilingSubmitInfoSEC const & rhs) const
```

AST · строки 7165–7168

```
7167 Возвращает !operator==( rhs )
```

<a id="sym-1955576"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::ComponentMapping

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7198 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ComponentMapping::ComponentMapping(ComponentSwizzle r_=ComponentSwizzle::eIdentity,ComponentSwizzle g_=ComponentSwizzle::eIdentity,ComponentSwizzle b_=ComponentSwizzle::eIdentity,ComponentSwizzle a_=ComponentSwizzle::eIdentity)
```

Границы Ctags · строки 7198–7207

```
7206 Пустое тело функции.
```

<a id="sym-1955577"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::ComponentMapping

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7209 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ComponentMapping::ComponentMapping(ComponentMapping const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955578"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::ComponentMapping

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7211 · function

```
VULKAN_HPP_NAMESPACE::ComponentMapping::ComponentMapping(VkComponentMapping const & rhs)
```

AST · строки 7211–7211

```
7211 Инициализирует — : ComponentMapping( *reinterpret_cast<ComponentMapping const *>( &rhs ) )
7211 Пустое тело функции.
```

<a id="sym-1955579"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7213 · prototype

```
ComponentMapping & VULKAN_HPP_NAMESPACE::ComponentMapping::operator =(ComponentMapping const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955580"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7216 · function

```
ComponentMapping & VULKAN_HPP_NAMESPACE::ComponentMapping::operator =(VkComponentMapping const & rhs)
```

Границы Ctags · строки 7216–7220

```
7218 Записывает в *this значение *reinterpret_cast<ComponentMapping const *>( &rhs )
7219 Возвращает *this
```

<a id="sym-1955581"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::setR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7223 · function

```
VULKAN_HPP_CONSTEXPR_14 ComponentMapping & VULKAN_HPP_NAMESPACE::ComponentMapping::setR(ComponentSwizzle r_)
```

Границы Ctags · строки 7223–7227

```
7225 Записывает в r значение r_
7226 Возвращает *this
```

<a id="sym-1955582"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::setR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7229 · function

```
VULKAN_HPP_CONSTEXPR_14 ComponentMapping && VULKAN_HPP_NAMESPACE::ComponentMapping::setR(ComponentSwizzle r_)
```

Границы Ctags · строки 7229–7233

```
7231 Записывает в r значение r_
7232 Возвращает std::move( *this )
```

<a id="sym-1955583"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::setG

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7235 · function

```
VULKAN_HPP_CONSTEXPR_14 ComponentMapping & VULKAN_HPP_NAMESPACE::ComponentMapping::setG(ComponentSwizzle g_)
```

Границы Ctags · строки 7235–7239

```
7237 Записывает в g значение g_
7238 Возвращает *this
```

<a id="sym-1955584"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::setG

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7241 · function

```
VULKAN_HPP_CONSTEXPR_14 ComponentMapping && VULKAN_HPP_NAMESPACE::ComponentMapping::setG(ComponentSwizzle g_)
```

Границы Ctags · строки 7241–7245

```
7243 Записывает в g значение g_
7244 Возвращает std::move( *this )
```

<a id="sym-1955585"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::setB

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7247 · function

```
VULKAN_HPP_CONSTEXPR_14 ComponentMapping & VULKAN_HPP_NAMESPACE::ComponentMapping::setB(ComponentSwizzle b_)
```

Границы Ctags · строки 7247–7251

```
7249 Записывает в b значение b_
7250 Возвращает *this
```

<a id="sym-1955586"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::setB

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7253 · function

```
VULKAN_HPP_CONSTEXPR_14 ComponentMapping && VULKAN_HPP_NAMESPACE::ComponentMapping::setB(ComponentSwizzle b_)
```

Границы Ctags · строки 7253–7257

```
7255 Записывает в b значение b_
7256 Возвращает std::move( *this )
```

<a id="sym-1955587"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::setA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7259 · function

```
VULKAN_HPP_CONSTEXPR_14 ComponentMapping & VULKAN_HPP_NAMESPACE::ComponentMapping::setA(ComponentSwizzle a_)
```

Границы Ctags · строки 7259–7263

```
7261 Записывает в a значение a_
7262 Возвращает *this
```

<a id="sym-1955588"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::setA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7265 · function

```
VULKAN_HPP_CONSTEXPR_14 ComponentMapping && VULKAN_HPP_NAMESPACE::ComponentMapping::setA(ComponentSwizzle a_)
```

Границы Ctags · строки 7265–7269

```
7267 Записывает в a значение a_
7268 Возвращает std::move( *this )
```

<a id="sym-1955589"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::operator VkComponentMapping const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7272 · function

```
VULKAN_HPP_NAMESPACE::ComponentMapping::operator VkComponentMapping const&() const
```

Границы Ctags · строки 7272–7275

```
7274 Возвращает *reinterpret_cast<const VkComponentMapping *>( this )
```

<a id="sym-1955590"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::operator VkComponentMapping&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7277 · function

```
VULKAN_HPP_NAMESPACE::ComponentMapping::operator VkComponentMapping&()
```

Границы Ctags · строки 7277–7280

```
7279 Возвращает *reinterpret_cast<VkComponentMapping *>( this )
```

<a id="sym-1955591"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::operator VkComponentMapping const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7282 · function

```
VULKAN_HPP_NAMESPACE::ComponentMapping::operator VkComponentMapping const*() const
```

Границы Ctags · строки 7282–7285

```
7284 Возвращает reinterpret_cast<const VkComponentMapping *>( this )
```

<a id="sym-1955592"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::operator VkComponentMapping*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7287 · function

```
VULKAN_HPP_NAMESPACE::ComponentMapping::operator VkComponentMapping*()
```

Границы Ctags · строки 7287–7290

```
7289 Возвращает reinterpret_cast<VkComponentMapping *>( this )
```

<a id="sym-1955593"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7293 · function

```
std::tuple<ComponentSwizzle const &,ComponentSwizzle const &,ComponentSwizzle const &,ComponentSwizzle const &> VULKAN_HPP_NAMESPACE::ComponentMapping::reflect() const
```

Возвращает результат std::tie с аргументами  r, g, b, a . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7293–7296

```
7295 Возвращает std::tie( r, g, b, a )
```

<a id="sym-1955594"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7300 · prototype

```
auto VULKAN_HPP_NAMESPACE::ComponentMapping::operator <=>(ComponentMapping const &) const
```

Явное объявление · строки 7300–7300

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955595"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7302 · function

```
bool VULKAN_HPP_NAMESPACE::ComponentMapping::operator ==(ComponentMapping const & rhs) const
```

AST · строки 7302–7309

```
7304 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
7305   Возвращает this->reflect() == rhs.reflect()
7306   Ветка препроцессора — # else
7307     Возвращает ( r == rhs.r ) && ( g == rhs.g ) && ( b == rhs.b ) && ( a == rhs.a )
```

<a id="sym-1955596"></a>

## VULKAN_HPP_NAMESPACE::ComponentMapping::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7311 · function

```
bool VULKAN_HPP_NAMESPACE::ComponentMapping::operator !=(ComponentMapping const & rhs) const
```

AST · строки 7311–7314

```
7313 Возвращает !operator==( rhs )
```

<a id="sym-1955597"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::AndroidHardwareBufferFormatProperties2ANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7344 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::AndroidHardwareBufferFormatProperties2ANDROID(Format format_=Format::eUndefined,uint64_t externalFormat_={},FormatFeatureFlags2 formatFeatures_={},ComponentMapping samplerYcbcrConversionComponents_={},SamplerYcbcrModelConversion suggestedYcbcrModel_=SamplerYcbcrModelConversion::eRgbIdentity,SamplerYcbcrRange suggestedYcbcrRange_=SamplerYcbcrRange::eItuFull,ChromaLocation suggestedXChromaOffset_=ChromaLocation::eCositedEven,ChromaLocation suggestedYChromaOffset_=ChromaLocation::eCositedEven,void * pNext_=nullptr)
```

AST · строки 7344–7363

```
7353 Инициализирует — : pNext{ pNext_ } , format{ format_ } , externalFormat{ externalFormat_ } , formatFeatures{ formatFeatures_ } , samplerYcbcrConversionComponents{ samplerYcbcrConversionComponents_ } , suggestedYcbcrModel{ suggestedYcbcrModel_ } , suggestedYcbcrRange{ suggestedYcbcrRange_ } , suggestedXChromaOffset{ suggestedXChromaOffset_ } , suggestedYChromaOffset{ suggestedYChromaOffset_ }
7362 Пустое тело функции.
```

<a id="sym-1955598"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::AndroidHardwareBufferFormatProperties2ANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7366 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::AndroidHardwareBufferFormatProperties2ANDROID(AndroidHardwareBufferFormatProperties2ANDROID const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955599"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::AndroidHardwareBufferFormatProperties2ANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7368 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::AndroidHardwareBufferFormatProperties2ANDROID(VkAndroidHardwareBufferFormatProperties2ANDROID const & rhs)
```

AST · строки 7368–7371

```
7369 Инициализирует — : AndroidHardwareBufferFormatProperties2ANDROID( *reinterpret_cast<AndroidHardwareBufferFormatProperties2ANDROID const *>( &rhs ) )
7370 Пустое тело функции.
```

<a id="sym-1955600"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7373 · prototype

```
AndroidHardwareBufferFormatProperties2ANDROID & VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator =(AndroidHardwareBufferFormatProperties2ANDROID const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955601"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7376 · function

```
AndroidHardwareBufferFormatProperties2ANDROID & VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator =(VkAndroidHardwareBufferFormatProperties2ANDROID const & rhs)
```

Границы Ctags · строки 7376–7380

```
7378 Записывает в *this значение *reinterpret_cast<AndroidHardwareBufferFormatProperties2ANDROID const *>( &rhs )
7379 Возвращает *this
```

<a id="sym-1955602"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator VkAndroidHardwareBufferFormatProperties2ANDROID const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7382 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator VkAndroidHardwareBufferFormatProperties2ANDROID const&() const
```

Границы Ctags · строки 7382–7385

```
7384 Возвращает *reinterpret_cast<const VkAndroidHardwareBufferFormatProperties2ANDROID *>( this )
```

<a id="sym-1955603"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator VkAndroidHardwareBufferFormatProperties2ANDROID&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7387 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator VkAndroidHardwareBufferFormatProperties2ANDROID&()
```

Границы Ctags · строки 7387–7390

```
7389 Возвращает *reinterpret_cast<VkAndroidHardwareBufferFormatProperties2ANDROID *>( this )
```

<a id="sym-1955604"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator VkAndroidHardwareBufferFormatProperties2ANDROID const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7392 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator VkAndroidHardwareBufferFormatProperties2ANDROID const*() const
```

Границы Ctags · строки 7392–7395

```
7394 Возвращает reinterpret_cast<const VkAndroidHardwareBufferFormatProperties2ANDROID *>( this )
```

<a id="sym-1955605"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator VkAndroidHardwareBufferFormatProperties2ANDROID*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7397 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator VkAndroidHardwareBufferFormatProperties2ANDROID*()
```

Границы Ctags · строки 7397–7400

```
7399 Возвращает reinterpret_cast<VkAndroidHardwareBufferFormatProperties2ANDROID *>( this )
```

<a id="sym-1955606"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7413 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, format, externalFormat, formatFeatures, samplerYcbcrConversionComponents, suggestedYcbcrModel, suggestedYcbcrRange, suggestedXChromaOffset, suggestedYChromaOffset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7413–7425

```
7415 Возвращает std::tie( sType, pNext, format, externalFormat, formatFeatures, samplerYcbcrConversionComponents, suggestedYcbcrModel, suggestedYcbcrRange, suggestedXChromaOffset, suggestedYChromaOffset )
```

<a id="sym-1955607"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7429 · prototype

```
auto VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator <=>(AndroidHardwareBufferFormatProperties2ANDROID const &) const
```

Явное объявление · строки 7429–7429

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955608"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7431 · function

```
bool VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator ==(AndroidHardwareBufferFormatProperties2ANDROID const & rhs) const
```

AST · строки 7431–7441

```
7433 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
7434   Возвращает this->reflect() == rhs.reflect()
7435   Ветка препроцессора — # else
7436     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( format == rhs.format ) && ( externalFormat == rhs.externalFormat ) && ( formatFeatures == rhs.formatFeatures ) && ( samplerYcbcrConversionComponents == rhs.samplerYcbcrConversionComponents ) && ( suggestedYcbcrModel == rhs.suggestedYcbcrModel ) && ( suggestedYcbcrRange == rhs.suggestedYcbcrRange ) && ( suggestedXChromaOffset == rhs.suggestedXChromaOffset ) && ( suggestedYChromaOffset == rhs.suggestedYChromaOffset )
```

<a id="sym-1955609"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7443 · function

```
bool VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatProperties2ANDROID::operator !=(AndroidHardwareBufferFormatProperties2ANDROID const & rhs) const
```

AST · строки 7443–7446

```
7445 Возвращает !operator==( rhs )
```

<a id="sym-1955610"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::AndroidHardwareBufferFormatPropertiesANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7489 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::AndroidHardwareBufferFormatPropertiesANDROID(Format format_=Format::eUndefined,uint64_t externalFormat_={},FormatFeatureFlags formatFeatures_={},ComponentMapping samplerYcbcrConversionComponents_={},SamplerYcbcrModelConversion suggestedYcbcrModel_=SamplerYcbcrModelConversion::eRgbIdentity,SamplerYcbcrRange suggestedYcbcrRange_=SamplerYcbcrRange::eItuFull,ChromaLocation suggestedXChromaOffset_=ChromaLocation::eCositedEven,ChromaLocation suggestedYChromaOffset_=ChromaLocation::eCositedEven,void * pNext_=nullptr)
```

AST · строки 7489–7508

```
7498 Инициализирует — : pNext{ pNext_ } , format{ format_ } , externalFormat{ externalFormat_ } , formatFeatures{ formatFeatures_ } , samplerYcbcrConversionComponents{ samplerYcbcrConversionComponents_ } , suggestedYcbcrModel{ suggestedYcbcrModel_ } , suggestedYcbcrRange{ suggestedYcbcrRange_ } , suggestedXChromaOffset{ suggestedXChromaOffset_ } , suggestedYChromaOffset{ suggestedYChromaOffset_ }
7507 Пустое тело функции.
```

<a id="sym-1955611"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::AndroidHardwareBufferFormatPropertiesANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7510 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::AndroidHardwareBufferFormatPropertiesANDROID(AndroidHardwareBufferFormatPropertiesANDROID const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955612"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::AndroidHardwareBufferFormatPropertiesANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7512 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::AndroidHardwareBufferFormatPropertiesANDROID(VkAndroidHardwareBufferFormatPropertiesANDROID const & rhs)
```

AST · строки 7512–7515

```
7513 Инициализирует — : AndroidHardwareBufferFormatPropertiesANDROID( *reinterpret_cast<AndroidHardwareBufferFormatPropertiesANDROID const *>( &rhs ) )
7514 Пустое тело функции.
```

<a id="sym-1955613"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7517 · prototype

```
AndroidHardwareBufferFormatPropertiesANDROID & VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator =(AndroidHardwareBufferFormatPropertiesANDROID const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955614"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7520 · function

```
AndroidHardwareBufferFormatPropertiesANDROID & VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator =(VkAndroidHardwareBufferFormatPropertiesANDROID const & rhs)
```

Границы Ctags · строки 7520–7524

```
7522 Записывает в *this значение *reinterpret_cast<AndroidHardwareBufferFormatPropertiesANDROID const *>( &rhs )
7523 Возвращает *this
```

<a id="sym-1955615"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator VkAndroidHardwareBufferFormatPropertiesANDROID const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7526 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator VkAndroidHardwareBufferFormatPropertiesANDROID const&() const
```

Границы Ctags · строки 7526–7529

```
7528 Возвращает *reinterpret_cast<const VkAndroidHardwareBufferFormatPropertiesANDROID *>( this )
```

<a id="sym-1955616"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator VkAndroidHardwareBufferFormatPropertiesANDROID&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7531 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator VkAndroidHardwareBufferFormatPropertiesANDROID&()
```

Границы Ctags · строки 7531–7534

```
7533 Возвращает *reinterpret_cast<VkAndroidHardwareBufferFormatPropertiesANDROID *>( this )
```

<a id="sym-1955617"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator VkAndroidHardwareBufferFormatPropertiesANDROID const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7536 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator VkAndroidHardwareBufferFormatPropertiesANDROID const*() const
```

Границы Ctags · строки 7536–7539

```
7538 Возвращает reinterpret_cast<const VkAndroidHardwareBufferFormatPropertiesANDROID *>( this )
```

<a id="sym-1955618"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator VkAndroidHardwareBufferFormatPropertiesANDROID*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7541 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator VkAndroidHardwareBufferFormatPropertiesANDROID*()
```

Границы Ctags · строки 7541–7544

```
7543 Возвращает reinterpret_cast<VkAndroidHardwareBufferFormatPropertiesANDROID *>( this )
```

<a id="sym-1955619"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7557 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, format, externalFormat, formatFeatures, samplerYcbcrConversionComponents, suggestedYcbcrModel, suggestedYcbcrRange, suggestedXChromaOffset, suggestedYChromaOffset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7557–7569

```
7559 Возвращает std::tie( sType, pNext, format, externalFormat, formatFeatures, samplerYcbcrConversionComponents, suggestedYcbcrModel, suggestedYcbcrRange, suggestedXChromaOffset, suggestedYChromaOffset )
```

<a id="sym-1955620"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7573 · prototype

```
auto VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator <=>(AndroidHardwareBufferFormatPropertiesANDROID const &) const
```

Явное объявление · строки 7573–7573

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955621"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7575 · function

```
bool VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator ==(AndroidHardwareBufferFormatPropertiesANDROID const & rhs) const
```

AST · строки 7575–7585

```
7577 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
7578   Возвращает this->reflect() == rhs.reflect()
7579   Ветка препроцессора — # else
7580     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( format == rhs.format ) && ( externalFormat == rhs.externalFormat ) && ( formatFeatures == rhs.formatFeatures ) && ( samplerYcbcrConversionComponents == rhs.samplerYcbcrConversionComponents ) && ( suggestedYcbcrModel == rhs.suggestedYcbcrModel ) && ( suggestedYcbcrRange == rhs.suggestedYcbcrRange ) && ( suggestedXChromaOffset == rhs.suggestedXChromaOffset ) && ( suggestedYChromaOffset == rhs.suggestedYChromaOffset )
```

<a id="sym-1955622"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7587 · function

```
bool VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatPropertiesANDROID::operator !=(AndroidHardwareBufferFormatPropertiesANDROID const & rhs) const
```

AST · строки 7587–7590

```
7589 Возвращает !operator==( rhs )
```

<a id="sym-1955623"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::AndroidHardwareBufferFormatResolvePropertiesANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7632 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::AndroidHardwareBufferFormatResolvePropertiesANDROID(Format colorAttachmentFormat_=Format::eUndefined,void * pNext_=nullptr)
```

Границы Ctags · строки 7632–7637

```
7636 Пустое тело функции.
```

<a id="sym-1955624"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::AndroidHardwareBufferFormatResolvePropertiesANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7640 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::AndroidHardwareBufferFormatResolvePropertiesANDROID(AndroidHardwareBufferFormatResolvePropertiesANDROID const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955625"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::AndroidHardwareBufferFormatResolvePropertiesANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7642 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::AndroidHardwareBufferFormatResolvePropertiesANDROID(VkAndroidHardwareBufferFormatResolvePropertiesANDROID const & rhs)
```

AST · строки 7642–7645

```
7643 Инициализирует — : AndroidHardwareBufferFormatResolvePropertiesANDROID( *reinterpret_cast<AndroidHardwareBufferFormatResolvePropertiesANDROID const *>( &rhs ) )
7644 Пустое тело функции.
```

<a id="sym-1955626"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7648 · prototype

```
AndroidHardwareBufferFormatResolvePropertiesANDROID & VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator =(AndroidHardwareBufferFormatResolvePropertiesANDROID const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955627"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7651 · function

```
AndroidHardwareBufferFormatResolvePropertiesANDROID & VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator =(VkAndroidHardwareBufferFormatResolvePropertiesANDROID const & rhs)
```

Границы Ctags · строки 7651–7655

```
7653 Записывает в *this значение *reinterpret_cast<AndroidHardwareBufferFormatResolvePropertiesANDROID const *>( &rhs )
7654 Возвращает *this
```

<a id="sym-1955628"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator VkAndroidHardwareBufferFormatResolvePropertiesANDROID const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7657 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator VkAndroidHardwareBufferFormatResolvePropertiesANDROID const&() const
```

Границы Ctags · строки 7657–7660

```
7659 Возвращает *reinterpret_cast<const VkAndroidHardwareBufferFormatResolvePropertiesANDROID *>( this )
```

<a id="sym-1955629"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator VkAndroidHardwareBufferFormatResolvePropertiesANDROID&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7662 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator VkAndroidHardwareBufferFormatResolvePropertiesANDROID&()
```

Границы Ctags · строки 7662–7665

```
7664 Возвращает *reinterpret_cast<VkAndroidHardwareBufferFormatResolvePropertiesANDROID *>( this )
```

<a id="sym-1955630"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator VkAndroidHardwareBufferFormatResolvePropertiesANDROID const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7667 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator VkAndroidHardwareBufferFormatResolvePropertiesANDROID const*() const
```

Границы Ctags · строки 7667–7670

```
7669 Возвращает reinterpret_cast<const VkAndroidHardwareBufferFormatResolvePropertiesANDROID *>( this )
```

<a id="sym-1955631"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator VkAndroidHardwareBufferFormatResolvePropertiesANDROID*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7672 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator VkAndroidHardwareBufferFormatResolvePropertiesANDROID*()
```

Границы Ctags · строки 7672–7675

```
7674 Возвращает reinterpret_cast<VkAndroidHardwareBufferFormatResolvePropertiesANDROID *>( this )
```

<a id="sym-1955632"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7678 · function

```
std::tuple<StructureType const &,void * const &,Format const &> VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, colorAttachmentFormat . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7678–7681

```
7680 Возвращает std::tie( sType, pNext, colorAttachmentFormat )
```

<a id="sym-1955633"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7685 · prototype

```
auto VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator <=>(AndroidHardwareBufferFormatResolvePropertiesANDROID const &) const
```

Явное объявление · строки 7685–7685

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955634"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7687 · function

```
bool VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator ==(AndroidHardwareBufferFormatResolvePropertiesANDROID const & rhs) const
```

AST · строки 7687–7694

```
7689 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
7690   Возвращает this->reflect() == rhs.reflect()
7691   Ветка препроцессора — # else
7692     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( colorAttachmentFormat == rhs.colorAttachmentFormat )
```

<a id="sym-1955635"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7696 · function

```
bool VULKAN_HPP_NAMESPACE::AndroidHardwareBufferFormatResolvePropertiesANDROID::operator !=(AndroidHardwareBufferFormatResolvePropertiesANDROID const & rhs) const
```

AST · строки 7696–7699

```
7698 Возвращает !operator==( rhs )
```

<a id="sym-1955636"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::AndroidHardwareBufferPropertiesANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7735 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::AndroidHardwareBufferPropertiesANDROID(DeviceSize allocationSize_={},uint32_t memoryTypeBits_={},void * pNext_=nullptr)
```

AST · строки 7735–7740

```
7736 Инициализирует — : pNext{ pNext_ } , allocationSize{ allocationSize_ } , memoryTypeBits{ memoryTypeBits_ }
7739 Пустое тело функции.
```

<a id="sym-1955637"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::AndroidHardwareBufferPropertiesANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7742 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::AndroidHardwareBufferPropertiesANDROID(AndroidHardwareBufferPropertiesANDROID const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955638"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::AndroidHardwareBufferPropertiesANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7744 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::AndroidHardwareBufferPropertiesANDROID(VkAndroidHardwareBufferPropertiesANDROID const & rhs)
```

AST · строки 7744–7747

```
7745 Инициализирует — : AndroidHardwareBufferPropertiesANDROID( *reinterpret_cast<AndroidHardwareBufferPropertiesANDROID const *>( &rhs ) )
7746 Пустое тело функции.
```

<a id="sym-1955639"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7749 · prototype

```
AndroidHardwareBufferPropertiesANDROID & VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator =(AndroidHardwareBufferPropertiesANDROID const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955640"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7752 · function

```
AndroidHardwareBufferPropertiesANDROID & VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator =(VkAndroidHardwareBufferPropertiesANDROID const & rhs)
```

Границы Ctags · строки 7752–7756

```
7754 Записывает в *this значение *reinterpret_cast<AndroidHardwareBufferPropertiesANDROID const *>( &rhs )
7755 Возвращает *this
```

<a id="sym-1955641"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator VkAndroidHardwareBufferPropertiesANDROID const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7758 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator VkAndroidHardwareBufferPropertiesANDROID const&() const
```

Границы Ctags · строки 7758–7761

```
7760 Возвращает *reinterpret_cast<const VkAndroidHardwareBufferPropertiesANDROID *>( this )
```

<a id="sym-1955642"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator VkAndroidHardwareBufferPropertiesANDROID&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7763 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator VkAndroidHardwareBufferPropertiesANDROID&()
```

Границы Ctags · строки 7763–7766

```
7765 Возвращает *reinterpret_cast<VkAndroidHardwareBufferPropertiesANDROID *>( this )
```

<a id="sym-1955643"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator VkAndroidHardwareBufferPropertiesANDROID const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7768 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator VkAndroidHardwareBufferPropertiesANDROID const*() const
```

Границы Ctags · строки 7768–7771

```
7770 Возвращает reinterpret_cast<const VkAndroidHardwareBufferPropertiesANDROID *>( this )
```

<a id="sym-1955644"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator VkAndroidHardwareBufferPropertiesANDROID*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7773 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator VkAndroidHardwareBufferPropertiesANDROID*()
```

Границы Ctags · строки 7773–7776

```
7775 Возвращает reinterpret_cast<VkAndroidHardwareBufferPropertiesANDROID *>( this )
```

<a id="sym-1955645"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7779 · function

```
std::tuple<StructureType const &,void * const &,DeviceSize const &,uint32_t const &> VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, allocationSize, memoryTypeBits . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7779–7782

```
7781 Возвращает std::tie( sType, pNext, allocationSize, memoryTypeBits )
```

<a id="sym-1955646"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7786 · prototype

```
auto VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator <=>(AndroidHardwareBufferPropertiesANDROID const &) const
```

Явное объявление · строки 7786–7786

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955647"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7788 · function

```
bool VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator ==(AndroidHardwareBufferPropertiesANDROID const & rhs) const
```

AST · строки 7788–7795

```
7790 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
7791   Возвращает this->reflect() == rhs.reflect()
7792   Ветка препроцессора — # else
7793     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( allocationSize == rhs.allocationSize ) && ( memoryTypeBits == rhs.memoryTypeBits )
```

<a id="sym-1955648"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7797 · function

```
bool VULKAN_HPP_NAMESPACE::AndroidHardwareBufferPropertiesANDROID::operator !=(AndroidHardwareBufferPropertiesANDROID const & rhs) const
```

AST · строки 7797–7800

```
7799 Возвращает !operator==( rhs )
```

<a id="sym-1955649"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::AndroidHardwareBufferUsageANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7836 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::AndroidHardwareBufferUsageANDROID(uint64_t androidHardwareBufferUsage_={},void * pNext_=nullptr)
```

Границы Ctags · строки 7836–7840

```
7839 Пустое тело функции.
```

<a id="sym-1955650"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::AndroidHardwareBufferUsageANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7842 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::AndroidHardwareBufferUsageANDROID(AndroidHardwareBufferUsageANDROID const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955651"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::AndroidHardwareBufferUsageANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7844 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::AndroidHardwareBufferUsageANDROID(VkAndroidHardwareBufferUsageANDROID const & rhs)
```

AST · строки 7844–7847

```
7845 Инициализирует — : AndroidHardwareBufferUsageANDROID( *reinterpret_cast<AndroidHardwareBufferUsageANDROID const *>( &rhs ) )
7846 Пустое тело функции.
```

<a id="sym-1955652"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7849 · prototype

```
AndroidHardwareBufferUsageANDROID & VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator =(AndroidHardwareBufferUsageANDROID const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955653"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7852 · function

```
AndroidHardwareBufferUsageANDROID & VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator =(VkAndroidHardwareBufferUsageANDROID const & rhs)
```

Границы Ctags · строки 7852–7856

```
7854 Записывает в *this значение *reinterpret_cast<AndroidHardwareBufferUsageANDROID const *>( &rhs )
7855 Возвращает *this
```

<a id="sym-1955654"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator VkAndroidHardwareBufferUsageANDROID const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7858 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator VkAndroidHardwareBufferUsageANDROID const&() const
```

Границы Ctags · строки 7858–7861

```
7860 Возвращает *reinterpret_cast<const VkAndroidHardwareBufferUsageANDROID *>( this )
```

<a id="sym-1955655"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator VkAndroidHardwareBufferUsageANDROID&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7863 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator VkAndroidHardwareBufferUsageANDROID&()
```

Границы Ctags · строки 7863–7866

```
7865 Возвращает *reinterpret_cast<VkAndroidHardwareBufferUsageANDROID *>( this )
```

<a id="sym-1955656"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator VkAndroidHardwareBufferUsageANDROID const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7868 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator VkAndroidHardwareBufferUsageANDROID const*() const
```

Границы Ctags · строки 7868–7871

```
7870 Возвращает reinterpret_cast<const VkAndroidHardwareBufferUsageANDROID *>( this )
```

<a id="sym-1955657"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator VkAndroidHardwareBufferUsageANDROID*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7873 · function

```
VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator VkAndroidHardwareBufferUsageANDROID*()
```

Границы Ctags · строки 7873–7876

```
7875 Возвращает reinterpret_cast<VkAndroidHardwareBufferUsageANDROID *>( this )
```

<a id="sym-1955658"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7879 · function

```
std::tuple<StructureType const &,void * const &,uint64_t const &> VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, androidHardwareBufferUsage . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7879–7882

```
7881 Возвращает std::tie( sType, pNext, androidHardwareBufferUsage )
```

<a id="sym-1955659"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7886 · prototype

```
auto VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator <=>(AndroidHardwareBufferUsageANDROID const &) const
```

Явное объявление · строки 7886–7886

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955660"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7888 · function

```
bool VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator ==(AndroidHardwareBufferUsageANDROID const & rhs) const
```

AST · строки 7888–7895

```
7890 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
7891   Возвращает this->reflect() == rhs.reflect()
7892   Ветка препроцессора — # else
7893     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( androidHardwareBufferUsage == rhs.androidHardwareBufferUsage )
```

<a id="sym-1955661"></a>

## VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7897 · function

```
bool VULKAN_HPP_NAMESPACE::AndroidHardwareBufferUsageANDROID::operator !=(AndroidHardwareBufferUsageANDROID const & rhs) const
```

AST · строки 7897–7900

```
7899 Возвращает !operator==( rhs )
```

<a id="sym-1955662"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::AndroidSurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7934 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::AndroidSurfaceCreateInfoKHR(AndroidSurfaceCreateFlagsKHR flags_={},struct ANativeWindow * window_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 7934–7941

```
7940 Пустое тело функции.
```

<a id="sym-1955663"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::AndroidSurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7943 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::AndroidSurfaceCreateInfoKHR(AndroidSurfaceCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955664"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::AndroidSurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7945 · function

```
VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::AndroidSurfaceCreateInfoKHR(VkAndroidSurfaceCreateInfoKHR const & rhs)
```

AST · строки 7945–7948

```
7946 Инициализирует — : AndroidSurfaceCreateInfoKHR( *reinterpret_cast<AndroidSurfaceCreateInfoKHR const *>( &rhs ) )
7947 Пустое тело функции.
```

<a id="sym-1955665"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7950 · prototype

```
AndroidSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator =(AndroidSurfaceCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955666"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7953 · function

```
AndroidSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator =(VkAndroidSurfaceCreateInfoKHR const & rhs)
```

Границы Ctags · строки 7953–7957

```
7955 Записывает в *this значение *reinterpret_cast<AndroidSurfaceCreateInfoKHR const *>( &rhs )
7956 Возвращает *this
```

<a id="sym-1955667"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7960 · function

```
VULKAN_HPP_CONSTEXPR_14 AndroidSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 7960–7964

```
7962 Записывает в pNext значение pNext_
7963 Возвращает *this
```

<a id="sym-1955668"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7966 · function

```
VULKAN_HPP_CONSTEXPR_14 AndroidSurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 7966–7970

```
7968 Записывает в pNext значение pNext_
7969 Возвращает std::move( *this )
```

<a id="sym-1955669"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7972 · function

```
VULKAN_HPP_CONSTEXPR_14 AndroidSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::setFlags(AndroidSurfaceCreateFlagsKHR flags_)
```

Границы Ctags · строки 7972–7976

```
7974 Записывает в flags значение flags_
7975 Возвращает *this
```

<a id="sym-1955670"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7978 · function

```
VULKAN_HPP_CONSTEXPR_14 AndroidSurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::setFlags(AndroidSurfaceCreateFlagsKHR flags_)
```

Границы Ctags · строки 7978–7982

```
7980 Записывает в flags значение flags_
7981 Возвращает std::move( *this )
```

<a id="sym-1955671"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::setWindow

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7984 · function

```
VULKAN_HPP_CONSTEXPR_14 AndroidSurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::setWindow(struct ANativeWindow * window_)
```

Границы Ctags · строки 7984–7988

```
7986 Записывает в window значение window_
7987 Возвращает *this
```

<a id="sym-1955672"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::setWindow

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7990 · function

```
VULKAN_HPP_CONSTEXPR_14 AndroidSurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::setWindow(struct ANativeWindow * window_)
```

Границы Ctags · строки 7990–7994

```
7992 Записывает в window значение window_
7993 Возвращает std::move( *this )
```

<a id="sym-1955673"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator VkAndroidSurfaceCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 7997 · function

```
VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator VkAndroidSurfaceCreateInfoKHR const&() const
```

Границы Ctags · строки 7997–8000

```
7999 Возвращает *reinterpret_cast<const VkAndroidSurfaceCreateInfoKHR *>( this )
```

<a id="sym-1955674"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator VkAndroidSurfaceCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8002 · function

```
VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator VkAndroidSurfaceCreateInfoKHR&()
```

Границы Ctags · строки 8002–8005

```
8004 Возвращает *reinterpret_cast<VkAndroidSurfaceCreateInfoKHR *>( this )
```

<a id="sym-1955675"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator VkAndroidSurfaceCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8007 · function

```
VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator VkAndroidSurfaceCreateInfoKHR const*() const
```

Границы Ctags · строки 8007–8010

```
8009 Возвращает reinterpret_cast<const VkAndroidSurfaceCreateInfoKHR *>( this )
```

<a id="sym-1955676"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator VkAndroidSurfaceCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8012 · function

```
VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator VkAndroidSurfaceCreateInfoKHR*()
```

Границы Ctags · строки 8012–8015

```
8014 Возвращает reinterpret_cast<VkAndroidSurfaceCreateInfoKHR *>( this )
```

<a id="sym-1955677"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8019 · function

```
std::tuple<StructureType const &,const void * const &,AndroidSurfaceCreateFlagsKHR const &,struct ANativeWindow * const &> VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, window . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8019–8022

```
8021 Возвращает std::tie( sType, pNext, flags, window )
```

<a id="sym-1955678"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8026 · prototype

```
auto VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator <=>(AndroidSurfaceCreateInfoKHR const &) const
```

Явное объявление · строки 8026–8026

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955679"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8028 · function

```
bool VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator ==(AndroidSurfaceCreateInfoKHR const & rhs) const
```

AST · строки 8028–8035

```
8030 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
8031   Возвращает this->reflect() == rhs.reflect()
8032   Ветка препроцессора — # else
8033     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( window == rhs.window )
```

<a id="sym-1955680"></a>

## VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8037 · function

```
bool VULKAN_HPP_NAMESPACE::AndroidSurfaceCreateInfoKHR::operator !=(AndroidSurfaceCreateInfoKHR const & rhs) const
```

AST · строки 8037–8040

```
8039 Возвращает !operator==( rhs )
```

<a id="sym-1955681"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::AntiLagPresentationInfoAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8075 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::AntiLagPresentationInfoAMD(AntiLagStageAMD stage_=AntiLagStageAMD::eInput,uint64_t frameIndex_={},void * pNext_=nullptr)
```

AST · строки 8075–8080

```
8076 Инициализирует — : pNext{ pNext_ } , stage{ stage_ } , frameIndex{ frameIndex_ }
8079 Пустое тело функции.
```

<a id="sym-1955682"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::AntiLagPresentationInfoAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8082 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::AntiLagPresentationInfoAMD(AntiLagPresentationInfoAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955683"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::AntiLagPresentationInfoAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8084 · function

```
VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::AntiLagPresentationInfoAMD(VkAntiLagPresentationInfoAMD const & rhs)
```

AST · строки 8084–8087

```
8085 Инициализирует — : AntiLagPresentationInfoAMD( *reinterpret_cast<AntiLagPresentationInfoAMD const *>( &rhs ) )
8086 Пустое тело функции.
```

<a id="sym-1955684"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8089 · prototype

```
AntiLagPresentationInfoAMD & VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator =(AntiLagPresentationInfoAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955685"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8092 · function

```
AntiLagPresentationInfoAMD & VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator =(VkAntiLagPresentationInfoAMD const & rhs)
```

Границы Ctags · строки 8092–8096

```
8094 Записывает в *this значение *reinterpret_cast<AntiLagPresentationInfoAMD const *>( &rhs )
8095 Возвращает *this
```

<a id="sym-1955686"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8099 · function

```
VULKAN_HPP_CONSTEXPR_14 AntiLagPresentationInfoAMD & VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::setPNext(void * pNext_)
```

Границы Ctags · строки 8099–8103

```
8101 Записывает в pNext значение pNext_
8102 Возвращает *this
```

<a id="sym-1955687"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8105 · function

```
VULKAN_HPP_CONSTEXPR_14 AntiLagPresentationInfoAMD && VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::setPNext(void * pNext_)
```

Границы Ctags · строки 8105–8109

```
8107 Записывает в pNext значение pNext_
8108 Возвращает std::move( *this )
```

<a id="sym-1955688"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::setStage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8111 · function

```
VULKAN_HPP_CONSTEXPR_14 AntiLagPresentationInfoAMD & VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::setStage(AntiLagStageAMD stage_)
```

Границы Ctags · строки 8111–8115

```
8113 Записывает в stage значение stage_
8114 Возвращает *this
```

<a id="sym-1955689"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::setStage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8117 · function

```
VULKAN_HPP_CONSTEXPR_14 AntiLagPresentationInfoAMD && VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::setStage(AntiLagStageAMD stage_)
```

Границы Ctags · строки 8117–8121

```
8119 Записывает в stage значение stage_
8120 Возвращает std::move( *this )
```

<a id="sym-1955690"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::setFrameIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8123 · function

```
VULKAN_HPP_CONSTEXPR_14 AntiLagPresentationInfoAMD & VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::setFrameIndex(uint64_t frameIndex_)
```

Границы Ctags · строки 8123–8127

```
8125 Записывает в frameIndex значение frameIndex_
8126 Возвращает *this
```

<a id="sym-1955691"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::setFrameIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8129 · function

```
VULKAN_HPP_CONSTEXPR_14 AntiLagPresentationInfoAMD && VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::setFrameIndex(uint64_t frameIndex_)
```

Границы Ctags · строки 8129–8133

```
8131 Записывает в frameIndex значение frameIndex_
8132 Возвращает std::move( *this )
```

<a id="sym-1955692"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator VkAntiLagPresentationInfoAMD const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8136 · function

```
VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator VkAntiLagPresentationInfoAMD const&() const
```

Границы Ctags · строки 8136–8139

```
8138 Возвращает *reinterpret_cast<const VkAntiLagPresentationInfoAMD *>( this )
```

<a id="sym-1955693"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator VkAntiLagPresentationInfoAMD&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8141 · function

```
VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator VkAntiLagPresentationInfoAMD&()
```

Границы Ctags · строки 8141–8144

```
8143 Возвращает *reinterpret_cast<VkAntiLagPresentationInfoAMD *>( this )
```

<a id="sym-1955694"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator VkAntiLagPresentationInfoAMD const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8146 · function

```
VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator VkAntiLagPresentationInfoAMD const*() const
```

Границы Ctags · строки 8146–8149

```
8148 Возвращает reinterpret_cast<const VkAntiLagPresentationInfoAMD *>( this )
```

<a id="sym-1955695"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator VkAntiLagPresentationInfoAMD*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8151 · function

```
VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator VkAntiLagPresentationInfoAMD*()
```

Границы Ctags · строки 8151–8154

```
8153 Возвращает reinterpret_cast<VkAntiLagPresentationInfoAMD *>( this )
```

<a id="sym-1955696"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8157 · function

```
std::tuple<StructureType const &,void * const &,AntiLagStageAMD const &,uint64_t const &> VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stage, frameIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 8157–8160

```
8159 Возвращает std::tie( sType, pNext, stage, frameIndex )
```

<a id="sym-1955697"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8164 · prototype

```
auto VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator <=>(AntiLagPresentationInfoAMD const &) const
```

Явное объявление · строки 8164–8164

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955698"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8166 · function

```
bool VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator ==(AntiLagPresentationInfoAMD const & rhs) const
```

AST · строки 8166–8173

```
8168 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
8169   Возвращает this->reflect() == rhs.reflect()
8170   Ветка препроцессора — # else
8171     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( stage == rhs.stage ) && ( frameIndex == rhs.frameIndex )
```

<a id="sym-1955699"></a>

## VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8175 · function

```
bool VULKAN_HPP_NAMESPACE::AntiLagPresentationInfoAMD::operator !=(AntiLagPresentationInfoAMD const & rhs) const
```

AST · строки 8175–8178

```
8177 Возвращает !operator==( rhs )
```

<a id="sym-1955700"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::AntiLagDataAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8211 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AntiLagDataAMD::AntiLagDataAMD(AntiLagModeAMD mode_=AntiLagModeAMD::eDriverControl,uint32_t maxFPS_={},const AntiLagPresentationInfoAMD * pPresentationInfo_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 8211–8220

```
8219 Пустое тело функции.
```

<a id="sym-1955701"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::AntiLagDataAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8222 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AntiLagDataAMD::AntiLagDataAMD(AntiLagDataAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955702"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::AntiLagDataAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8224 · function

```
VULKAN_HPP_NAMESPACE::AntiLagDataAMD::AntiLagDataAMD(VkAntiLagDataAMD const & rhs)
```

AST · строки 8224–8224

```
8224 Инициализирует — : AntiLagDataAMD( *reinterpret_cast<AntiLagDataAMD const *>( &rhs ) )
8224 Пустое тело функции.
```

<a id="sym-1955703"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8226 · prototype

```
AntiLagDataAMD & VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator =(AntiLagDataAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955704"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8229 · function

```
AntiLagDataAMD & VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator =(VkAntiLagDataAMD const & rhs)
```

Границы Ctags · строки 8229–8233

```
8231 Записывает в *this значение *reinterpret_cast<AntiLagDataAMD const *>( &rhs )
8232 Возвращает *this
```

<a id="sym-1955705"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8236 · function

```
VULKAN_HPP_CONSTEXPR_14 AntiLagDataAMD & VULKAN_HPP_NAMESPACE::AntiLagDataAMD::setPNext(const void * pNext_)
```

Границы Ctags · строки 8236–8240

```
8238 Записывает в pNext значение pNext_
8239 Возвращает *this
```

<a id="sym-1955706"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8242 · function

```
VULKAN_HPP_CONSTEXPR_14 AntiLagDataAMD && VULKAN_HPP_NAMESPACE::AntiLagDataAMD::setPNext(const void * pNext_)
```

Границы Ctags · строки 8242–8246

```
8244 Записывает в pNext значение pNext_
8245 Возвращает std::move( *this )
```

<a id="sym-1955707"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::setMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8248 · function

```
VULKAN_HPP_CONSTEXPR_14 AntiLagDataAMD & VULKAN_HPP_NAMESPACE::AntiLagDataAMD::setMode(AntiLagModeAMD mode_)
```

Границы Ctags · строки 8248–8252

```
8250 Записывает в mode значение mode_
8251 Возвращает *this
```

<a id="sym-1955708"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::setMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8254 · function

```
VULKAN_HPP_CONSTEXPR_14 AntiLagDataAMD && VULKAN_HPP_NAMESPACE::AntiLagDataAMD::setMode(AntiLagModeAMD mode_)
```

Границы Ctags · строки 8254–8258

```
8256 Записывает в mode значение mode_
8257 Возвращает std::move( *this )
```

<a id="sym-1955709"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::setMaxFPS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8260 · function

```
VULKAN_HPP_CONSTEXPR_14 AntiLagDataAMD & VULKAN_HPP_NAMESPACE::AntiLagDataAMD::setMaxFPS(uint32_t maxFPS_)
```

Границы Ctags · строки 8260–8264

```
8262 Записывает в maxFPS значение maxFPS_
8263 Возвращает *this
```

<a id="sym-1955710"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::setMaxFPS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8266 · function

```
VULKAN_HPP_CONSTEXPR_14 AntiLagDataAMD && VULKAN_HPP_NAMESPACE::AntiLagDataAMD::setMaxFPS(uint32_t maxFPS_)
```

Границы Ctags · строки 8266–8270

```
8268 Записывает в maxFPS значение maxFPS_
8269 Возвращает std::move( *this )
```

<a id="sym-1955711"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::setPPresentationInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8272 · function

```
VULKAN_HPP_CONSTEXPR_14 AntiLagDataAMD & VULKAN_HPP_NAMESPACE::AntiLagDataAMD::setPPresentationInfo(const AntiLagPresentationInfoAMD * pPresentationInfo_)
```

Границы Ctags · строки 8272–8276

```
8274 Записывает в pPresentationInfo значение pPresentationInfo_
8275 Возвращает *this
```

<a id="sym-1955712"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::setPPresentationInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8278 · function

```
VULKAN_HPP_CONSTEXPR_14 AntiLagDataAMD && VULKAN_HPP_NAMESPACE::AntiLagDataAMD::setPPresentationInfo(const AntiLagPresentationInfoAMD * pPresentationInfo_)
```

Границы Ctags · строки 8278–8282

```
8280 Записывает в pPresentationInfo значение pPresentationInfo_
8281 Возвращает std::move( *this )
```

<a id="sym-1955713"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator VkAntiLagDataAMD const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8285 · function

```
VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator VkAntiLagDataAMD const&() const
```

Границы Ctags · строки 8285–8288

```
8287 Возвращает *reinterpret_cast<const VkAntiLagDataAMD *>( this )
```

<a id="sym-1955714"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator VkAntiLagDataAMD&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8290 · function

```
VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator VkAntiLagDataAMD&()
```

Границы Ctags · строки 8290–8293

```
8292 Возвращает *reinterpret_cast<VkAntiLagDataAMD *>( this )
```

<a id="sym-1955715"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator VkAntiLagDataAMD const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8295 · function

```
VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator VkAntiLagDataAMD const*() const
```

Границы Ctags · строки 8295–8298

```
8297 Возвращает reinterpret_cast<const VkAntiLagDataAMD *>( this )
```

<a id="sym-1955716"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator VkAntiLagDataAMD*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8300 · function

```
VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator VkAntiLagDataAMD*()
```

Границы Ctags · строки 8300–8303

```
8302 Возвращает reinterpret_cast<VkAntiLagDataAMD *>( this )
```

<a id="sym-1955717"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8307 · function

```
std::tuple<StructureType const &,const void * const &,AntiLagModeAMD const &,uint32_t const &,const AntiLagPresentationInfoAMD * const &> VULKAN_HPP_NAMESPACE::AntiLagDataAMD::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, mode, maxFPS, pPresentationInfo . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8307–8310

```
8309 Возвращает std::tie( sType, pNext, mode, maxFPS, pPresentationInfo )
```

<a id="sym-1955718"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8314 · prototype

```
auto VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator <=>(AntiLagDataAMD const &) const
```

Явное объявление · строки 8314–8314

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955719"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8316 · function

```
bool VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator ==(AntiLagDataAMD const & rhs) const
```

AST · строки 8316–8324

```
8318 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
8319   Возвращает this->reflect() == rhs.reflect()
8320   Ветка препроцессора — # else
8321     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( mode == rhs.mode ) && ( maxFPS == rhs.maxFPS ) && ( pPresentationInfo == rhs.pPresentationInfo )
```

<a id="sym-1955720"></a>

## VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8326 · function

```
bool VULKAN_HPP_NAMESPACE::AntiLagDataAMD::operator !=(AntiLagDataAMD const & rhs) const
```

AST · строки 8326–8329

```
8328 Возвращает !operator==( rhs )
```

<a id="sym-1955721"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::ApplicationInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8363 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ApplicationInfo::ApplicationInfo(const char * pApplicationName_={},uint32_t applicationVersion_={},const char * pEngineName_={},uint32_t engineVersion_={},uint32_t apiVersion_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 8363–8376

```
8375 Пустое тело функции.
```

<a id="sym-1955722"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::ApplicationInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8378 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ApplicationInfo::ApplicationInfo(ApplicationInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955723"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::ApplicationInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8380 · function

```
VULKAN_HPP_NAMESPACE::ApplicationInfo::ApplicationInfo(VkApplicationInfo const & rhs)
```

AST · строки 8380–8380

```
8380 Инициализирует — : ApplicationInfo( *reinterpret_cast<ApplicationInfo const *>( &rhs ) )
8380 Пустое тело функции.
```

<a id="sym-1955724"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8382 · prototype

```
ApplicationInfo & VULKAN_HPP_NAMESPACE::ApplicationInfo::operator =(ApplicationInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955725"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8385 · function

```
ApplicationInfo & VULKAN_HPP_NAMESPACE::ApplicationInfo::operator =(VkApplicationInfo const & rhs)
```

Границы Ctags · строки 8385–8389

```
8387 Записывает в *this значение *reinterpret_cast<ApplicationInfo const *>( &rhs )
8388 Возвращает *this
```

<a id="sym-1955726"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8392 · function

```
VULKAN_HPP_CONSTEXPR_14 ApplicationInfo & VULKAN_HPP_NAMESPACE::ApplicationInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 8392–8396

```
8394 Записывает в pNext значение pNext_
8395 Возвращает *this
```

<a id="sym-1955727"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8398 · function

```
VULKAN_HPP_CONSTEXPR_14 ApplicationInfo && VULKAN_HPP_NAMESPACE::ApplicationInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 8398–8402

```
8400 Записывает в pNext значение pNext_
8401 Возвращает std::move( *this )
```

<a id="sym-1955728"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::setPApplicationName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8404 · function

```
VULKAN_HPP_CONSTEXPR_14 ApplicationInfo & VULKAN_HPP_NAMESPACE::ApplicationInfo::setPApplicationName(const char * pApplicationName_)
```

Границы Ctags · строки 8404–8408

```
8406 Записывает в pApplicationName значение pApplicationName_
8407 Возвращает *this
```

<a id="sym-1955729"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::setPApplicationName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8410 · function

```
VULKAN_HPP_CONSTEXPR_14 ApplicationInfo && VULKAN_HPP_NAMESPACE::ApplicationInfo::setPApplicationName(const char * pApplicationName_)
```

Границы Ctags · строки 8410–8414

```
8412 Записывает в pApplicationName значение pApplicationName_
8413 Возвращает std::move( *this )
```

<a id="sym-1955730"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::setApplicationVersion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8416 · function

```
VULKAN_HPP_CONSTEXPR_14 ApplicationInfo & VULKAN_HPP_NAMESPACE::ApplicationInfo::setApplicationVersion(uint32_t applicationVersion_)
```

Границы Ctags · строки 8416–8420

```
8418 Записывает в applicationVersion значение applicationVersion_
8419 Возвращает *this
```

<a id="sym-1955731"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::setApplicationVersion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8422 · function

```
VULKAN_HPP_CONSTEXPR_14 ApplicationInfo && VULKAN_HPP_NAMESPACE::ApplicationInfo::setApplicationVersion(uint32_t applicationVersion_)
```

Границы Ctags · строки 8422–8426

```
8424 Записывает в applicationVersion значение applicationVersion_
8425 Возвращает std::move( *this )
```

<a id="sym-1955732"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::setPEngineName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8428 · function

```
VULKAN_HPP_CONSTEXPR_14 ApplicationInfo & VULKAN_HPP_NAMESPACE::ApplicationInfo::setPEngineName(const char * pEngineName_)
```

Границы Ctags · строки 8428–8432

```
8430 Записывает в pEngineName значение pEngineName_
8431 Возвращает *this
```

<a id="sym-1955733"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::setPEngineName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8434 · function

```
VULKAN_HPP_CONSTEXPR_14 ApplicationInfo && VULKAN_HPP_NAMESPACE::ApplicationInfo::setPEngineName(const char * pEngineName_)
```

Границы Ctags · строки 8434–8438

```
8436 Записывает в pEngineName значение pEngineName_
8437 Возвращает std::move( *this )
```

<a id="sym-1955734"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::setEngineVersion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8440 · function

```
VULKAN_HPP_CONSTEXPR_14 ApplicationInfo & VULKAN_HPP_NAMESPACE::ApplicationInfo::setEngineVersion(uint32_t engineVersion_)
```

Границы Ctags · строки 8440–8444

```
8442 Записывает в engineVersion значение engineVersion_
8443 Возвращает *this
```

<a id="sym-1955735"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::setEngineVersion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8446 · function

```
VULKAN_HPP_CONSTEXPR_14 ApplicationInfo && VULKAN_HPP_NAMESPACE::ApplicationInfo::setEngineVersion(uint32_t engineVersion_)
```

Границы Ctags · строки 8446–8450

```
8448 Записывает в engineVersion значение engineVersion_
8449 Возвращает std::move( *this )
```

<a id="sym-1955736"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::setApiVersion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8452 · function

```
VULKAN_HPP_CONSTEXPR_14 ApplicationInfo & VULKAN_HPP_NAMESPACE::ApplicationInfo::setApiVersion(uint32_t apiVersion_)
```

Границы Ctags · строки 8452–8456

```
8454 Записывает в apiVersion значение apiVersion_
8455 Возвращает *this
```

<a id="sym-1955737"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::setApiVersion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8458 · function

```
VULKAN_HPP_CONSTEXPR_14 ApplicationInfo && VULKAN_HPP_NAMESPACE::ApplicationInfo::setApiVersion(uint32_t apiVersion_)
```

Границы Ctags · строки 8458–8462

```
8460 Записывает в apiVersion значение apiVersion_
8461 Возвращает std::move( *this )
```

<a id="sym-1955738"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::operator VkApplicationInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8465 · function

```
VULKAN_HPP_NAMESPACE::ApplicationInfo::operator VkApplicationInfo const&() const
```

Границы Ctags · строки 8465–8468

```
8467 Возвращает *reinterpret_cast<const VkApplicationInfo *>( this )
```

<a id="sym-1955739"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::operator VkApplicationInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8470 · function

```
VULKAN_HPP_NAMESPACE::ApplicationInfo::operator VkApplicationInfo&()
```

Границы Ctags · строки 8470–8473

```
8472 Возвращает *reinterpret_cast<VkApplicationInfo *>( this )
```

<a id="sym-1955740"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::operator VkApplicationInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8475 · function

```
VULKAN_HPP_NAMESPACE::ApplicationInfo::operator VkApplicationInfo const*() const
```

Границы Ctags · строки 8475–8478

```
8477 Возвращает reinterpret_cast<const VkApplicationInfo *>( this )
```

<a id="sym-1955741"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::operator VkApplicationInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8480 · function

```
VULKAN_HPP_NAMESPACE::ApplicationInfo::operator VkApplicationInfo*()
```

Границы Ctags · строки 8480–8483

```
8482 Возвращает reinterpret_cast<VkApplicationInfo *>( this )
```

<a id="sym-1955742"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8487 · function

```
VULKAN_HPP_NAMESPACE::ApplicationInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pApplicationName, applicationVersion, pEngineName, engineVersion, apiVersion . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8487–8490

```
8489 Возвращает std::tie( sType, pNext, pApplicationName, applicationVersion, pEngineName, engineVersion, apiVersion )
```

<a id="sym-1955743"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8494 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::ApplicationInfo::operator <=>(ApplicationInfo const & rhs) const
```

AST · строки 8494–8514

```
8496 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
8497   Возвращает cmp
8498 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
8499   Возвращает cmp
8500 Если ( pApplicationName != rhs.pApplicationName )
8501   Если ( auto cmp = strcmp( pApplicationName, rhs.pApplicationName ); cmp != 0 )
8502     Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
8503 Если ( auto cmp = applicationVersion <=> rhs.applicationVersion; cmp != 0 )
8504   Возвращает cmp
8505 Если ( pEngineName != rhs.pEngineName )
8506   Если ( auto cmp = strcmp( pEngineName, rhs.pEngineName ); cmp != 0 )
8507     Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
8508 Если ( auto cmp = engineVersion <=> rhs.engineVersion; cmp != 0 )
8509   Возвращает cmp
8510 Если ( auto cmp = apiVersion <=> rhs.apiVersion; cmp != 0 )
8511   Возвращает cmp
8513 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1955744"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8517 · function

```
bool VULKAN_HPP_NAMESPACE::ApplicationInfo::operator ==(ApplicationInfo const & rhs) const
```

AST · строки 8517–8523

```
8519 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( ( pApplicationName == rhs.pApplicationName ) || ( strcmp( pApplicationName, rhs.pApplicationName ) == 0 ) ) && ( applicationVersion == rhs.applicationVersion ) && ( ( pEngineName == rhs.pEngineName ) || ( strcmp( pEngineName, rhs.pEngineName ) == 0 ) ) && ( engineVersion == rhs.engineVersion ) && ( apiVersion == rhs.apiVersion )
```

<a id="sym-1955745"></a>

## VULKAN_HPP_NAMESPACE::ApplicationInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8525 · function

```
bool VULKAN_HPP_NAMESPACE::ApplicationInfo::operator !=(ApplicationInfo const & rhs) const
```

AST · строки 8525–8528

```
8527 Возвращает !operator==( rhs )
```

<a id="sym-1955746"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::AttachmentDescription

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8560 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentDescription::AttachmentDescription(AttachmentDescriptionFlags flags_={},Format format_=Format::eUndefined,SampleCountFlagBits samples_=SampleCountFlagBits::e1,AttachmentLoadOp loadOp_=AttachmentLoadOp::eLoad,AttachmentStoreOp storeOp_=AttachmentStoreOp::eStore,AttachmentLoadOp stencilLoadOp_=AttachmentLoadOp::eLoad,AttachmentStoreOp stencilStoreOp_=AttachmentStoreOp::eStore,ImageLayout initialLayout_=ImageLayout::eUndefined,ImageLayout finalLayout_=ImageLayout::eUndefined)
```

Границы Ctags · строки 8560–8579

```
8578 Пустое тело функции.
```

<a id="sym-1955747"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::AttachmentDescription

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8581 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentDescription::AttachmentDescription(AttachmentDescription const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955748"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::AttachmentDescription

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8583 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescription::AttachmentDescription(VkAttachmentDescription const & rhs)
```

AST · строки 8583–8586

```
8584 Инициализирует — : AttachmentDescription( *reinterpret_cast<AttachmentDescription const *>( &rhs ) )
8585 Пустое тело функции.
```

<a id="sym-1955749"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8588 · prototype

```
AttachmentDescription & VULKAN_HPP_NAMESPACE::AttachmentDescription::operator =(AttachmentDescription const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955750"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8591 · function

```
AttachmentDescription & VULKAN_HPP_NAMESPACE::AttachmentDescription::operator =(VkAttachmentDescription const & rhs)
```

Границы Ctags · строки 8591–8595

```
8593 Записывает в *this значение *reinterpret_cast<AttachmentDescription const *>( &rhs )
8594 Возвращает *this
```

<a id="sym-1955751"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8598 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription & VULKAN_HPP_NAMESPACE::AttachmentDescription::setFlags(AttachmentDescriptionFlags flags_)
```

Границы Ctags · строки 8598–8602

```
8600 Записывает в flags значение flags_
8601 Возвращает *this
```

<a id="sym-1955752"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8604 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription && VULKAN_HPP_NAMESPACE::AttachmentDescription::setFlags(AttachmentDescriptionFlags flags_)
```

Границы Ctags · строки 8604–8608

```
8606 Записывает в flags значение flags_
8607 Возвращает std::move( *this )
```

<a id="sym-1955753"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8610 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription & VULKAN_HPP_NAMESPACE::AttachmentDescription::setFormat(Format format_)
```

Границы Ctags · строки 8610–8614

```
8612 Записывает в format значение format_
8613 Возвращает *this
```

<a id="sym-1955754"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8616 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription && VULKAN_HPP_NAMESPACE::AttachmentDescription::setFormat(Format format_)
```

Границы Ctags · строки 8616–8620

```
8618 Записывает в format значение format_
8619 Возвращает std::move( *this )
```

<a id="sym-1955755"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setSamples

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8622 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription & VULKAN_HPP_NAMESPACE::AttachmentDescription::setSamples(SampleCountFlagBits samples_)
```

Границы Ctags · строки 8622–8626

```
8624 Записывает в samples значение samples_
8625 Возвращает *this
```

<a id="sym-1955756"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setSamples

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8628 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription && VULKAN_HPP_NAMESPACE::AttachmentDescription::setSamples(SampleCountFlagBits samples_)
```

Границы Ctags · строки 8628–8632

```
8630 Записывает в samples значение samples_
8631 Возвращает std::move( *this )
```

<a id="sym-1955757"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setLoadOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8634 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription & VULKAN_HPP_NAMESPACE::AttachmentDescription::setLoadOp(AttachmentLoadOp loadOp_)
```

Границы Ctags · строки 8634–8638

```
8636 Записывает в loadOp значение loadOp_
8637 Возвращает *this
```

<a id="sym-1955758"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setLoadOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8640 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription && VULKAN_HPP_NAMESPACE::AttachmentDescription::setLoadOp(AttachmentLoadOp loadOp_)
```

Границы Ctags · строки 8640–8644

```
8642 Записывает в loadOp значение loadOp_
8643 Возвращает std::move( *this )
```

<a id="sym-1955759"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setStoreOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8646 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription & VULKAN_HPP_NAMESPACE::AttachmentDescription::setStoreOp(AttachmentStoreOp storeOp_)
```

Границы Ctags · строки 8646–8650

```
8648 Записывает в storeOp значение storeOp_
8649 Возвращает *this
```

<a id="sym-1955760"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setStoreOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8652 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription && VULKAN_HPP_NAMESPACE::AttachmentDescription::setStoreOp(AttachmentStoreOp storeOp_)
```

Границы Ctags · строки 8652–8656

```
8654 Записывает в storeOp значение storeOp_
8655 Возвращает std::move( *this )
```

<a id="sym-1955761"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setStencilLoadOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8658 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription & VULKAN_HPP_NAMESPACE::AttachmentDescription::setStencilLoadOp(AttachmentLoadOp stencilLoadOp_)
```

Границы Ctags · строки 8658–8662

```
8660 Записывает в stencilLoadOp значение stencilLoadOp_
8661 Возвращает *this
```

<a id="sym-1955762"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setStencilLoadOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8664 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription && VULKAN_HPP_NAMESPACE::AttachmentDescription::setStencilLoadOp(AttachmentLoadOp stencilLoadOp_)
```

Границы Ctags · строки 8664–8668

```
8666 Записывает в stencilLoadOp значение stencilLoadOp_
8667 Возвращает std::move( *this )
```

<a id="sym-1955763"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setStencilStoreOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8670 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription & VULKAN_HPP_NAMESPACE::AttachmentDescription::setStencilStoreOp(AttachmentStoreOp stencilStoreOp_)
```

Границы Ctags · строки 8670–8674

```
8672 Записывает в stencilStoreOp значение stencilStoreOp_
8673 Возвращает *this
```

<a id="sym-1955764"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setStencilStoreOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8676 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription && VULKAN_HPP_NAMESPACE::AttachmentDescription::setStencilStoreOp(AttachmentStoreOp stencilStoreOp_)
```

Границы Ctags · строки 8676–8680

```
8678 Записывает в stencilStoreOp значение stencilStoreOp_
8679 Возвращает std::move( *this )
```

<a id="sym-1955765"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setInitialLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8682 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription & VULKAN_HPP_NAMESPACE::AttachmentDescription::setInitialLayout(ImageLayout initialLayout_)
```

Границы Ctags · строки 8682–8686

```
8684 Записывает в initialLayout значение initialLayout_
8685 Возвращает *this
```

<a id="sym-1955766"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setInitialLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8688 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription && VULKAN_HPP_NAMESPACE::AttachmentDescription::setInitialLayout(ImageLayout initialLayout_)
```

Границы Ctags · строки 8688–8692

```
8690 Записывает в initialLayout значение initialLayout_
8691 Возвращает std::move( *this )
```

<a id="sym-1955767"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setFinalLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8694 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription & VULKAN_HPP_NAMESPACE::AttachmentDescription::setFinalLayout(ImageLayout finalLayout_)
```

Границы Ctags · строки 8694–8698

```
8696 Записывает в finalLayout значение finalLayout_
8697 Возвращает *this
```

<a id="sym-1955768"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::setFinalLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8700 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription && VULKAN_HPP_NAMESPACE::AttachmentDescription::setFinalLayout(ImageLayout finalLayout_)
```

Границы Ctags · строки 8700–8704

```
8702 Записывает в finalLayout значение finalLayout_
8703 Возвращает std::move( *this )
```

<a id="sym-1955769"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::operator VkAttachmentDescription const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8707 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescription::operator VkAttachmentDescription const&() const
```

Границы Ctags · строки 8707–8710

```
8709 Возвращает *reinterpret_cast<const VkAttachmentDescription *>( this )
```

<a id="sym-1955770"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::operator VkAttachmentDescription&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8712 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescription::operator VkAttachmentDescription&()
```

Границы Ctags · строки 8712–8715

```
8714 Возвращает *reinterpret_cast<VkAttachmentDescription *>( this )
```

<a id="sym-1955771"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::operator VkAttachmentDescription const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8717 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescription::operator VkAttachmentDescription const*() const
```

Границы Ctags · строки 8717–8720

```
8719 Возвращает reinterpret_cast<const VkAttachmentDescription *>( this )
```

<a id="sym-1955772"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::operator VkAttachmentDescription*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8722 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescription::operator VkAttachmentDescription*()
```

Границы Ctags · строки 8722–8725

```
8724 Возвращает reinterpret_cast<VkAttachmentDescription *>( this )
```

<a id="sym-1955773"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8737 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescription::reflect() const
```

Возвращает результат std::tie с аргументами  flags, format, samples, loadOp, storeOp, stencilLoadOp, stencilStoreOp, initialLayout, finalLayout . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8737–8740

```
8739 Возвращает std::tie( flags, format, samples, loadOp, storeOp, stencilLoadOp, stencilStoreOp, initialLayout, finalLayout )
```

<a id="sym-1955774"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8744 · prototype

```
auto VULKAN_HPP_NAMESPACE::AttachmentDescription::operator <=>(AttachmentDescription const &) const
```

Явное объявление · строки 8744–8744

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955775"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8746 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentDescription::operator ==(AttachmentDescription const & rhs) const
```

AST · строки 8746–8755

```
8748 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
8749   Возвращает this->reflect() == rhs.reflect()
8750   Ветка препроцессора — # else
8751     Возвращает ( flags == rhs.flags ) && ( format == rhs.format ) && ( samples == rhs.samples ) && ( loadOp == rhs.loadOp ) && ( storeOp == rhs.storeOp ) && ( stencilLoadOp == rhs.stencilLoadOp ) && ( stencilStoreOp == rhs.stencilStoreOp ) && ( initialLayout == rhs.initialLayout ) && ( finalLayout == rhs.finalLayout )
```

<a id="sym-1955776"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8757 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentDescription::operator !=(AttachmentDescription const & rhs) const
```

AST · строки 8757–8760

```
8759 Возвращает !operator==( rhs )
```

<a id="sym-1955777"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::AttachmentDescription2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8792 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentDescription2::AttachmentDescription2(AttachmentDescriptionFlags flags_={},Format format_=Format::eUndefined,SampleCountFlagBits samples_=SampleCountFlagBits::e1,AttachmentLoadOp loadOp_=AttachmentLoadOp::eLoad,AttachmentStoreOp storeOp_=AttachmentStoreOp::eStore,AttachmentLoadOp stencilLoadOp_=AttachmentLoadOp::eLoad,AttachmentStoreOp stencilStoreOp_=AttachmentStoreOp::eStore,ImageLayout initialLayout_=ImageLayout::eUndefined,ImageLayout finalLayout_=ImageLayout::eUndefined,const void * pNext_=nullptr)
```

Границы Ctags · строки 8792–8813

```
8812 Пустое тело функции.
```

<a id="sym-1955778"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::AttachmentDescription2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8815 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentDescription2::AttachmentDescription2(AttachmentDescription2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955779"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::AttachmentDescription2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8817 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescription2::AttachmentDescription2(VkAttachmentDescription2 const & rhs)
```

AST · строки 8817–8820

```
8818 Инициализирует — : AttachmentDescription2( *reinterpret_cast<AttachmentDescription2 const *>( &rhs ) )
8819 Пустое тело функции.
```

<a id="sym-1955780"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8822 · prototype

```
AttachmentDescription2 & VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator =(AttachmentDescription2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955781"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8825 · function

```
AttachmentDescription2 & VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator =(VkAttachmentDescription2 const & rhs)
```

Границы Ctags · строки 8825–8829

```
8827 Записывает в *this значение *reinterpret_cast<AttachmentDescription2 const *>( &rhs )
8828 Возвращает *this
```

<a id="sym-1955782"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8832 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 & VULKAN_HPP_NAMESPACE::AttachmentDescription2::setPNext(const void * pNext_)
```

Границы Ctags · строки 8832–8836

```
8834 Записывает в pNext значение pNext_
8835 Возвращает *this
```

<a id="sym-1955783"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8838 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 && VULKAN_HPP_NAMESPACE::AttachmentDescription2::setPNext(const void * pNext_)
```

Границы Ctags · строки 8838–8842

```
8840 Записывает в pNext значение pNext_
8841 Возвращает std::move( *this )
```

<a id="sym-1955784"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8844 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 & VULKAN_HPP_NAMESPACE::AttachmentDescription2::setFlags(AttachmentDescriptionFlags flags_)
```

Границы Ctags · строки 8844–8848

```
8846 Записывает в flags значение flags_
8847 Возвращает *this
```

<a id="sym-1955785"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8850 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 && VULKAN_HPP_NAMESPACE::AttachmentDescription2::setFlags(AttachmentDescriptionFlags flags_)
```

Границы Ctags · строки 8850–8854

```
8852 Записывает в flags значение flags_
8853 Возвращает std::move( *this )
```

<a id="sym-1955786"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8856 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 & VULKAN_HPP_NAMESPACE::AttachmentDescription2::setFormat(Format format_)
```

Границы Ctags · строки 8856–8860

```
8858 Записывает в format значение format_
8859 Возвращает *this
```

<a id="sym-1955787"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8862 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 && VULKAN_HPP_NAMESPACE::AttachmentDescription2::setFormat(Format format_)
```

Границы Ctags · строки 8862–8866

```
8864 Записывает в format значение format_
8865 Возвращает std::move( *this )
```

<a id="sym-1955788"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setSamples

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8868 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 & VULKAN_HPP_NAMESPACE::AttachmentDescription2::setSamples(SampleCountFlagBits samples_)
```

Границы Ctags · строки 8868–8872

```
8870 Записывает в samples значение samples_
8871 Возвращает *this
```

<a id="sym-1955789"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setSamples

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8874 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 && VULKAN_HPP_NAMESPACE::AttachmentDescription2::setSamples(SampleCountFlagBits samples_)
```

Границы Ctags · строки 8874–8878

```
8876 Записывает в samples значение samples_
8877 Возвращает std::move( *this )
```

<a id="sym-1955790"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setLoadOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8880 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 & VULKAN_HPP_NAMESPACE::AttachmentDescription2::setLoadOp(AttachmentLoadOp loadOp_)
```

Границы Ctags · строки 8880–8884

```
8882 Записывает в loadOp значение loadOp_
8883 Возвращает *this
```

<a id="sym-1955791"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setLoadOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8886 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 && VULKAN_HPP_NAMESPACE::AttachmentDescription2::setLoadOp(AttachmentLoadOp loadOp_)
```

Границы Ctags · строки 8886–8890

```
8888 Записывает в loadOp значение loadOp_
8889 Возвращает std::move( *this )
```

<a id="sym-1955792"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setStoreOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8892 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 & VULKAN_HPP_NAMESPACE::AttachmentDescription2::setStoreOp(AttachmentStoreOp storeOp_)
```

Границы Ctags · строки 8892–8896

```
8894 Записывает в storeOp значение storeOp_
8895 Возвращает *this
```

<a id="sym-1955793"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setStoreOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8898 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 && VULKAN_HPP_NAMESPACE::AttachmentDescription2::setStoreOp(AttachmentStoreOp storeOp_)
```

Границы Ctags · строки 8898–8902

```
8900 Записывает в storeOp значение storeOp_
8901 Возвращает std::move( *this )
```

<a id="sym-1955794"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setStencilLoadOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8904 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 & VULKAN_HPP_NAMESPACE::AttachmentDescription2::setStencilLoadOp(AttachmentLoadOp stencilLoadOp_)
```

Границы Ctags · строки 8904–8908

```
8906 Записывает в stencilLoadOp значение stencilLoadOp_
8907 Возвращает *this
```

<a id="sym-1955795"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setStencilLoadOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8910 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 && VULKAN_HPP_NAMESPACE::AttachmentDescription2::setStencilLoadOp(AttachmentLoadOp stencilLoadOp_)
```

Границы Ctags · строки 8910–8914

```
8912 Записывает в stencilLoadOp значение stencilLoadOp_
8913 Возвращает std::move( *this )
```

<a id="sym-1955796"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setStencilStoreOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8916 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 & VULKAN_HPP_NAMESPACE::AttachmentDescription2::setStencilStoreOp(AttachmentStoreOp stencilStoreOp_)
```

Границы Ctags · строки 8916–8920

```
8918 Записывает в stencilStoreOp значение stencilStoreOp_
8919 Возвращает *this
```

<a id="sym-1955797"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setStencilStoreOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8922 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 && VULKAN_HPP_NAMESPACE::AttachmentDescription2::setStencilStoreOp(AttachmentStoreOp stencilStoreOp_)
```

Границы Ctags · строки 8922–8926

```
8924 Записывает в stencilStoreOp значение stencilStoreOp_
8925 Возвращает std::move( *this )
```

<a id="sym-1955798"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setInitialLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8928 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 & VULKAN_HPP_NAMESPACE::AttachmentDescription2::setInitialLayout(ImageLayout initialLayout_)
```

Границы Ctags · строки 8928–8932

```
8930 Записывает в initialLayout значение initialLayout_
8931 Возвращает *this
```

<a id="sym-1955799"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setInitialLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8934 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 && VULKAN_HPP_NAMESPACE::AttachmentDescription2::setInitialLayout(ImageLayout initialLayout_)
```

Границы Ctags · строки 8934–8938

```
8936 Записывает в initialLayout значение initialLayout_
8937 Возвращает std::move( *this )
```

<a id="sym-1955800"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setFinalLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8940 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 & VULKAN_HPP_NAMESPACE::AttachmentDescription2::setFinalLayout(ImageLayout finalLayout_)
```

Границы Ctags · строки 8940–8944

```
8942 Записывает в finalLayout значение finalLayout_
8943 Возвращает *this
```

<a id="sym-1955801"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::setFinalLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8946 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescription2 && VULKAN_HPP_NAMESPACE::AttachmentDescription2::setFinalLayout(ImageLayout finalLayout_)
```

Границы Ctags · строки 8946–8950

```
8948 Записывает в finalLayout значение finalLayout_
8949 Возвращает std::move( *this )
```

<a id="sym-1955802"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator VkAttachmentDescription2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8953 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator VkAttachmentDescription2 const&() const
```

Границы Ctags · строки 8953–8956

```
8955 Возвращает *reinterpret_cast<const VkAttachmentDescription2 *>( this )
```

<a id="sym-1955803"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator VkAttachmentDescription2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8958 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator VkAttachmentDescription2&()
```

Границы Ctags · строки 8958–8961

```
8960 Возвращает *reinterpret_cast<VkAttachmentDescription2 *>( this )
```

<a id="sym-1955804"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator VkAttachmentDescription2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8963 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator VkAttachmentDescription2 const*() const
```

Границы Ctags · строки 8963–8966

```
8965 Возвращает reinterpret_cast<const VkAttachmentDescription2 *>( this )
```

<a id="sym-1955805"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator VkAttachmentDescription2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8968 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator VkAttachmentDescription2*()
```

Границы Ctags · строки 8968–8971

```
8970 Возвращает reinterpret_cast<VkAttachmentDescription2 *>( this )
```

<a id="sym-1955806"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8985 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescription2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, format, samples, loadOp, storeOp, stencilLoadOp, stencilStoreOp, initialLayout, finalLayout . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8985–8988

```
8987 Возвращает std::tie( sType, pNext, flags, format, samples, loadOp, storeOp, stencilLoadOp, stencilStoreOp, initialLayout, finalLayout )
```

<a id="sym-1955807"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8992 · prototype

```
auto VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator <=>(AttachmentDescription2 const &) const
```

Явное объявление · строки 8992–8992

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955808"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 8994 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator ==(AttachmentDescription2 const & rhs) const
```

AST · строки 8994–9003

```
8996 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
8997   Возвращает this->reflect() == rhs.reflect()
8998   Ветка препроцессора — # else
8999     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( format == rhs.format ) && ( samples == rhs.samples ) && ( loadOp == rhs.loadOp ) && ( storeOp == rhs.storeOp ) && ( stencilLoadOp == rhs.stencilLoadOp ) && ( stencilStoreOp == rhs.stencilStoreOp ) && ( initialLayout == rhs.initialLayout ) && ( finalLayout == rhs.finalLayout )
```

<a id="sym-1955809"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9005 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentDescription2::operator !=(AttachmentDescription2 const & rhs) const
```

AST · строки 9005–9008

```
9007 Возвращает !operator==( rhs )
```

<a id="sym-1955810"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::AttachmentDescriptionStencilLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9051 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::AttachmentDescriptionStencilLayout(ImageLayout stencilInitialLayout_=ImageLayout::eUndefined,ImageLayout stencilFinalLayout_=ImageLayout::eUndefined,void * pNext_=nullptr)
```

Границы Ctags · строки 9051–9058

```
9057 Пустое тело функции.
```

<a id="sym-1955811"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::AttachmentDescriptionStencilLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9060 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::AttachmentDescriptionStencilLayout(AttachmentDescriptionStencilLayout const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955812"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::AttachmentDescriptionStencilLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9062 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::AttachmentDescriptionStencilLayout(VkAttachmentDescriptionStencilLayout const & rhs)
```

AST · строки 9062–9065

```
9063 Инициализирует — : AttachmentDescriptionStencilLayout( *reinterpret_cast<AttachmentDescriptionStencilLayout const *>( &rhs ) )
9064 Пустое тело функции.
```

<a id="sym-1955813"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9067 · prototype

```
AttachmentDescriptionStencilLayout & VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator =(AttachmentDescriptionStencilLayout const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955814"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9070 · function

```
AttachmentDescriptionStencilLayout & VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator =(VkAttachmentDescriptionStencilLayout const & rhs)
```

Границы Ctags · строки 9070–9074

```
9072 Записывает в *this значение *reinterpret_cast<AttachmentDescriptionStencilLayout const *>( &rhs )
9073 Возвращает *this
```

<a id="sym-1955815"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9077 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescriptionStencilLayout & VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::setPNext(void * pNext_)
```

Границы Ctags · строки 9077–9081

```
9079 Записывает в pNext значение pNext_
9080 Возвращает *this
```

<a id="sym-1955816"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9083 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescriptionStencilLayout && VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::setPNext(void * pNext_)
```

Границы Ctags · строки 9083–9087

```
9085 Записывает в pNext значение pNext_
9086 Возвращает std::move( *this )
```

<a id="sym-1955817"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::setStencilInitialLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9089 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescriptionStencilLayout & VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::setStencilInitialLayout(ImageLayout stencilInitialLayout_)
```

Границы Ctags · строки 9089–9093

```
9091 Записывает в stencilInitialLayout значение stencilInitialLayout_
9092 Возвращает *this
```

<a id="sym-1955818"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::setStencilInitialLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9095 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescriptionStencilLayout && VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::setStencilInitialLayout(ImageLayout stencilInitialLayout_)
```

Границы Ctags · строки 9095–9099

```
9097 Записывает в stencilInitialLayout значение stencilInitialLayout_
9098 Возвращает std::move( *this )
```

<a id="sym-1955819"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::setStencilFinalLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9101 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescriptionStencilLayout & VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::setStencilFinalLayout(ImageLayout stencilFinalLayout_)
```

Границы Ctags · строки 9101–9105

```
9103 Записывает в stencilFinalLayout значение stencilFinalLayout_
9104 Возвращает *this
```

<a id="sym-1955820"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::setStencilFinalLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9107 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentDescriptionStencilLayout && VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::setStencilFinalLayout(ImageLayout stencilFinalLayout_)
```

Границы Ctags · строки 9107–9111

```
9109 Записывает в stencilFinalLayout значение stencilFinalLayout_
9110 Возвращает std::move( *this )
```

<a id="sym-1955821"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator VkAttachmentDescriptionStencilLayout const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9114 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator VkAttachmentDescriptionStencilLayout const&() const
```

Границы Ctags · строки 9114–9117

```
9116 Возвращает *reinterpret_cast<const VkAttachmentDescriptionStencilLayout *>( this )
```

<a id="sym-1955822"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator VkAttachmentDescriptionStencilLayout&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9119 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator VkAttachmentDescriptionStencilLayout&()
```

Границы Ctags · строки 9119–9122

```
9121 Возвращает *reinterpret_cast<VkAttachmentDescriptionStencilLayout *>( this )
```

<a id="sym-1955823"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator VkAttachmentDescriptionStencilLayout const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9124 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator VkAttachmentDescriptionStencilLayout const*() const
```

Границы Ctags · строки 9124–9127

```
9126 Возвращает reinterpret_cast<const VkAttachmentDescriptionStencilLayout *>( this )
```

<a id="sym-1955824"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator VkAttachmentDescriptionStencilLayout*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9129 · function

```
VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator VkAttachmentDescriptionStencilLayout*()
```

Границы Ctags · строки 9129–9132

```
9131 Возвращает reinterpret_cast<VkAttachmentDescriptionStencilLayout *>( this )
```

<a id="sym-1955825"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9135 · function

```
std::tuple<StructureType const &,void * const &,ImageLayout const &,ImageLayout const &> VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stencilInitialLayout, stencilFinalLayout . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9135–9138

```
9137 Возвращает std::tie( sType, pNext, stencilInitialLayout, stencilFinalLayout )
```

<a id="sym-1955826"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9142 · prototype

```
auto VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator <=>(AttachmentDescriptionStencilLayout const &) const
```

Явное объявление · строки 9142–9142

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955827"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9144 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator ==(AttachmentDescriptionStencilLayout const & rhs) const
```

AST · строки 9144–9152

```
9146 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
9147   Возвращает this->reflect() == rhs.reflect()
9148   Ветка препроцессора — # else
9149     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( stencilInitialLayout == rhs.stencilInitialLayout ) && ( stencilFinalLayout == rhs.stencilFinalLayout )
```

<a id="sym-1955828"></a>

## VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9154 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentDescriptionStencilLayout::operator !=(AttachmentDescriptionStencilLayout const & rhs) const
```

AST · строки 9154–9157

```
9156 Возвращает !operator==( rhs )
```

<a id="sym-1955829"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::AttachmentFeedbackLoopInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9193 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::AttachmentFeedbackLoopInfoEXT(Bool32 feedbackLoopEnable_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 9193–9197

```
9196 Пустое тело функции.
```

<a id="sym-1955830"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::AttachmentFeedbackLoopInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9199 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::AttachmentFeedbackLoopInfoEXT(AttachmentFeedbackLoopInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955831"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::AttachmentFeedbackLoopInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9201 · function

```
VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::AttachmentFeedbackLoopInfoEXT(VkAttachmentFeedbackLoopInfoEXT const & rhs)
```

AST · строки 9201–9204

```
9202 Инициализирует — : AttachmentFeedbackLoopInfoEXT( *reinterpret_cast<AttachmentFeedbackLoopInfoEXT const *>( &rhs ) )
9203 Пустое тело функции.
```

<a id="sym-1955832"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9206 · prototype

```
AttachmentFeedbackLoopInfoEXT & VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator =(AttachmentFeedbackLoopInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955833"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9209 · function

```
AttachmentFeedbackLoopInfoEXT & VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator =(VkAttachmentFeedbackLoopInfoEXT const & rhs)
```

Границы Ctags · строки 9209–9213

```
9211 Записывает в *this значение *reinterpret_cast<AttachmentFeedbackLoopInfoEXT const *>( &rhs )
9212 Возвращает *this
```

<a id="sym-1955834"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9216 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentFeedbackLoopInfoEXT & VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 9216–9220

```
9218 Записывает в pNext значение pNext_
9219 Возвращает *this
```

<a id="sym-1955835"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9222 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentFeedbackLoopInfoEXT && VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 9222–9226

```
9224 Записывает в pNext значение pNext_
9225 Возвращает std::move( *this )
```

<a id="sym-1955836"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::setFeedbackLoopEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9228 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentFeedbackLoopInfoEXT & VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::setFeedbackLoopEnable(Bool32 feedbackLoopEnable_)
```

Границы Ctags · строки 9228–9232

```
9230 Записывает в feedbackLoopEnable значение feedbackLoopEnable_
9231 Возвращает *this
```

<a id="sym-1955837"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::setFeedbackLoopEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9234 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentFeedbackLoopInfoEXT && VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::setFeedbackLoopEnable(Bool32 feedbackLoopEnable_)
```

Границы Ctags · строки 9234–9238

```
9236 Записывает в feedbackLoopEnable значение feedbackLoopEnable_
9237 Возвращает std::move( *this )
```

<a id="sym-1955838"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator VkAttachmentFeedbackLoopInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9241 · function

```
VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator VkAttachmentFeedbackLoopInfoEXT const&() const
```

Границы Ctags · строки 9241–9244

```
9243 Возвращает *reinterpret_cast<const VkAttachmentFeedbackLoopInfoEXT *>( this )
```

<a id="sym-1955839"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator VkAttachmentFeedbackLoopInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9246 · function

```
VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator VkAttachmentFeedbackLoopInfoEXT&()
```

Границы Ctags · строки 9246–9249

```
9248 Возвращает *reinterpret_cast<VkAttachmentFeedbackLoopInfoEXT *>( this )
```

<a id="sym-1955840"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator VkAttachmentFeedbackLoopInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9251 · function

```
VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator VkAttachmentFeedbackLoopInfoEXT const*() const
```

Границы Ctags · строки 9251–9254

```
9253 Возвращает reinterpret_cast<const VkAttachmentFeedbackLoopInfoEXT *>( this )
```

<a id="sym-1955841"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator VkAttachmentFeedbackLoopInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9256 · function

```
VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator VkAttachmentFeedbackLoopInfoEXT*()
```

Границы Ctags · строки 9256–9259

```
9258 Возвращает reinterpret_cast<VkAttachmentFeedbackLoopInfoEXT *>( this )
```

<a id="sym-1955842"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9262 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, feedbackLoopEnable . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9262–9265

```
9264 Возвращает std::tie( sType, pNext, feedbackLoopEnable )
```

<a id="sym-1955843"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9269 · prototype

```
auto VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator <=>(AttachmentFeedbackLoopInfoEXT const &) const
```

Явное объявление · строки 9269–9269

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955844"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9271 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator ==(AttachmentFeedbackLoopInfoEXT const & rhs) const
```

AST · строки 9271–9278

```
9273 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
9274   Возвращает this->reflect() == rhs.reflect()
9275   Ветка препроцессора — # else
9276     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( feedbackLoopEnable == rhs.feedbackLoopEnable )
```

<a id="sym-1955845"></a>

## VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9280 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentFeedbackLoopInfoEXT::operator !=(AttachmentFeedbackLoopInfoEXT const & rhs) const
```

AST · строки 9280–9283

```
9282 Возвращает !operator==( rhs )
```

<a id="sym-1955846"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::AttachmentReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9312 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentReference::AttachmentReference(uint32_t attachment_={},ImageLayout layout_=ImageLayout::eUndefined)
```

Границы Ctags · строки 9312–9316

```
9315 Пустое тело функции.
```

<a id="sym-1955847"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::AttachmentReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9318 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentReference::AttachmentReference(AttachmentReference const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955848"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::AttachmentReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9320 · function

```
VULKAN_HPP_NAMESPACE::AttachmentReference::AttachmentReference(VkAttachmentReference const & rhs)
```

AST · строки 9320–9322

```
9320 Инициализирует — : AttachmentReference( *reinterpret_cast<AttachmentReference const *>( &rhs ) )
9321 Пустое тело функции.
```

<a id="sym-1955849"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9324 · prototype

```
AttachmentReference & VULKAN_HPP_NAMESPACE::AttachmentReference::operator =(AttachmentReference const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955850"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9327 · function

```
AttachmentReference & VULKAN_HPP_NAMESPACE::AttachmentReference::operator =(VkAttachmentReference const & rhs)
```

Границы Ctags · строки 9327–9331

```
9329 Записывает в *this значение *reinterpret_cast<AttachmentReference const *>( &rhs )
9330 Возвращает *this
```

<a id="sym-1955851"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::setAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9334 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentReference & VULKAN_HPP_NAMESPACE::AttachmentReference::setAttachment(uint32_t attachment_)
```

Границы Ctags · строки 9334–9338

```
9336 Записывает в attachment значение attachment_
9337 Возвращает *this
```

<a id="sym-1955852"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::setAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9340 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentReference && VULKAN_HPP_NAMESPACE::AttachmentReference::setAttachment(uint32_t attachment_)
```

Границы Ctags · строки 9340–9344

```
9342 Записывает в attachment значение attachment_
9343 Возвращает std::move( *this )
```

<a id="sym-1955853"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9346 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentReference & VULKAN_HPP_NAMESPACE::AttachmentReference::setLayout(ImageLayout layout_)
```

Границы Ctags · строки 9346–9350

```
9348 Записывает в layout значение layout_
9349 Возвращает *this
```

<a id="sym-1955854"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9352 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentReference && VULKAN_HPP_NAMESPACE::AttachmentReference::setLayout(ImageLayout layout_)
```

Границы Ctags · строки 9352–9356

```
9354 Записывает в layout значение layout_
9355 Возвращает std::move( *this )
```

<a id="sym-1955855"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::operator VkAttachmentReference const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9359 · function

```
VULKAN_HPP_NAMESPACE::AttachmentReference::operator VkAttachmentReference const&() const
```

Границы Ctags · строки 9359–9362

```
9361 Возвращает *reinterpret_cast<const VkAttachmentReference *>( this )
```

<a id="sym-1955856"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::operator VkAttachmentReference&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9364 · function

```
VULKAN_HPP_NAMESPACE::AttachmentReference::operator VkAttachmentReference&()
```

Границы Ctags · строки 9364–9367

```
9366 Возвращает *reinterpret_cast<VkAttachmentReference *>( this )
```

<a id="sym-1955857"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::operator VkAttachmentReference const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9369 · function

```
VULKAN_HPP_NAMESPACE::AttachmentReference::operator VkAttachmentReference const*() const
```

Границы Ctags · строки 9369–9372

```
9371 Возвращает reinterpret_cast<const VkAttachmentReference *>( this )
```

<a id="sym-1955858"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::operator VkAttachmentReference*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9374 · function

```
VULKAN_HPP_NAMESPACE::AttachmentReference::operator VkAttachmentReference*()
```

Границы Ctags · строки 9374–9377

```
9376 Возвращает reinterpret_cast<VkAttachmentReference *>( this )
```

<a id="sym-1955859"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9380 · function

```
std::tuple<uint32_t const &,ImageLayout const &> VULKAN_HPP_NAMESPACE::AttachmentReference::reflect() const
```

Возвращает результат std::tie с аргументами  attachment, layout . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9380–9383

```
9382 Возвращает std::tie( attachment, layout )
```

<a id="sym-1955860"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9387 · prototype

```
auto VULKAN_HPP_NAMESPACE::AttachmentReference::operator <=>(AttachmentReference const &) const
```

Явное объявление · строки 9387–9387

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955861"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9389 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentReference::operator ==(AttachmentReference const & rhs) const
```

AST · строки 9389–9396

```
9391 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
9392   Возвращает this->reflect() == rhs.reflect()
9393   Ветка препроцессора — # else
9394     Возвращает ( attachment == rhs.attachment ) && ( layout == rhs.layout )
```

<a id="sym-1955862"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9398 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentReference::operator !=(AttachmentReference const & rhs) const
```

AST · строки 9398–9401

```
9400 Возвращает !operator==( rhs )
```

<a id="sym-1955863"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::AttachmentReference2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9426 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentReference2::AttachmentReference2(uint32_t attachment_={},ImageLayout layout_=ImageLayout::eUndefined,ImageAspectFlags aspectMask_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 9426–9435

```
9434 Пустое тело функции.
```

<a id="sym-1955864"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::AttachmentReference2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9437 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentReference2::AttachmentReference2(AttachmentReference2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955865"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::AttachmentReference2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9439 · function

```
VULKAN_HPP_NAMESPACE::AttachmentReference2::AttachmentReference2(VkAttachmentReference2 const & rhs)
```

AST · строки 9439–9442

```
9440 Инициализирует — : AttachmentReference2( *reinterpret_cast<AttachmentReference2 const *>( &rhs ) )
9441 Пустое тело функции.
```

<a id="sym-1955866"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9444 · prototype

```
AttachmentReference2 & VULKAN_HPP_NAMESPACE::AttachmentReference2::operator =(AttachmentReference2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955867"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9447 · function

```
AttachmentReference2 & VULKAN_HPP_NAMESPACE::AttachmentReference2::operator =(VkAttachmentReference2 const & rhs)
```

Границы Ctags · строки 9447–9451

```
9449 Записывает в *this значение *reinterpret_cast<AttachmentReference2 const *>( &rhs )
9450 Возвращает *this
```

<a id="sym-1955868"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9454 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentReference2 & VULKAN_HPP_NAMESPACE::AttachmentReference2::setPNext(const void * pNext_)
```

Границы Ctags · строки 9454–9458

```
9456 Записывает в pNext значение pNext_
9457 Возвращает *this
```

<a id="sym-1955869"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9460 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentReference2 && VULKAN_HPP_NAMESPACE::AttachmentReference2::setPNext(const void * pNext_)
```

Границы Ctags · строки 9460–9464

```
9462 Записывает в pNext значение pNext_
9463 Возвращает std::move( *this )
```

<a id="sym-1955870"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::setAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9466 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentReference2 & VULKAN_HPP_NAMESPACE::AttachmentReference2::setAttachment(uint32_t attachment_)
```

Границы Ctags · строки 9466–9470

```
9468 Записывает в attachment значение attachment_
9469 Возвращает *this
```

<a id="sym-1955871"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::setAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9472 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentReference2 && VULKAN_HPP_NAMESPACE::AttachmentReference2::setAttachment(uint32_t attachment_)
```

Границы Ctags · строки 9472–9476

```
9474 Записывает в attachment значение attachment_
9475 Возвращает std::move( *this )
```

<a id="sym-1955872"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9478 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentReference2 & VULKAN_HPP_NAMESPACE::AttachmentReference2::setLayout(ImageLayout layout_)
```

Границы Ctags · строки 9478–9482

```
9480 Записывает в layout значение layout_
9481 Возвращает *this
```

<a id="sym-1955873"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9484 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentReference2 && VULKAN_HPP_NAMESPACE::AttachmentReference2::setLayout(ImageLayout layout_)
```

Границы Ctags · строки 9484–9488

```
9486 Записывает в layout значение layout_
9487 Возвращает std::move( *this )
```

<a id="sym-1955874"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::setAspectMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9490 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentReference2 & VULKAN_HPP_NAMESPACE::AttachmentReference2::setAspectMask(ImageAspectFlags aspectMask_)
```

Границы Ctags · строки 9490–9494

```
9492 Записывает в aspectMask значение aspectMask_
9493 Возвращает *this
```

<a id="sym-1955875"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::setAspectMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9496 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentReference2 && VULKAN_HPP_NAMESPACE::AttachmentReference2::setAspectMask(ImageAspectFlags aspectMask_)
```

Границы Ctags · строки 9496–9500

```
9498 Записывает в aspectMask значение aspectMask_
9499 Возвращает std::move( *this )
```

<a id="sym-1955876"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::operator VkAttachmentReference2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9503 · function

```
VULKAN_HPP_NAMESPACE::AttachmentReference2::operator VkAttachmentReference2 const&() const
```

Границы Ctags · строки 9503–9506

```
9505 Возвращает *reinterpret_cast<const VkAttachmentReference2 *>( this )
```

<a id="sym-1955877"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::operator VkAttachmentReference2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9508 · function

```
VULKAN_HPP_NAMESPACE::AttachmentReference2::operator VkAttachmentReference2&()
```

Границы Ctags · строки 9508–9511

```
9510 Возвращает *reinterpret_cast<VkAttachmentReference2 *>( this )
```

<a id="sym-1955878"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::operator VkAttachmentReference2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9513 · function

```
VULKAN_HPP_NAMESPACE::AttachmentReference2::operator VkAttachmentReference2 const*() const
```

Границы Ctags · строки 9513–9516

```
9515 Возвращает reinterpret_cast<const VkAttachmentReference2 *>( this )
```

<a id="sym-1955879"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::operator VkAttachmentReference2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9518 · function

```
VULKAN_HPP_NAMESPACE::AttachmentReference2::operator VkAttachmentReference2*()
```

Границы Ctags · строки 9518–9521

```
9520 Возвращает reinterpret_cast<VkAttachmentReference2 *>( this )
```

<a id="sym-1955880"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9524 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,ImageLayout const &,ImageAspectFlags const &> VULKAN_HPP_NAMESPACE::AttachmentReference2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, attachment, layout, aspectMask . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9524–9527

```
9526 Возвращает std::tie( sType, pNext, attachment, layout, aspectMask )
```

<a id="sym-1955881"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9531 · prototype

```
auto VULKAN_HPP_NAMESPACE::AttachmentReference2::operator <=>(AttachmentReference2 const &) const
```

Явное объявление · строки 9531–9531

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955882"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9533 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentReference2::operator ==(AttachmentReference2 const & rhs) const
```

AST · строки 9533–9541

```
9535 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
9536   Возвращает this->reflect() == rhs.reflect()
9537   Ветка препроцессора — # else
9538     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( attachment == rhs.attachment ) && ( layout == rhs.layout ) && ( aspectMask == rhs.aspectMask )
```

<a id="sym-1955883"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReference2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9543 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentReference2::operator !=(AttachmentReference2 const & rhs) const
```

AST · строки 9543–9546

```
9545 Возвращает !operator==( rhs )
```

<a id="sym-1955884"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::AttachmentReferenceStencilLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9583 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::AttachmentReferenceStencilLayout(ImageLayout stencilLayout_=ImageLayout::eUndefined,void * pNext_=nullptr)
```

Границы Ctags · строки 9583–9587

```
9586 Пустое тело функции.
```

<a id="sym-1955885"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::AttachmentReferenceStencilLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9589 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::AttachmentReferenceStencilLayout(AttachmentReferenceStencilLayout const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955886"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::AttachmentReferenceStencilLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9591 · function

```
VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::AttachmentReferenceStencilLayout(VkAttachmentReferenceStencilLayout const & rhs)
```

AST · строки 9591–9594

```
9592 Инициализирует — : AttachmentReferenceStencilLayout( *reinterpret_cast<AttachmentReferenceStencilLayout const *>( &rhs ) )
9593 Пустое тело функции.
```

<a id="sym-1955887"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9596 · prototype

```
AttachmentReferenceStencilLayout & VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator =(AttachmentReferenceStencilLayout const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955888"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9599 · function

```
AttachmentReferenceStencilLayout & VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator =(VkAttachmentReferenceStencilLayout const & rhs)
```

Границы Ctags · строки 9599–9603

```
9601 Записывает в *this значение *reinterpret_cast<AttachmentReferenceStencilLayout const *>( &rhs )
9602 Возвращает *this
```

<a id="sym-1955889"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9606 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentReferenceStencilLayout & VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::setPNext(void * pNext_)
```

Границы Ctags · строки 9606–9610

```
9608 Записывает в pNext значение pNext_
9609 Возвращает *this
```

<a id="sym-1955890"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9612 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentReferenceStencilLayout && VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::setPNext(void * pNext_)
```

Границы Ctags · строки 9612–9616

```
9614 Записывает в pNext значение pNext_
9615 Возвращает std::move( *this )
```

<a id="sym-1955891"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::setStencilLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9618 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentReferenceStencilLayout & VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::setStencilLayout(ImageLayout stencilLayout_)
```

Границы Ctags · строки 9618–9622

```
9620 Записывает в stencilLayout значение stencilLayout_
9621 Возвращает *this
```

<a id="sym-1955892"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::setStencilLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9624 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentReferenceStencilLayout && VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::setStencilLayout(ImageLayout stencilLayout_)
```

Границы Ctags · строки 9624–9628

```
9626 Записывает в stencilLayout значение stencilLayout_
9627 Возвращает std::move( *this )
```

<a id="sym-1955893"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator VkAttachmentReferenceStencilLayout const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9631 · function

```
VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator VkAttachmentReferenceStencilLayout const&() const
```

Границы Ctags · строки 9631–9634

```
9633 Возвращает *reinterpret_cast<const VkAttachmentReferenceStencilLayout *>( this )
```

<a id="sym-1955894"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator VkAttachmentReferenceStencilLayout&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9636 · function

```
VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator VkAttachmentReferenceStencilLayout&()
```

Границы Ctags · строки 9636–9639

```
9638 Возвращает *reinterpret_cast<VkAttachmentReferenceStencilLayout *>( this )
```

<a id="sym-1955895"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator VkAttachmentReferenceStencilLayout const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9641 · function

```
VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator VkAttachmentReferenceStencilLayout const*() const
```

Границы Ctags · строки 9641–9644

```
9643 Возвращает reinterpret_cast<const VkAttachmentReferenceStencilLayout *>( this )
```

<a id="sym-1955896"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator VkAttachmentReferenceStencilLayout*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9646 · function

```
VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator VkAttachmentReferenceStencilLayout*()
```

Границы Ctags · строки 9646–9649

```
9648 Возвращает reinterpret_cast<VkAttachmentReferenceStencilLayout *>( this )
```

<a id="sym-1955897"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9652 · function

```
std::tuple<StructureType const &,void * const &,ImageLayout const &> VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stencilLayout . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9652–9655

```
9654 Возвращает std::tie( sType, pNext, stencilLayout )
```

<a id="sym-1955898"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9659 · prototype

```
auto VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator <=>(AttachmentReferenceStencilLayout const &) const
```

Явное объявление · строки 9659–9659

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955899"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9661 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator ==(AttachmentReferenceStencilLayout const & rhs) const
```

AST · строки 9661–9668

```
9663 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
9664   Возвращает this->reflect() == rhs.reflect()
9665   Ветка препроцессора — # else
9666     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( stencilLayout == rhs.stencilLayout )
```

<a id="sym-1955900"></a>

## VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9670 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentReferenceStencilLayout::operator !=(AttachmentReferenceStencilLayout const & rhs) const
```

AST · строки 9670–9673

```
9672 Возвращает !operator==( rhs )
```

<a id="sym-1955901"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::AttachmentSampleCountInfoAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9707 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::AttachmentSampleCountInfoAMD(uint32_t colorAttachmentCount_={},const SampleCountFlagBits * pColorAttachmentSamples_={},SampleCountFlagBits depthStencilAttachmentSamples_=SampleCountFlagBits::e1,const void * pNext_=nullptr)
```

Границы Ctags · строки 9707–9716

```
9715 Пустое тело функции.
```

<a id="sym-1955902"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::AttachmentSampleCountInfoAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9718 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::AttachmentSampleCountInfoAMD(AttachmentSampleCountInfoAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955903"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::AttachmentSampleCountInfoAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9720 · function

```
VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::AttachmentSampleCountInfoAMD(VkAttachmentSampleCountInfoAMD const & rhs)
```

AST · строки 9720–9723

```
9721 Инициализирует — : AttachmentSampleCountInfoAMD( *reinterpret_cast<AttachmentSampleCountInfoAMD const *>( &rhs ) )
9722 Пустое тело функции.
```

<a id="sym-1955904"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::AttachmentSampleCountInfoAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9726 · function

```
VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::AttachmentSampleCountInfoAMD(ArrayProxyNoTemporaries<const SampleCountFlagBits> const & colorAttachmentSamples_,SampleCountFlagBits depthStencilAttachmentSamples_=SampleCountFlagBits::e1,const void * pNext_=nullptr)
```

AST · строки 9726–9734

```
9729 Инициализирует — : pNext( pNext_ ) , colorAttachmentCount( static_cast<uint32_t>( colorAttachmentSamples_.size() ) ) , pColorAttachmentSamples( colorAttachmentSamples_.data() ) , depthStencilAttachmentSamples( depthStencilAttachmentSamples_ )
9733 Пустое тело функции.
```

<a id="sym-1955905"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9737 · prototype

```
AttachmentSampleCountInfoAMD & VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator =(AttachmentSampleCountInfoAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955906"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9740 · function

```
AttachmentSampleCountInfoAMD & VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator =(VkAttachmentSampleCountInfoAMD const & rhs)
```

Границы Ctags · строки 9740–9744

```
9742 Записывает в *this значение *reinterpret_cast<AttachmentSampleCountInfoAMD const *>( &rhs )
9743 Возвращает *this
```

<a id="sym-1955907"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9747 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentSampleCountInfoAMD & VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setPNext(const void * pNext_)
```

Границы Ctags · строки 9747–9751

```
9749 Записывает в pNext значение pNext_
9750 Возвращает *this
```

<a id="sym-1955908"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9753 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentSampleCountInfoAMD && VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setPNext(const void * pNext_)
```

Границы Ctags · строки 9753–9757

```
9755 Записывает в pNext значение pNext_
9756 Возвращает std::move( *this )
```

<a id="sym-1955909"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setColorAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9759 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentSampleCountInfoAMD & VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setColorAttachmentCount(uint32_t colorAttachmentCount_)
```

Границы Ctags · строки 9759–9763

```
9761 Записывает в colorAttachmentCount значение colorAttachmentCount_
9762 Возвращает *this
```

<a id="sym-1955910"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setColorAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9765 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentSampleCountInfoAMD && VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setColorAttachmentCount(uint32_t colorAttachmentCount_)
```

Границы Ctags · строки 9765–9769

```
9767 Записывает в colorAttachmentCount значение colorAttachmentCount_
9768 Возвращает std::move( *this )
```

<a id="sym-1955911"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setPColorAttachmentSamples

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9771 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentSampleCountInfoAMD & VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setPColorAttachmentSamples(const SampleCountFlagBits * pColorAttachmentSamples_)
```

Границы Ctags · строки 9771–9776

```
9774 Записывает в pColorAttachmentSamples значение pColorAttachmentSamples_
9775 Возвращает *this
```

<a id="sym-1955912"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setPColorAttachmentSamples

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9778 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentSampleCountInfoAMD && VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setPColorAttachmentSamples(const SampleCountFlagBits * pColorAttachmentSamples_)
```

Границы Ctags · строки 9778–9783

```
9781 Записывает в pColorAttachmentSamples значение pColorAttachmentSamples_
9782 Возвращает std::move( *this )
```

<a id="sym-1955913"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setColorAttachmentSamples

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9787 · function

```
AttachmentSampleCountInfoAMD & VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setColorAttachmentSamples(ArrayProxyNoTemporaries<const SampleCountFlagBits> const & colorAttachmentSamples_)
```

AST · строки 9787–9792

```
9789 Записывает в colorAttachmentCount значение static_cast<uint32_t>( colorAttachmentSamples_.size() )
9790 Записывает в pColorAttachmentSamples значение colorAttachmentSamples_.data()
9791 Возвращает *this
```

<a id="sym-1955914"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setDepthStencilAttachmentSamples

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9795 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentSampleCountInfoAMD & VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setDepthStencilAttachmentSamples(SampleCountFlagBits depthStencilAttachmentSamples_)
```

Границы Ctags · строки 9795–9800

```
9798 Записывает в depthStencilAttachmentSamples значение depthStencilAttachmentSamples_
9799 Возвращает *this
```

<a id="sym-1955915"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setDepthStencilAttachmentSamples

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9802 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentSampleCountInfoAMD && VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::setDepthStencilAttachmentSamples(SampleCountFlagBits depthStencilAttachmentSamples_)
```

Границы Ctags · строки 9802–9807

```
9805 Записывает в depthStencilAttachmentSamples значение depthStencilAttachmentSamples_
9806 Возвращает std::move( *this )
```

<a id="sym-1955916"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator VkAttachmentSampleCountInfoAMD const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9810 · function

```
VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator VkAttachmentSampleCountInfoAMD const&() const
```

Границы Ctags · строки 9810–9813

```
9812 Возвращает *reinterpret_cast<const VkAttachmentSampleCountInfoAMD *>( this )
```

<a id="sym-1955917"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator VkAttachmentSampleCountInfoAMD&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9815 · function

```
VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator VkAttachmentSampleCountInfoAMD&()
```

Границы Ctags · строки 9815–9818

```
9817 Возвращает *reinterpret_cast<VkAttachmentSampleCountInfoAMD *>( this )
```

<a id="sym-1955918"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator VkAttachmentSampleCountInfoAMD const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9820 · function

```
VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator VkAttachmentSampleCountInfoAMD const*() const
```

Границы Ctags · строки 9820–9823

```
9822 Возвращает reinterpret_cast<const VkAttachmentSampleCountInfoAMD *>( this )
```

<a id="sym-1955919"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator VkAttachmentSampleCountInfoAMD*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9825 · function

```
VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator VkAttachmentSampleCountInfoAMD*()
```

Границы Ctags · строки 9825–9828

```
9827 Возвращает reinterpret_cast<VkAttachmentSampleCountInfoAMD *>( this )
```

<a id="sym-1955920"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9832 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const SampleCountFlagBits * const &,SampleCountFlagBits const &> VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, colorAttachmentCount, pColorAttachmentSamples, depthStencilAttachmentSamples . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9832–9835

```
9834 Возвращает std::tie( sType, pNext, colorAttachmentCount, pColorAttachmentSamples, depthStencilAttachmentSamples )
```

<a id="sym-1955921"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9839 · prototype

```
auto VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator <=>(AttachmentSampleCountInfoAMD const &) const
```

Явное объявление · строки 9839–9839

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955922"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9841 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator ==(AttachmentSampleCountInfoAMD const & rhs) const
```

AST · строки 9841–9849

```
9843 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
9844   Возвращает this->reflect() == rhs.reflect()
9845   Ветка препроцессора — # else
9846     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( colorAttachmentCount == rhs.colorAttachmentCount ) && ( pColorAttachmentSamples == rhs.pColorAttachmentSamples ) && ( depthStencilAttachmentSamples == rhs.depthStencilAttachmentSamples )
```

<a id="sym-1955923"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9851 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentSampleCountInfoAMD::operator !=(AttachmentSampleCountInfoAMD const & rhs) const
```

AST · строки 9851–9854

```
9853 Возвращает !operator==( rhs )
```

<a id="sym-1955924"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::Extent2D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9887 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Extent2D::Extent2D(uint32_t width_={},uint32_t height_={} )
```

Границы Ctags · строки 9887–9891

```
9890 Пустое тело функции.
```

<a id="sym-1955925"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::Extent2D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9893 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Extent2D::Extent2D(Extent2D const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955926"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::Extent2D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9895 · function

```
VULKAN_HPP_NAMESPACE::Extent2D::Extent2D(VkExtent2D const & rhs)
```

AST · строки 9895–9895

```
9895 Инициализирует — : Extent2D( *reinterpret_cast<Extent2D const *>( &rhs ) )
9895 Пустое тело функции.
```

<a id="sym-1955927"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9897 · prototype

```
Extent2D & VULKAN_HPP_NAMESPACE::Extent2D::operator =(Extent2D const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955928"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9900 · function

```
Extent2D & VULKAN_HPP_NAMESPACE::Extent2D::operator =(VkExtent2D const & rhs)
```

Границы Ctags · строки 9900–9904

```
9902 Записывает в *this значение *reinterpret_cast<Extent2D const *>( &rhs )
9903 Возвращает *this
```

<a id="sym-1955929"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::setWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9907 · function

```
VULKAN_HPP_CONSTEXPR_14 Extent2D & VULKAN_HPP_NAMESPACE::Extent2D::setWidth(uint32_t width_)
```

Границы Ctags · строки 9907–9911

```
9909 Записывает в width значение width_
9910 Возвращает *this
```

<a id="sym-1955930"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::setWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9913 · function

```
VULKAN_HPP_CONSTEXPR_14 Extent2D && VULKAN_HPP_NAMESPACE::Extent2D::setWidth(uint32_t width_)
```

Границы Ctags · строки 9913–9917

```
9915 Записывает в width значение width_
9916 Возвращает std::move( *this )
```

<a id="sym-1955931"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::setHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9919 · function

```
VULKAN_HPP_CONSTEXPR_14 Extent2D & VULKAN_HPP_NAMESPACE::Extent2D::setHeight(uint32_t height_)
```

Границы Ctags · строки 9919–9923

```
9921 Записывает в height значение height_
9922 Возвращает *this
```

<a id="sym-1955932"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::setHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9925 · function

```
VULKAN_HPP_CONSTEXPR_14 Extent2D && VULKAN_HPP_NAMESPACE::Extent2D::setHeight(uint32_t height_)
```

Границы Ctags · строки 9925–9929

```
9927 Записывает в height значение height_
9928 Возвращает std::move( *this )
```

<a id="sym-1955933"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::operator VkExtent2D const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9932 · function

```
VULKAN_HPP_NAMESPACE::Extent2D::operator VkExtent2D const&() const
```

Границы Ctags · строки 9932–9935

```
9934 Возвращает *reinterpret_cast<const VkExtent2D *>( this )
```

<a id="sym-1955934"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::operator VkExtent2D&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9937 · function

```
VULKAN_HPP_NAMESPACE::Extent2D::operator VkExtent2D&()
```

Границы Ctags · строки 9937–9940

```
9939 Возвращает *reinterpret_cast<VkExtent2D *>( this )
```

<a id="sym-1955935"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::operator VkExtent2D const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9942 · function

```
VULKAN_HPP_NAMESPACE::Extent2D::operator VkExtent2D const*() const
```

Границы Ctags · строки 9942–9945

```
9944 Возвращает reinterpret_cast<const VkExtent2D *>( this )
```

<a id="sym-1955936"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::operator VkExtent2D*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9947 · function

```
VULKAN_HPP_NAMESPACE::Extent2D::operator VkExtent2D*()
```

Границы Ctags · строки 9947–9950

```
9949 Возвращает reinterpret_cast<VkExtent2D *>( this )
```

<a id="sym-1955937"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9953 · function

```
std::tuple<uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::Extent2D::reflect() const
```

Возвращает результат std::tie с аргументами  width, height . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 9953–9956

```
9955 Возвращает std::tie( width, height )
```

<a id="sym-1955938"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9960 · prototype

```
auto VULKAN_HPP_NAMESPACE::Extent2D::operator <=>(Extent2D const &) const
```

Явное объявление · строки 9960–9960

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955939"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9962 · function

```
bool VULKAN_HPP_NAMESPACE::Extent2D::operator ==(Extent2D const & rhs) const
```

AST · строки 9962–9969

```
9964 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
9965   Возвращает this->reflect() == rhs.reflect()
9966   Ветка препроцессора — # else
9967     Возвращает ( width == rhs.width ) && ( height == rhs.height )
```

<a id="sym-1955940"></a>

## VULKAN_HPP_NAMESPACE::Extent2D::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9971 · function

```
bool VULKAN_HPP_NAMESPACE::Extent2D::operator !=(Extent2D const & rhs) const
```

AST · строки 9971–9974

```
9973 Возвращает !operator==( rhs )
```

<a id="sym-1955941"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::SampleLocationEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 9996 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SampleLocationEXT::SampleLocationEXT(float x_={},float y_={} )
```

Границы Ctags · строки 9996–10000

```
9999 Пустое тело функции.
```

<a id="sym-1955942"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::SampleLocationEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10002 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SampleLocationEXT::SampleLocationEXT(SampleLocationEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955943"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::SampleLocationEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10004 · function

```
VULKAN_HPP_NAMESPACE::SampleLocationEXT::SampleLocationEXT(VkSampleLocationEXT const & rhs)
```

AST · строки 10004–10004

```
10004 Инициализирует — : SampleLocationEXT( *reinterpret_cast<SampleLocationEXT const *>( &rhs ) )
10004 Пустое тело функции.
```

<a id="sym-1955944"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10006 · prototype

```
SampleLocationEXT & VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator =(SampleLocationEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955945"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10009 · function

```
SampleLocationEXT & VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator =(VkSampleLocationEXT const & rhs)
```

Границы Ctags · строки 10009–10013

```
10011 Записывает в *this значение *reinterpret_cast<SampleLocationEXT const *>( &rhs )
10012 Возвращает *this
```

<a id="sym-1955946"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::setX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10016 · function

```
VULKAN_HPP_CONSTEXPR_14 SampleLocationEXT & VULKAN_HPP_NAMESPACE::SampleLocationEXT::setX(float x_)
```

Границы Ctags · строки 10016–10020

```
10018 Записывает в x значение x_
10019 Возвращает *this
```

<a id="sym-1955947"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::setX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10022 · function

```
VULKAN_HPP_CONSTEXPR_14 SampleLocationEXT && VULKAN_HPP_NAMESPACE::SampleLocationEXT::setX(float x_)
```

Границы Ctags · строки 10022–10026

```
10024 Записывает в x значение x_
10025 Возвращает std::move( *this )
```

<a id="sym-1955948"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::setY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10028 · function

```
VULKAN_HPP_CONSTEXPR_14 SampleLocationEXT & VULKAN_HPP_NAMESPACE::SampleLocationEXT::setY(float y_)
```

Границы Ctags · строки 10028–10032

```
10030 Записывает в y значение y_
10031 Возвращает *this
```

<a id="sym-1955949"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::setY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10034 · function

```
VULKAN_HPP_CONSTEXPR_14 SampleLocationEXT && VULKAN_HPP_NAMESPACE::SampleLocationEXT::setY(float y_)
```

Границы Ctags · строки 10034–10038

```
10036 Записывает в y значение y_
10037 Возвращает std::move( *this )
```

<a id="sym-1955950"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator VkSampleLocationEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10041 · function

```
VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator VkSampleLocationEXT const&() const
```

Границы Ctags · строки 10041–10044

```
10043 Возвращает *reinterpret_cast<const VkSampleLocationEXT *>( this )
```

<a id="sym-1955951"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator VkSampleLocationEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10046 · function

```
VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator VkSampleLocationEXT&()
```

Границы Ctags · строки 10046–10049

```
10048 Возвращает *reinterpret_cast<VkSampleLocationEXT *>( this )
```

<a id="sym-1955952"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator VkSampleLocationEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10051 · function

```
VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator VkSampleLocationEXT const*() const
```

Границы Ctags · строки 10051–10054

```
10053 Возвращает reinterpret_cast<const VkSampleLocationEXT *>( this )
```

<a id="sym-1955953"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator VkSampleLocationEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10056 · function

```
VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator VkSampleLocationEXT*()
```

Границы Ctags · строки 10056–10059

```
10058 Возвращает reinterpret_cast<VkSampleLocationEXT *>( this )
```

<a id="sym-1955954"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10062 · function

```
std::tuple<float const &,float const &> VULKAN_HPP_NAMESPACE::SampleLocationEXT::reflect() const
```

Возвращает результат std::tie с аргументами  x, y . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10062–10065

```
10064 Возвращает std::tie( x, y )
```

<a id="sym-1955955"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10069 · prototype

```
auto VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator <=>(SampleLocationEXT const &) const
```

Явное объявление · строки 10069–10069

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955956"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10071 · function

```
bool VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator ==(SampleLocationEXT const & rhs) const
```

AST · строки 10071–10078

```
10073 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
10074   Возвращает this->reflect() == rhs.reflect()
10075   Ветка препроцессора — # else
10076     Возвращает ( x == rhs.x ) && ( y == rhs.y )
```

<a id="sym-1955957"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10080 · function

```
bool VULKAN_HPP_NAMESPACE::SampleLocationEXT::operator !=(SampleLocationEXT const & rhs) const
```

AST · строки 10080–10083

```
10082 Возвращает !operator==( rhs )
```

<a id="sym-1955958"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::SampleLocationsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10108 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::SampleLocationsInfoEXT(SampleCountFlagBits sampleLocationsPerPixel_=SampleCountFlagBits::e1,Extent2D sampleLocationGridSize_={},uint32_t sampleLocationsCount_={},const SampleLocationEXT * pSampleLocations_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 10108–10119

```
10118 Пустое тело функции.
```

<a id="sym-1955959"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::SampleLocationsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10121 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::SampleLocationsInfoEXT(SampleLocationsInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955960"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::SampleLocationsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10123 · function

```
VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::SampleLocationsInfoEXT(VkSampleLocationsInfoEXT const & rhs)
```

AST · строки 10123–10126

```
10124 Инициализирует — : SampleLocationsInfoEXT( *reinterpret_cast<SampleLocationsInfoEXT const *>( &rhs ) )
10125 Пустое тело функции.
```

<a id="sym-1955961"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::SampleLocationsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10129 · function

```
VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::SampleLocationsInfoEXT(SampleCountFlagBits sampleLocationsPerPixel_,Extent2D sampleLocationGridSize_,ArrayProxyNoTemporaries<const SampleLocationEXT> const & sampleLocations_,const void * pNext_=nullptr)
```

AST · строки 10129–10139

```
10133 Инициализирует — : pNext( pNext_ ) , sampleLocationsPerPixel( sampleLocationsPerPixel_ ) , sampleLocationGridSize( sampleLocationGridSize_ ) , sampleLocationsCount( static_cast<uint32_t>( sampleLocations_.size() ) ) , pSampleLocations( sampleLocations_.data() )
10138 Пустое тело функции.
```

<a id="sym-1955962"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10142 · prototype

```
SampleLocationsInfoEXT & VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator =(SampleLocationsInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955963"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10145 · function

```
SampleLocationsInfoEXT & VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator =(VkSampleLocationsInfoEXT const & rhs)
```

Границы Ctags · строки 10145–10149

```
10147 Записывает в *this значение *reinterpret_cast<SampleLocationsInfoEXT const *>( &rhs )
10148 Возвращает *this
```

<a id="sym-1955964"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10152 · function

```
VULKAN_HPP_CONSTEXPR_14 SampleLocationsInfoEXT & VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 10152–10156

```
10154 Записывает в pNext значение pNext_
10155 Возвращает *this
```

<a id="sym-1955965"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10158 · function

```
VULKAN_HPP_CONSTEXPR_14 SampleLocationsInfoEXT && VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 10158–10162

```
10160 Записывает в pNext значение pNext_
10161 Возвращает std::move( *this )
```

<a id="sym-1955966"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setSampleLocationsPerPixel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10164 · function

```
VULKAN_HPP_CONSTEXPR_14 SampleLocationsInfoEXT & VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setSampleLocationsPerPixel(SampleCountFlagBits sampleLocationsPerPixel_)
```

Границы Ctags · строки 10164–10168

```
10166 Записывает в sampleLocationsPerPixel значение sampleLocationsPerPixel_
10167 Возвращает *this
```

<a id="sym-1955967"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setSampleLocationsPerPixel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10170 · function

```
VULKAN_HPP_CONSTEXPR_14 SampleLocationsInfoEXT && VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setSampleLocationsPerPixel(SampleCountFlagBits sampleLocationsPerPixel_)
```

Границы Ctags · строки 10170–10174

```
10172 Записывает в sampleLocationsPerPixel значение sampleLocationsPerPixel_
10173 Возвращает std::move( *this )
```

<a id="sym-1955968"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setSampleLocationGridSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10176 · function

```
VULKAN_HPP_CONSTEXPR_14 SampleLocationsInfoEXT & VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setSampleLocationGridSize(Extent2D const & sampleLocationGridSize_)
```

Границы Ctags · строки 10176–10180

```
10178 Записывает в sampleLocationGridSize значение sampleLocationGridSize_
10179 Возвращает *this
```

<a id="sym-1955969"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setSampleLocationGridSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10182 · function

```
VULKAN_HPP_CONSTEXPR_14 SampleLocationsInfoEXT && VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setSampleLocationGridSize(Extent2D const & sampleLocationGridSize_)
```

Границы Ctags · строки 10182–10186

```
10184 Записывает в sampleLocationGridSize значение sampleLocationGridSize_
10185 Возвращает std::move( *this )
```

<a id="sym-1955970"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setSampleLocationsCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10188 · function

```
VULKAN_HPP_CONSTEXPR_14 SampleLocationsInfoEXT & VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setSampleLocationsCount(uint32_t sampleLocationsCount_)
```

Границы Ctags · строки 10188–10192

```
10190 Записывает в sampleLocationsCount значение sampleLocationsCount_
10191 Возвращает *this
```

<a id="sym-1955971"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setSampleLocationsCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10194 · function

```
VULKAN_HPP_CONSTEXPR_14 SampleLocationsInfoEXT && VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setSampleLocationsCount(uint32_t sampleLocationsCount_)
```

Границы Ctags · строки 10194–10198

```
10196 Записывает в sampleLocationsCount значение sampleLocationsCount_
10197 Возвращает std::move( *this )
```

<a id="sym-1955972"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setPSampleLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10200 · function

```
VULKAN_HPP_CONSTEXPR_14 SampleLocationsInfoEXT & VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setPSampleLocations(const SampleLocationEXT * pSampleLocations_)
```

Границы Ctags · строки 10200–10204

```
10202 Записывает в pSampleLocations значение pSampleLocations_
10203 Возвращает *this
```

<a id="sym-1955973"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setPSampleLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10206 · function

```
VULKAN_HPP_CONSTEXPR_14 SampleLocationsInfoEXT && VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setPSampleLocations(const SampleLocationEXT * pSampleLocations_)
```

Границы Ctags · строки 10206–10210

```
10208 Записывает в pSampleLocations значение pSampleLocations_
10209 Возвращает std::move( *this )
```

<a id="sym-1955974"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setSampleLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10213 · function

```
SampleLocationsInfoEXT & VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::setSampleLocations(ArrayProxyNoTemporaries<const SampleLocationEXT> const & sampleLocations_)
```

Границы Ctags · строки 10213–10218

```
10215 Записывает в sampleLocationsCount значение static_cast<uint32_t>( sampleLocations_.size() )
10216 Записывает в pSampleLocations значение sampleLocations_.data()
10217 Возвращает *this
```

<a id="sym-1955975"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator VkSampleLocationsInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10222 · function

```
VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator VkSampleLocationsInfoEXT const&() const
```

Границы Ctags · строки 10222–10225

```
10224 Возвращает *reinterpret_cast<const VkSampleLocationsInfoEXT *>( this )
```

<a id="sym-1955976"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator VkSampleLocationsInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10227 · function

```
VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator VkSampleLocationsInfoEXT&()
```

Границы Ctags · строки 10227–10230

```
10229 Возвращает *reinterpret_cast<VkSampleLocationsInfoEXT *>( this )
```

<a id="sym-1955977"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator VkSampleLocationsInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10232 · function

```
VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator VkSampleLocationsInfoEXT const*() const
```

Границы Ctags · строки 10232–10235

```
10234 Возвращает reinterpret_cast<const VkSampleLocationsInfoEXT *>( this )
```

<a id="sym-1955978"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator VkSampleLocationsInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10237 · function

```
VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator VkSampleLocationsInfoEXT*()
```

Границы Ctags · строки 10237–10240

```
10239 Возвращает reinterpret_cast<VkSampleLocationsInfoEXT *>( this )
```

<a id="sym-1955979"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10244 · function

```
VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, sampleLocationsPerPixel, sampleLocationGridSize, sampleLocationsCount, pSampleLocations . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10244–10247

```
10246 Возвращает std::tie( sType, pNext, sampleLocationsPerPixel, sampleLocationGridSize, sampleLocationsCount, pSampleLocations )
```

<a id="sym-1955980"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10251 · prototype

```
auto VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator <=>(SampleLocationsInfoEXT const &) const
```

Явное объявление · строки 10251–10251

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955981"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10253 · function

```
bool VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator ==(SampleLocationsInfoEXT const & rhs) const
```

AST · строки 10253–10262

```
10255 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
10256   Возвращает this->reflect() == rhs.reflect()
10257   Ветка препроцессора — # else
10258     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( sampleLocationsPerPixel == rhs.sampleLocationsPerPixel ) && ( sampleLocationGridSize == rhs.sampleLocationGridSize ) && ( sampleLocationsCount == rhs.sampleLocationsCount ) && ( pSampleLocations == rhs.pSampleLocations )
```

<a id="sym-1955982"></a>

## VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10264 · function

```
bool VULKAN_HPP_NAMESPACE::SampleLocationsInfoEXT::operator !=(SampleLocationsInfoEXT const & rhs) const
```

AST · строки 10264–10267

```
10266 Возвращает !operator==( rhs )
```

<a id="sym-1955983"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::AttachmentSampleLocationsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10299 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::AttachmentSampleLocationsEXT(uint32_t attachmentIndex_={},SampleLocationsInfoEXT sampleLocationsInfo_={} )
```

Границы Ctags · строки 10299–10303

```
10302 Пустое тело функции.
```

<a id="sym-1955984"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::AttachmentSampleLocationsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10305 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::AttachmentSampleLocationsEXT(AttachmentSampleLocationsEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955985"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::AttachmentSampleLocationsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10307 · function

```
VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::AttachmentSampleLocationsEXT(VkAttachmentSampleLocationsEXT const & rhs)
```

AST · строки 10307–10310

```
10308 Инициализирует — : AttachmentSampleLocationsEXT( *reinterpret_cast<AttachmentSampleLocationsEXT const *>( &rhs ) )
10309 Пустое тело функции.
```

<a id="sym-1955986"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10312 · prototype

```
AttachmentSampleLocationsEXT & VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator =(AttachmentSampleLocationsEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1955987"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10315 · function

```
AttachmentSampleLocationsEXT & VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator =(VkAttachmentSampleLocationsEXT const & rhs)
```

Границы Ctags · строки 10315–10319

```
10317 Записывает в *this значение *reinterpret_cast<AttachmentSampleLocationsEXT const *>( &rhs )
10318 Возвращает *this
```

<a id="sym-1955988"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::setAttachmentIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10322 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentSampleLocationsEXT & VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::setAttachmentIndex(uint32_t attachmentIndex_)
```

Границы Ctags · строки 10322–10326

```
10324 Записывает в attachmentIndex значение attachmentIndex_
10325 Возвращает *this
```

<a id="sym-1955989"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::setAttachmentIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10328 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentSampleLocationsEXT && VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::setAttachmentIndex(uint32_t attachmentIndex_)
```

Границы Ctags · строки 10328–10332

```
10330 Записывает в attachmentIndex значение attachmentIndex_
10331 Возвращает std::move( *this )
```

<a id="sym-1955990"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::setSampleLocationsInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10334 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentSampleLocationsEXT & VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::setSampleLocationsInfo(SampleLocationsInfoEXT const & sampleLocationsInfo_)
```

Границы Ctags · строки 10334–10338

```
10336 Записывает в sampleLocationsInfo значение sampleLocationsInfo_
10337 Возвращает *this
```

<a id="sym-1955991"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::setSampleLocationsInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10340 · function

```
VULKAN_HPP_CONSTEXPR_14 AttachmentSampleLocationsEXT && VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::setSampleLocationsInfo(SampleLocationsInfoEXT const & sampleLocationsInfo_)
```

Границы Ctags · строки 10340–10344

```
10342 Записывает в sampleLocationsInfo значение sampleLocationsInfo_
10343 Возвращает std::move( *this )
```

<a id="sym-1955992"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator VkAttachmentSampleLocationsEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10347 · function

```
VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator VkAttachmentSampleLocationsEXT const&() const
```

Границы Ctags · строки 10347–10350

```
10349 Возвращает *reinterpret_cast<const VkAttachmentSampleLocationsEXT *>( this )
```

<a id="sym-1955993"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator VkAttachmentSampleLocationsEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10352 · function

```
VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator VkAttachmentSampleLocationsEXT&()
```

Границы Ctags · строки 10352–10355

```
10354 Возвращает *reinterpret_cast<VkAttachmentSampleLocationsEXT *>( this )
```

<a id="sym-1955994"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator VkAttachmentSampleLocationsEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10357 · function

```
VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator VkAttachmentSampleLocationsEXT const*() const
```

Границы Ctags · строки 10357–10360

```
10359 Возвращает reinterpret_cast<const VkAttachmentSampleLocationsEXT *>( this )
```

<a id="sym-1955995"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator VkAttachmentSampleLocationsEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10362 · function

```
VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator VkAttachmentSampleLocationsEXT*()
```

Границы Ctags · строки 10362–10365

```
10364 Возвращает reinterpret_cast<VkAttachmentSampleLocationsEXT *>( this )
```

<a id="sym-1955996"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10368 · function

```
std::tuple<uint32_t const &,SampleLocationsInfoEXT const &> VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::reflect() const
```

Возвращает результат std::tie с аргументами  attachmentIndex, sampleLocationsInfo . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10368–10371

```
10370 Возвращает std::tie( attachmentIndex, sampleLocationsInfo )
```

<a id="sym-1955997"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10375 · prototype

```
auto VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator <=>(AttachmentSampleLocationsEXT const &) const
```

Явное объявление · строки 10375–10375

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1955998"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10377 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator ==(AttachmentSampleLocationsEXT const & rhs) const
```

AST · строки 10377–10384

```
10379 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
10380   Возвращает this->reflect() == rhs.reflect()
10381   Ветка препроцессора — # else
10382     Возвращает ( attachmentIndex == rhs.attachmentIndex ) && ( sampleLocationsInfo == rhs.sampleLocationsInfo )
```

<a id="sym-1955999"></a>

## VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10386 · function

```
bool VULKAN_HPP_NAMESPACE::AttachmentSampleLocationsEXT::operator !=(AttachmentSampleLocationsEXT const & rhs) const
```

AST · строки 10386–10389

```
10388 Возвращает !operator==( rhs )
```

<a id="sym-1956000"></a>

## VULKAN_HPP_NAMESPACE::BaseInStructure::BaseInStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10411 · function

```
VULKAN_HPP_NAMESPACE::BaseInStructure::BaseInStructure(StructureType sType_=StructureType::eApplicationInfo,const struct BaseInStructure * pNext_=nullptr)
```

AST · строки 10411–10415

```
10412 Инициализирует — : sType{ sType_ } , pNext{ pNext_ }
10414 Пустое тело функции.
```

