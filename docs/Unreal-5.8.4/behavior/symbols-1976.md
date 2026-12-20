# Записи 1975001–1976000

[По модулям](README.md) · [Предыдущий том](symbols-1975.md) · [Следующий том](symbols-1977.md)

<a id="sym-1975001"></a>

## VULKAN_HPP_NAMESPACE::ViewportSwizzleNV::operator VkViewportSwizzleNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158737 · function

```
VULKAN_HPP_NAMESPACE::ViewportSwizzleNV::operator VkViewportSwizzleNV const&() const
```

Границы Ctags · строки 158737–158740

```
158739 Возвращает *reinterpret_cast<const VkViewportSwizzleNV *>( this )
```

<a id="sym-1975002"></a>

## VULKAN_HPP_NAMESPACE::ViewportSwizzleNV::operator VkViewportSwizzleNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158742 · function

```
VULKAN_HPP_NAMESPACE::ViewportSwizzleNV::operator VkViewportSwizzleNV&()
```

Границы Ctags · строки 158742–158745

```
158744 Возвращает *reinterpret_cast<VkViewportSwizzleNV *>( this )
```

<a id="sym-1975003"></a>

## VULKAN_HPP_NAMESPACE::ViewportSwizzleNV::operator VkViewportSwizzleNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158747 · function

```
VULKAN_HPP_NAMESPACE::ViewportSwizzleNV::operator VkViewportSwizzleNV const*() const
```

Границы Ctags · строки 158747–158750

```
158749 Возвращает reinterpret_cast<const VkViewportSwizzleNV *>( this )
```

<a id="sym-1975004"></a>

## VULKAN_HPP_NAMESPACE::ViewportSwizzleNV::operator VkViewportSwizzleNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158752 · function

```
VULKAN_HPP_NAMESPACE::ViewportSwizzleNV::operator VkViewportSwizzleNV*()
```

Границы Ctags · строки 158752–158755

```
158754 Возвращает reinterpret_cast<VkViewportSwizzleNV *>( this )
```

<a id="sym-1975005"></a>

## VULKAN_HPP_NAMESPACE::ViewportSwizzleNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158760 · function

```
std::tuple<ViewportCoordinateSwizzleNV const &,ViewportCoordinateSwizzleNV const &,ViewportCoordinateSwizzleNV const &,ViewportCoordinateSwizzleNV const &> VULKAN_HPP_NAMESPACE::ViewportSwizzleNV::reflect() const
```

Возвращает результат std::tie с аргументами  x, y, z, w . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158760–158763

```
158762 Возвращает std::tie( x, y, z, w )
```

<a id="sym-1975006"></a>

## VULKAN_HPP_NAMESPACE::ViewportSwizzleNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158767 · prototype

```
auto VULKAN_HPP_NAMESPACE::ViewportSwizzleNV::operator <=>(ViewportSwizzleNV const &) const
```

Явное объявление · строки 158767–158767

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975007"></a>

## VULKAN_HPP_NAMESPACE::ViewportSwizzleNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158769 · function

```
bool VULKAN_HPP_NAMESPACE::ViewportSwizzleNV::operator ==(ViewportSwizzleNV const & rhs) const
```

AST · строки 158769–158776

```
158771 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
158772   Возвращает this->reflect() == rhs.reflect()
158773   Ветка препроцессора — # else
158774     Возвращает ( x == rhs.x ) && ( y == rhs.y ) && ( z == rhs.z ) && ( w == rhs.w )
```

<a id="sym-1975008"></a>

## VULKAN_HPP_NAMESPACE::ViewportSwizzleNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158778 · function

```
bool VULKAN_HPP_NAMESPACE::ViewportSwizzleNV::operator !=(ViewportSwizzleNV const & rhs) const
```

AST · строки 158778–158781

```
158780 Возвращает !operator==( rhs )
```

<a id="sym-1975009"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::PipelineViewportSwizzleStateCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158809 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::PipelineViewportSwizzleStateCreateInfoNV(PipelineViewportSwizzleStateCreateFlagsNV flags_={},uint32_t viewportCount_={},const ViewportSwizzleNV * pViewportSwizzles_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 158809–158818

```
158817 Пустое тело функции.
```

<a id="sym-1975010"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::PipelineViewportSwizzleStateCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158820 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::PipelineViewportSwizzleStateCreateInfoNV(PipelineViewportSwizzleStateCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975011"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::PipelineViewportSwizzleStateCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158822 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::PipelineViewportSwizzleStateCreateInfoNV(VkPipelineViewportSwizzleStateCreateInfoNV const & rhs)
```

AST · строки 158822–158825

```
158823 Инициализирует — : PipelineViewportSwizzleStateCreateInfoNV( *reinterpret_cast<PipelineViewportSwizzleStateCreateInfoNV const *>( &rhs ) )
158824 Пустое тело функции.
```

<a id="sym-1975012"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::PipelineViewportSwizzleStateCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158828 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::PipelineViewportSwizzleStateCreateInfoNV(PipelineViewportSwizzleStateCreateFlagsNV flags_,ArrayProxyNoTemporaries<const ViewportSwizzleNV> const & viewportSwizzles_,const void * pNext_=nullptr)
```

AST · строки 158828–158833

```
158831 Инициализирует — : pNext( pNext_ ), flags( flags_ ), viewportCount( static_cast<uint32_t>( viewportSwizzles_.size() ) ), pViewportSwizzles( viewportSwizzles_.data() )
158832 Пустое тело функции.
```

<a id="sym-1975013"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158836 · prototype

```
PipelineViewportSwizzleStateCreateInfoNV & VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator =(PipelineViewportSwizzleStateCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975014"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158839 · function

```
PipelineViewportSwizzleStateCreateInfoNV & VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator =(VkPipelineViewportSwizzleStateCreateInfoNV const & rhs)
```

Границы Ctags · строки 158839–158843

```
158841 Записывает в *this значение *reinterpret_cast<PipelineViewportSwizzleStateCreateInfoNV const *>( &rhs )
158842 Возвращает *this
```

<a id="sym-1975015"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158846 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportSwizzleStateCreateInfoNV & VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 158846–158850

```
158848 Записывает в pNext значение pNext_
158849 Возвращает *this
```

<a id="sym-1975016"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158852 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportSwizzleStateCreateInfoNV && VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 158852–158856

```
158854 Записывает в pNext значение pNext_
158855 Возвращает std::move( *this )
```

<a id="sym-1975017"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158858 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportSwizzleStateCreateInfoNV & VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setFlags(PipelineViewportSwizzleStateCreateFlagsNV flags_)
```

Границы Ctags · строки 158858–158862

```
158860 Записывает в flags значение flags_
158861 Возвращает *this
```

<a id="sym-1975018"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158864 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportSwizzleStateCreateInfoNV && VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setFlags(PipelineViewportSwizzleStateCreateFlagsNV flags_)
```

Границы Ctags · строки 158864–158868

```
158866 Записывает в flags значение flags_
158867 Возвращает std::move( *this )
```

<a id="sym-1975019"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setViewportCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158870 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportSwizzleStateCreateInfoNV & VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setViewportCount(uint32_t viewportCount_)
```

Границы Ctags · строки 158870–158874

```
158872 Записывает в viewportCount значение viewportCount_
158873 Возвращает *this
```

<a id="sym-1975020"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setViewportCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158876 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportSwizzleStateCreateInfoNV && VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setViewportCount(uint32_t viewportCount_)
```

Границы Ctags · строки 158876–158880

```
158878 Записывает в viewportCount значение viewportCount_
158879 Возвращает std::move( *this )
```

<a id="sym-1975021"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setPViewportSwizzles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158882 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportSwizzleStateCreateInfoNV & VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setPViewportSwizzles(const ViewportSwizzleNV * pViewportSwizzles_)
```

Границы Ctags · строки 158882–158887

```
158885 Записывает в pViewportSwizzles значение pViewportSwizzles_
158886 Возвращает *this
```

<a id="sym-1975022"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setPViewportSwizzles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158889 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportSwizzleStateCreateInfoNV && VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setPViewportSwizzles(const ViewportSwizzleNV * pViewportSwizzles_)
```

Границы Ctags · строки 158889–158894

```
158892 Записывает в pViewportSwizzles значение pViewportSwizzles_
158893 Возвращает std::move( *this )
```

<a id="sym-1975023"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setViewportSwizzles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158898 · function

```
PipelineViewportSwizzleStateCreateInfoNV & VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::setViewportSwizzles(ArrayProxyNoTemporaries<const ViewportSwizzleNV> const & viewportSwizzles_)
```

AST · строки 158898–158903

```
158900 Записывает в viewportCount значение static_cast<uint32_t>( viewportSwizzles_.size() )
158901 Записывает в pViewportSwizzles значение viewportSwizzles_.data()
158902 Возвращает *this
```

<a id="sym-1975024"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator VkPipelineViewportSwizzleStateCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158907 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator VkPipelineViewportSwizzleStateCreateInfoNV const&() const
```

Границы Ctags · строки 158907–158910

```
158909 Возвращает *reinterpret_cast<const VkPipelineViewportSwizzleStateCreateInfoNV *>( this )
```

<a id="sym-1975025"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator VkPipelineViewportSwizzleStateCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158912 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator VkPipelineViewportSwizzleStateCreateInfoNV&()
```

Границы Ctags · строки 158912–158915

```
158914 Возвращает *reinterpret_cast<VkPipelineViewportSwizzleStateCreateInfoNV *>( this )
```

<a id="sym-1975026"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator VkPipelineViewportSwizzleStateCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158917 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator VkPipelineViewportSwizzleStateCreateInfoNV const*() const
```

Границы Ctags · строки 158917–158920

```
158919 Возвращает reinterpret_cast<const VkPipelineViewportSwizzleStateCreateInfoNV *>( this )
```

<a id="sym-1975027"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator VkPipelineViewportSwizzleStateCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158922 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator VkPipelineViewportSwizzleStateCreateInfoNV*()
```

Границы Ctags · строки 158922–158925

```
158924 Возвращает reinterpret_cast<VkPipelineViewportSwizzleStateCreateInfoNV *>( this )
```

<a id="sym-1975028"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158930 · function

```
std::tuple<StructureType const &,const void * const &,PipelineViewportSwizzleStateCreateFlagsNV const &,uint32_t const &,const ViewportSwizzleNV * const &> VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, viewportCount, pViewportSwizzles . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158930–158933

```
158932 Возвращает std::tie( sType, pNext, flags, viewportCount, pViewportSwizzles )
```

<a id="sym-1975029"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158937 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator <=>(PipelineViewportSwizzleStateCreateInfoNV const &) const
```

Явное объявление · строки 158937–158937

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975030"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158939 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator ==(PipelineViewportSwizzleStateCreateInfoNV const & rhs) const
```

AST · строки 158939–158947

```
158941 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
158942   Возвращает this->reflect() == rhs.reflect()
158943   Ветка препроцессора — # else
158944     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( viewportCount == rhs.viewportCount ) && ( pViewportSwizzles == rhs.pViewportSwizzles )
```

<a id="sym-1975031"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158949 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV::operator !=(PipelineViewportSwizzleStateCreateInfoNV const & rhs) const
```

AST · строки 158949–158952

```
158951 Возвращает !operator==( rhs )
```

<a id="sym-1975032"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::ViewportWScalingNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158983 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ViewportWScalingNV::ViewportWScalingNV(float xcoeff_={},float ycoeff_={} )
```

Границы Ctags · строки 158983–158987

```
158986 Пустое тело функции.
```

<a id="sym-1975033"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::ViewportWScalingNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158989 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ViewportWScalingNV::ViewportWScalingNV(ViewportWScalingNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975034"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::ViewportWScalingNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158991 · function

```
VULKAN_HPP_NAMESPACE::ViewportWScalingNV::ViewportWScalingNV(VkViewportWScalingNV const & rhs)
```

AST · строки 158991–158991

```
158991 Инициализирует — : ViewportWScalingNV( *reinterpret_cast<ViewportWScalingNV const *>( &rhs ) )
158991 Пустое тело функции.
```

<a id="sym-1975035"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158993 · prototype

```
ViewportWScalingNV & VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator =(ViewportWScalingNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975036"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 158996 · function

```
ViewportWScalingNV & VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator =(VkViewportWScalingNV const & rhs)
```

Границы Ctags · строки 158996–159000

```
158998 Записывает в *this значение *reinterpret_cast<ViewportWScalingNV const *>( &rhs )
158999 Возвращает *this
```

<a id="sym-1975037"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::setXcoeff

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159003 · function

```
VULKAN_HPP_CONSTEXPR_14 ViewportWScalingNV & VULKAN_HPP_NAMESPACE::ViewportWScalingNV::setXcoeff(float xcoeff_)
```

Границы Ctags · строки 159003–159007

```
159005 Записывает в xcoeff значение xcoeff_
159006 Возвращает *this
```

<a id="sym-1975038"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::setXcoeff

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159009 · function

```
VULKAN_HPP_CONSTEXPR_14 ViewportWScalingNV && VULKAN_HPP_NAMESPACE::ViewportWScalingNV::setXcoeff(float xcoeff_)
```

Границы Ctags · строки 159009–159013

```
159011 Записывает в xcoeff значение xcoeff_
159012 Возвращает std::move( *this )
```

<a id="sym-1975039"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::setYcoeff

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159015 · function

```
VULKAN_HPP_CONSTEXPR_14 ViewportWScalingNV & VULKAN_HPP_NAMESPACE::ViewportWScalingNV::setYcoeff(float ycoeff_)
```

Границы Ctags · строки 159015–159019

```
159017 Записывает в ycoeff значение ycoeff_
159018 Возвращает *this
```

<a id="sym-1975040"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::setYcoeff

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159021 · function

```
VULKAN_HPP_CONSTEXPR_14 ViewportWScalingNV && VULKAN_HPP_NAMESPACE::ViewportWScalingNV::setYcoeff(float ycoeff_)
```

Границы Ctags · строки 159021–159025

```
159023 Записывает в ycoeff значение ycoeff_
159024 Возвращает std::move( *this )
```

<a id="sym-1975041"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator VkViewportWScalingNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159028 · function

```
VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator VkViewportWScalingNV const&() const
```

Границы Ctags · строки 159028–159031

```
159030 Возвращает *reinterpret_cast<const VkViewportWScalingNV *>( this )
```

<a id="sym-1975042"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator VkViewportWScalingNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159033 · function

```
VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator VkViewportWScalingNV&()
```

Границы Ctags · строки 159033–159036

```
159035 Возвращает *reinterpret_cast<VkViewportWScalingNV *>( this )
```

<a id="sym-1975043"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator VkViewportWScalingNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159038 · function

```
VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator VkViewportWScalingNV const*() const
```

Границы Ctags · строки 159038–159041

```
159040 Возвращает reinterpret_cast<const VkViewportWScalingNV *>( this )
```

<a id="sym-1975044"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator VkViewportWScalingNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159043 · function

```
VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator VkViewportWScalingNV*()
```

Границы Ctags · строки 159043–159046

```
159045 Возвращает reinterpret_cast<VkViewportWScalingNV *>( this )
```

<a id="sym-1975045"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159049 · function

```
std::tuple<float const &,float const &> VULKAN_HPP_NAMESPACE::ViewportWScalingNV::reflect() const
```

Возвращает результат std::tie с аргументами  xcoeff, ycoeff . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 159049–159052

```
159051 Возвращает std::tie( xcoeff, ycoeff )
```

<a id="sym-1975046"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159056 · prototype

```
auto VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator <=>(ViewportWScalingNV const &) const
```

Явное объявление · строки 159056–159056

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975047"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159058 · function

```
bool VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator ==(ViewportWScalingNV const & rhs) const
```

AST · строки 159058–159065

```
159060 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
159061   Возвращает this->reflect() == rhs.reflect()
159062   Ветка препроцессора — # else
159063     Возвращает ( xcoeff == rhs.xcoeff ) && ( ycoeff == rhs.ycoeff )
```

<a id="sym-1975048"></a>

## VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159067 · function

```
bool VULKAN_HPP_NAMESPACE::ViewportWScalingNV::operator !=(ViewportWScalingNV const & rhs) const
```

AST · строки 159067–159070

```
159069 Возвращает !operator==( rhs )
```

<a id="sym-1975049"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::PipelineViewportWScalingStateCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159096 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::PipelineViewportWScalingStateCreateInfoNV(Bool32 viewportWScalingEnable_={},uint32_t viewportCount_={},const ViewportWScalingNV * pViewportWScalings_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 159096–159105

```
159104 Пустое тело функции.
```

<a id="sym-1975050"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::PipelineViewportWScalingStateCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159107 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::PipelineViewportWScalingStateCreateInfoNV(PipelineViewportWScalingStateCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975051"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::PipelineViewportWScalingStateCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159109 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::PipelineViewportWScalingStateCreateInfoNV(VkPipelineViewportWScalingStateCreateInfoNV const & rhs)
```

AST · строки 159109–159112

```
159110 Инициализирует — : PipelineViewportWScalingStateCreateInfoNV( *reinterpret_cast<PipelineViewportWScalingStateCreateInfoNV const *>( &rhs ) )
159111 Пустое тело функции.
```

<a id="sym-1975052"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::PipelineViewportWScalingStateCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159115 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::PipelineViewportWScalingStateCreateInfoNV(Bool32 viewportWScalingEnable_,ArrayProxyNoTemporaries<const ViewportWScalingNV> const & viewportWScalings_,const void * pNext_=nullptr)
```

AST · строки 159115–159123

```
159118 Инициализирует — : pNext( pNext_ ) , viewportWScalingEnable( viewportWScalingEnable_ ) , viewportCount( static_cast<uint32_t>( viewportWScalings_.size() ) ) , pViewportWScalings( viewportWScalings_.data() )
159122 Пустое тело функции.
```

<a id="sym-1975053"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159126 · prototype

```
PipelineViewportWScalingStateCreateInfoNV & VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator =(PipelineViewportWScalingStateCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975054"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159129 · function

```
PipelineViewportWScalingStateCreateInfoNV & VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator =(VkPipelineViewportWScalingStateCreateInfoNV const & rhs)
```

Границы Ctags · строки 159129–159133

```
159131 Записывает в *this значение *reinterpret_cast<PipelineViewportWScalingStateCreateInfoNV const *>( &rhs )
159132 Возвращает *this
```

<a id="sym-1975055"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159136 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportWScalingStateCreateInfoNV & VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 159136–159140

```
159138 Записывает в pNext значение pNext_
159139 Возвращает *this
```

<a id="sym-1975056"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159142 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportWScalingStateCreateInfoNV && VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 159142–159146

```
159144 Записывает в pNext значение pNext_
159145 Возвращает std::move( *this )
```

<a id="sym-1975057"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setViewportWScalingEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159148 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportWScalingStateCreateInfoNV & VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setViewportWScalingEnable(Bool32 viewportWScalingEnable_)
```

Границы Ctags · строки 159148–159152

```
159150 Записывает в viewportWScalingEnable значение viewportWScalingEnable_
159151 Возвращает *this
```

<a id="sym-1975058"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setViewportWScalingEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159154 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportWScalingStateCreateInfoNV && VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setViewportWScalingEnable(Bool32 viewportWScalingEnable_)
```

Границы Ctags · строки 159154–159158

```
159156 Записывает в viewportWScalingEnable значение viewportWScalingEnable_
159157 Возвращает std::move( *this )
```

<a id="sym-1975059"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setViewportCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159160 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportWScalingStateCreateInfoNV & VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setViewportCount(uint32_t viewportCount_)
```

Границы Ctags · строки 159160–159164

```
159162 Записывает в viewportCount значение viewportCount_
159163 Возвращает *this
```

<a id="sym-1975060"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setViewportCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159166 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportWScalingStateCreateInfoNV && VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setViewportCount(uint32_t viewportCount_)
```

Границы Ctags · строки 159166–159170

```
159168 Записывает в viewportCount значение viewportCount_
159169 Возвращает std::move( *this )
```

<a id="sym-1975061"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setPViewportWScalings

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159172 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportWScalingStateCreateInfoNV & VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setPViewportWScalings(const ViewportWScalingNV * pViewportWScalings_)
```

Границы Ctags · строки 159172–159177

```
159175 Записывает в pViewportWScalings значение pViewportWScalings_
159176 Возвращает *this
```

<a id="sym-1975062"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setPViewportWScalings

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159179 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineViewportWScalingStateCreateInfoNV && VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setPViewportWScalings(const ViewportWScalingNV * pViewportWScalings_)
```

Границы Ctags · строки 159179–159184

```
159182 Записывает в pViewportWScalings значение pViewportWScalings_
159183 Возвращает std::move( *this )
```

<a id="sym-1975063"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setViewportWScalings

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159188 · function

```
PipelineViewportWScalingStateCreateInfoNV & VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::setViewportWScalings(ArrayProxyNoTemporaries<const ViewportWScalingNV> const & viewportWScalings_)
```

AST · строки 159188–159193

```
159190 Записывает в viewportCount значение static_cast<uint32_t>( viewportWScalings_.size() )
159191 Записывает в pViewportWScalings значение viewportWScalings_.data()
159192 Возвращает *this
```

<a id="sym-1975064"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator VkPipelineViewportWScalingStateCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159197 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator VkPipelineViewportWScalingStateCreateInfoNV const&() const
```

Границы Ctags · строки 159197–159200

```
159199 Возвращает *reinterpret_cast<const VkPipelineViewportWScalingStateCreateInfoNV *>( this )
```

<a id="sym-1975065"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator VkPipelineViewportWScalingStateCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159202 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator VkPipelineViewportWScalingStateCreateInfoNV&()
```

Границы Ctags · строки 159202–159205

```
159204 Возвращает *reinterpret_cast<VkPipelineViewportWScalingStateCreateInfoNV *>( this )
```

<a id="sym-1975066"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator VkPipelineViewportWScalingStateCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159207 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator VkPipelineViewportWScalingStateCreateInfoNV const*() const
```

Границы Ctags · строки 159207–159210

```
159209 Возвращает reinterpret_cast<const VkPipelineViewportWScalingStateCreateInfoNV *>( this )
```

<a id="sym-1975067"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator VkPipelineViewportWScalingStateCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159212 · function

```
VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator VkPipelineViewportWScalingStateCreateInfoNV*()
```

Границы Ctags · строки 159212–159215

```
159214 Возвращает reinterpret_cast<VkPipelineViewportWScalingStateCreateInfoNV *>( this )
```

<a id="sym-1975068"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159219 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &,uint32_t const &,const ViewportWScalingNV * const &> VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, viewportWScalingEnable, viewportCount, pViewportWScalings . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159219–159222

```
159221 Возвращает std::tie( sType, pNext, viewportWScalingEnable, viewportCount, pViewportWScalings )
```

<a id="sym-1975069"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159226 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator <=>(PipelineViewportWScalingStateCreateInfoNV const &) const
```

Явное объявление · строки 159226–159226

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975070"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159228 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator ==(PipelineViewportWScalingStateCreateInfoNV const & rhs) const
```

AST · строки 159228–159236

```
159230 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
159231   Возвращает this->reflect() == rhs.reflect()
159232   Ветка препроцессора — # else
159233     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( viewportWScalingEnable == rhs.viewportWScalingEnable ) && ( viewportCount == rhs.viewportCount ) && ( pViewportWScalings == rhs.pViewportWScalings )
```

<a id="sym-1975071"></a>

## VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159238 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV::operator !=(PipelineViewportWScalingStateCreateInfoNV const & rhs) const
```

AST · строки 159238–159241

```
159240 Возвращает !operator==( rhs )
```

<a id="sym-1975072"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::PresentFrameTokenGGP

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159276 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::PresentFrameTokenGGP(GgpFrameToken frameToken_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 159276–159280

```
159279 Пустое тело функции.
```

<a id="sym-1975073"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::PresentFrameTokenGGP

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159282 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::PresentFrameTokenGGP(PresentFrameTokenGGP const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975074"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::PresentFrameTokenGGP

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159284 · function

```
VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::PresentFrameTokenGGP(VkPresentFrameTokenGGP const & rhs)
```

AST · строки 159284–159287

```
159285 Инициализирует — : PresentFrameTokenGGP( *reinterpret_cast<PresentFrameTokenGGP const *>( &rhs ) )
159286 Пустое тело функции.
```

<a id="sym-1975075"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159289 · prototype

```
PresentFrameTokenGGP & VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator =(PresentFrameTokenGGP const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975076"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159292 · function

```
PresentFrameTokenGGP & VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator =(VkPresentFrameTokenGGP const & rhs)
```

Границы Ctags · строки 159292–159296

```
159294 Записывает в *this значение *reinterpret_cast<PresentFrameTokenGGP const *>( &rhs )
159295 Возвращает *this
```

<a id="sym-1975077"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159299 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentFrameTokenGGP & VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::setPNext(const void * pNext_)
```

Границы Ctags · строки 159299–159303

```
159301 Записывает в pNext значение pNext_
159302 Возвращает *this
```

<a id="sym-1975078"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159305 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentFrameTokenGGP && VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::setPNext(const void * pNext_)
```

Границы Ctags · строки 159305–159309

```
159307 Записывает в pNext значение pNext_
159308 Возвращает std::move( *this )
```

<a id="sym-1975079"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::setFrameToken

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159311 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentFrameTokenGGP & VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::setFrameToken(GgpFrameToken frameToken_)
```

Границы Ctags · строки 159311–159315

```
159313 Записывает в frameToken значение frameToken_
159314 Возвращает *this
```

<a id="sym-1975080"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::setFrameToken

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159317 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentFrameTokenGGP && VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::setFrameToken(GgpFrameToken frameToken_)
```

Границы Ctags · строки 159317–159321

```
159319 Записывает в frameToken значение frameToken_
159320 Возвращает std::move( *this )
```

<a id="sym-1975081"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator VkPresentFrameTokenGGP const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159324 · function

```
VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator VkPresentFrameTokenGGP const&() const
```

Границы Ctags · строки 159324–159327

```
159326 Возвращает *reinterpret_cast<const VkPresentFrameTokenGGP *>( this )
```

<a id="sym-1975082"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator VkPresentFrameTokenGGP&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159329 · function

```
VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator VkPresentFrameTokenGGP&()
```

Границы Ctags · строки 159329–159332

```
159331 Возвращает *reinterpret_cast<VkPresentFrameTokenGGP *>( this )
```

<a id="sym-1975083"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator VkPresentFrameTokenGGP const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159334 · function

```
VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator VkPresentFrameTokenGGP const*() const
```

Границы Ctags · строки 159334–159337

```
159336 Возвращает reinterpret_cast<const VkPresentFrameTokenGGP *>( this )
```

<a id="sym-1975084"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator VkPresentFrameTokenGGP*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159339 · function

```
VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator VkPresentFrameTokenGGP*()
```

Границы Ctags · строки 159339–159342

```
159341 Возвращает reinterpret_cast<VkPresentFrameTokenGGP *>( this )
```

<a id="sym-1975085"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159345 · function

```
std::tuple<StructureType const &,const void * const &,GgpFrameToken const &> VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, frameToken . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 159345–159348

```
159347 Возвращает std::tie( sType, pNext, frameToken )
```

<a id="sym-1975086"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159352 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator <=>(PresentFrameTokenGGP const & rhs) const
```

AST · строки 159352–159362

```
159354 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
159355   Возвращает cmp
159356 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
159357   Возвращает cmp
159358 Если ( auto cmp = memcmp( &frameToken, &rhs.frameToken, sizeof( GgpFrameToken ) ); cmp != 0 )
159359   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
159361 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1975087"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159365 · function

```
bool VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator ==(PresentFrameTokenGGP const & rhs) const
```

AST · строки 159365–159368

```
159367 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memcmp( &frameToken, &rhs.frameToken, sizeof( GgpFrameToken ) ) == 0 )
```

<a id="sym-1975088"></a>

## VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159370 · function

```
bool VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP::operator !=(PresentFrameTokenGGP const & rhs) const
```

AST · строки 159370–159373

```
159372 Возвращает !operator==( rhs )
```

<a id="sym-1975089"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::PresentId2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159405 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentId2KHR::PresentId2KHR(uint32_t swapchainCount_={},const uint64_t * pPresentIds_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 159405–159410

```
159409 Пустое тело функции.
```

<a id="sym-1975090"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::PresentId2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159412 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentId2KHR::PresentId2KHR(PresentId2KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975091"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::PresentId2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159414 · function

```
VULKAN_HPP_NAMESPACE::PresentId2KHR::PresentId2KHR(VkPresentId2KHR const & rhs)
```

AST · строки 159414–159414

```
159414 Инициализирует — : PresentId2KHR( *reinterpret_cast<PresentId2KHR const *>( &rhs ) )
159414 Пустое тело функции.
```

<a id="sym-1975092"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::PresentId2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159417 · function

```
VULKAN_HPP_NAMESPACE::PresentId2KHR::PresentId2KHR(ArrayProxyNoTemporaries<const uint64_t> const & presentIds_,const void * pNext_=nullptr)
```

AST · строки 159417–159420

```
159418 Инициализирует — : pNext( pNext_ ), swapchainCount( static_cast<uint32_t>( presentIds_.size() ) ), pPresentIds( presentIds_.data() )
159419 Пустое тело функции.
```

<a id="sym-1975093"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159423 · prototype

```
PresentId2KHR & VULKAN_HPP_NAMESPACE::PresentId2KHR::operator =(PresentId2KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975094"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159426 · function

```
PresentId2KHR & VULKAN_HPP_NAMESPACE::PresentId2KHR::operator =(VkPresentId2KHR const & rhs)
```

Границы Ctags · строки 159426–159430

```
159428 Записывает в *this значение *reinterpret_cast<PresentId2KHR const *>( &rhs )
159429 Возвращает *this
```

<a id="sym-1975095"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159433 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentId2KHR & VULKAN_HPP_NAMESPACE::PresentId2KHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 159433–159437

```
159435 Записывает в pNext значение pNext_
159436 Возвращает *this
```

<a id="sym-1975096"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159439 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentId2KHR && VULKAN_HPP_NAMESPACE::PresentId2KHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 159439–159443

```
159441 Записывает в pNext значение pNext_
159442 Возвращает std::move( *this )
```

<a id="sym-1975097"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::setSwapchainCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159445 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentId2KHR & VULKAN_HPP_NAMESPACE::PresentId2KHR::setSwapchainCount(uint32_t swapchainCount_)
```

Границы Ctags · строки 159445–159449

```
159447 Записывает в swapchainCount значение swapchainCount_
159448 Возвращает *this
```

<a id="sym-1975098"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::setSwapchainCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159451 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentId2KHR && VULKAN_HPP_NAMESPACE::PresentId2KHR::setSwapchainCount(uint32_t swapchainCount_)
```

Границы Ctags · строки 159451–159455

```
159453 Записывает в swapchainCount значение swapchainCount_
159454 Возвращает std::move( *this )
```

<a id="sym-1975099"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::setPPresentIds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159457 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentId2KHR & VULKAN_HPP_NAMESPACE::PresentId2KHR::setPPresentIds(const uint64_t * pPresentIds_)
```

Границы Ctags · строки 159457–159461

```
159459 Записывает в pPresentIds значение pPresentIds_
159460 Возвращает *this
```

<a id="sym-1975100"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::setPPresentIds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159463 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentId2KHR && VULKAN_HPP_NAMESPACE::PresentId2KHR::setPPresentIds(const uint64_t * pPresentIds_)
```

Границы Ctags · строки 159463–159467

```
159465 Записывает в pPresentIds значение pPresentIds_
159466 Возвращает std::move( *this )
```

<a id="sym-1975101"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::setPresentIds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159470 · function

```
PresentId2KHR & VULKAN_HPP_NAMESPACE::PresentId2KHR::setPresentIds(ArrayProxyNoTemporaries<const uint64_t> const & presentIds_)
```

Границы Ctags · строки 159470–159475

```
159472 Записывает в swapchainCount значение static_cast<uint32_t>( presentIds_.size() )
159473 Записывает в pPresentIds значение presentIds_.data()
159474 Возвращает *this
```

<a id="sym-1975102"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::operator VkPresentId2KHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159479 · function

```
VULKAN_HPP_NAMESPACE::PresentId2KHR::operator VkPresentId2KHR const&() const
```

Границы Ctags · строки 159479–159482

```
159481 Возвращает *reinterpret_cast<const VkPresentId2KHR *>( this )
```

<a id="sym-1975103"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::operator VkPresentId2KHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159484 · function

```
VULKAN_HPP_NAMESPACE::PresentId2KHR::operator VkPresentId2KHR&()
```

Границы Ctags · строки 159484–159487

```
159486 Возвращает *reinterpret_cast<VkPresentId2KHR *>( this )
```

<a id="sym-1975104"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::operator VkPresentId2KHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159489 · function

```
VULKAN_HPP_NAMESPACE::PresentId2KHR::operator VkPresentId2KHR const*() const
```

Границы Ctags · строки 159489–159492

```
159491 Возвращает reinterpret_cast<const VkPresentId2KHR *>( this )
```

<a id="sym-1975105"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::operator VkPresentId2KHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159494 · function

```
VULKAN_HPP_NAMESPACE::PresentId2KHR::operator VkPresentId2KHR*()
```

Границы Ctags · строки 159494–159497

```
159496 Возвращает reinterpret_cast<VkPresentId2KHR *>( this )
```

<a id="sym-1975106"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159500 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const uint64_t * const &> VULKAN_HPP_NAMESPACE::PresentId2KHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, swapchainCount, pPresentIds . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 159500–159503

```
159502 Возвращает std::tie( sType, pNext, swapchainCount, pPresentIds )
```

<a id="sym-1975107"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159507 · prototype

```
auto VULKAN_HPP_NAMESPACE::PresentId2KHR::operator <=>(PresentId2KHR const &) const
```

Явное объявление · строки 159507–159507

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975108"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159509 · function

```
bool VULKAN_HPP_NAMESPACE::PresentId2KHR::operator ==(PresentId2KHR const & rhs) const
```

AST · строки 159509–159516

```
159511 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
159512   Возвращает this->reflect() == rhs.reflect()
159513   Ветка препроцессора — # else
159514     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( swapchainCount == rhs.swapchainCount ) && ( pPresentIds == rhs.pPresentIds )
```

<a id="sym-1975109"></a>

## VULKAN_HPP_NAMESPACE::PresentId2KHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159518 · function

```
bool VULKAN_HPP_NAMESPACE::PresentId2KHR::operator !=(PresentId2KHR const & rhs) const
```

AST · строки 159518–159521

```
159520 Возвращает !operator==( rhs )
```

<a id="sym-1975110"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::PresentIdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159554 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentIdKHR::PresentIdKHR(uint32_t swapchainCount_={},const uint64_t * pPresentIds_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 159554–159559

```
159558 Пустое тело функции.
```

<a id="sym-1975111"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::PresentIdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159561 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentIdKHR::PresentIdKHR(PresentIdKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975112"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::PresentIdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159563 · function

```
VULKAN_HPP_NAMESPACE::PresentIdKHR::PresentIdKHR(VkPresentIdKHR const & rhs)
```

AST · строки 159563–159563

```
159563 Инициализирует — : PresentIdKHR( *reinterpret_cast<PresentIdKHR const *>( &rhs ) )
159563 Пустое тело функции.
```

<a id="sym-1975113"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::PresentIdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159566 · function

```
VULKAN_HPP_NAMESPACE::PresentIdKHR::PresentIdKHR(ArrayProxyNoTemporaries<const uint64_t> const & presentIds_,const void * pNext_=nullptr)
```

AST · строки 159566–159569

```
159567 Инициализирует — : pNext( pNext_ ), swapchainCount( static_cast<uint32_t>( presentIds_.size() ) ), pPresentIds( presentIds_.data() )
159568 Пустое тело функции.
```

<a id="sym-1975114"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159572 · prototype

```
PresentIdKHR & VULKAN_HPP_NAMESPACE::PresentIdKHR::operator =(PresentIdKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975115"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159575 · function

```
PresentIdKHR & VULKAN_HPP_NAMESPACE::PresentIdKHR::operator =(VkPresentIdKHR const & rhs)
```

Границы Ctags · строки 159575–159579

```
159577 Записывает в *this значение *reinterpret_cast<PresentIdKHR const *>( &rhs )
159578 Возвращает *this
```

<a id="sym-1975116"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159582 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentIdKHR & VULKAN_HPP_NAMESPACE::PresentIdKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 159582–159586

```
159584 Записывает в pNext значение pNext_
159585 Возвращает *this
```

<a id="sym-1975117"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159588 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentIdKHR && VULKAN_HPP_NAMESPACE::PresentIdKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 159588–159592

```
159590 Записывает в pNext значение pNext_
159591 Возвращает std::move( *this )
```

<a id="sym-1975118"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::setSwapchainCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159594 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentIdKHR & VULKAN_HPP_NAMESPACE::PresentIdKHR::setSwapchainCount(uint32_t swapchainCount_)
```

Границы Ctags · строки 159594–159598

```
159596 Записывает в swapchainCount значение swapchainCount_
159597 Возвращает *this
```

<a id="sym-1975119"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::setSwapchainCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159600 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentIdKHR && VULKAN_HPP_NAMESPACE::PresentIdKHR::setSwapchainCount(uint32_t swapchainCount_)
```

Границы Ctags · строки 159600–159604

```
159602 Записывает в swapchainCount значение swapchainCount_
159603 Возвращает std::move( *this )
```

<a id="sym-1975120"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::setPPresentIds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159606 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentIdKHR & VULKAN_HPP_NAMESPACE::PresentIdKHR::setPPresentIds(const uint64_t * pPresentIds_)
```

Границы Ctags · строки 159606–159610

```
159608 Записывает в pPresentIds значение pPresentIds_
159609 Возвращает *this
```

<a id="sym-1975121"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::setPPresentIds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159612 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentIdKHR && VULKAN_HPP_NAMESPACE::PresentIdKHR::setPPresentIds(const uint64_t * pPresentIds_)
```

Границы Ctags · строки 159612–159616

```
159614 Записывает в pPresentIds значение pPresentIds_
159615 Возвращает std::move( *this )
```

<a id="sym-1975122"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::setPresentIds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159619 · function

```
PresentIdKHR & VULKAN_HPP_NAMESPACE::PresentIdKHR::setPresentIds(ArrayProxyNoTemporaries<const uint64_t> const & presentIds_)
```

Границы Ctags · строки 159619–159624

```
159621 Записывает в swapchainCount значение static_cast<uint32_t>( presentIds_.size() )
159622 Записывает в pPresentIds значение presentIds_.data()
159623 Возвращает *this
```

<a id="sym-1975123"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::operator VkPresentIdKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159628 · function

```
VULKAN_HPP_NAMESPACE::PresentIdKHR::operator VkPresentIdKHR const&() const
```

Границы Ctags · строки 159628–159631

```
159630 Возвращает *reinterpret_cast<const VkPresentIdKHR *>( this )
```

<a id="sym-1975124"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::operator VkPresentIdKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159633 · function

```
VULKAN_HPP_NAMESPACE::PresentIdKHR::operator VkPresentIdKHR&()
```

Границы Ctags · строки 159633–159636

```
159635 Возвращает *reinterpret_cast<VkPresentIdKHR *>( this )
```

<a id="sym-1975125"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::operator VkPresentIdKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159638 · function

```
VULKAN_HPP_NAMESPACE::PresentIdKHR::operator VkPresentIdKHR const*() const
```

Границы Ctags · строки 159638–159641

```
159640 Возвращает reinterpret_cast<const VkPresentIdKHR *>( this )
```

<a id="sym-1975126"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::operator VkPresentIdKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159643 · function

```
VULKAN_HPP_NAMESPACE::PresentIdKHR::operator VkPresentIdKHR*()
```

Границы Ctags · строки 159643–159646

```
159645 Возвращает reinterpret_cast<VkPresentIdKHR *>( this )
```

<a id="sym-1975127"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159649 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const uint64_t * const &> VULKAN_HPP_NAMESPACE::PresentIdKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, swapchainCount, pPresentIds . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 159649–159652

```
159651 Возвращает std::tie( sType, pNext, swapchainCount, pPresentIds )
```

<a id="sym-1975128"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159656 · prototype

```
auto VULKAN_HPP_NAMESPACE::PresentIdKHR::operator <=>(PresentIdKHR const &) const
```

Явное объявление · строки 159656–159656

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975129"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159658 · function

```
bool VULKAN_HPP_NAMESPACE::PresentIdKHR::operator ==(PresentIdKHR const & rhs) const
```

AST · строки 159658–159665

```
159660 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
159661   Возвращает this->reflect() == rhs.reflect()
159662   Ветка препроцессора — # else
159663     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( swapchainCount == rhs.swapchainCount ) && ( pPresentIds == rhs.pPresentIds )
```

<a id="sym-1975130"></a>

## VULKAN_HPP_NAMESPACE::PresentIdKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159667 · function

```
bool VULKAN_HPP_NAMESPACE::PresentIdKHR::operator !=(PresentIdKHR const & rhs) const
```

AST · строки 159667–159670

```
159669 Возвращает !operator==( rhs )
```

<a id="sym-1975131"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::PresentInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159703 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentInfoKHR::PresentInfoKHR(uint32_t waitSemaphoreCount_={},const Semaphore * pWaitSemaphores_={},uint32_t swapchainCount_={},const SwapchainKHR * pSwapchains_={},const uint32_t * pImageIndices_={},Result * pResults_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 159703–159718

```
159717 Пустое тело функции.
```

<a id="sym-1975132"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::PresentInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159720 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentInfoKHR::PresentInfoKHR(PresentInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975133"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::PresentInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159722 · function

```
VULKAN_HPP_NAMESPACE::PresentInfoKHR::PresentInfoKHR(VkPresentInfoKHR const & rhs)
```

AST · строки 159722–159722

```
159722 Инициализирует — : PresentInfoKHR( *reinterpret_cast<PresentInfoKHR const *>( &rhs ) )
159722 Пустое тело функции.
```

<a id="sym-1975134"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::PresentInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159725 · function

```
VULKAN_HPP_NAMESPACE::PresentInfoKHR::PresentInfoKHR(ArrayProxyNoTemporaries<const Semaphore> const & waitSemaphores_,ArrayProxyNoTemporaries<const SwapchainKHR> const & swapchains_={},ArrayProxyNoTemporaries<const uint32_t> const & imageIndices_={},ArrayProxyNoTemporaries<Result> const & results_={},const void * pNext_=nullptr)
```

AST · строки 159725–159756

```
159730 Инициализирует — : pNext( pNext_ ) , waitSemaphoreCount( static_cast<uint32_t>( waitSemaphores_.size() ) ) , pWaitSemaphores( waitSemaphores_.data() ) , swapchainCount( static_cast<uint32_t>( swapchains_.size() ) ) , pSwapchains( swapchains_.data() ) , pImageIndices( imageIndices_.data() ) , pResults( results_.data() )
159738 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
159739   Вызывает VULKAN_HPP_ASSERT( swapchains_.size() == imageIndices_.size() )
159740   Вызывает VULKAN_HPP_ASSERT( results_.empty() || ( swapchains_.size() == results_.size() ) )
159741   Вызывает VULKAN_HPP_ASSERT( results_.empty() || ( imageIndices_.size() == results_.size() ) )
159742   Ветка препроцессора — # else
159743     Если ( swapchains_.size() != imageIndices_.size() )
159745       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::PresentInfoKHR::PresentInfoKHR: swapchains_.size() != imageIndices_.size()" );
159747     Если ( !results_.empty() && ( swapchains_.size() != results_.size() ) )
159749       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::PresentInfoKHR::PresentInfoKHR: !results_.empty() && ( swapchains_.size() != results_.size() )" );
159751     Если ( !results_.empty() && ( imageIndices_.size() != results_.size() ) )
159753       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::PresentInfoKHR::PresentInfoKHR: !results_.empty() && ( imageIndices_.size() != results_.size() )" );
```

<a id="sym-1975135"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159759 · prototype

```
PresentInfoKHR & VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator =(PresentInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975136"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159762 · function

```
PresentInfoKHR & VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator =(VkPresentInfoKHR const & rhs)
```

Границы Ctags · строки 159762–159766

```
159764 Записывает в *this значение *reinterpret_cast<PresentInfoKHR const *>( &rhs )
159765 Возвращает *this
```

<a id="sym-1975137"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159769 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentInfoKHR & VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 159769–159773

```
159771 Записывает в pNext значение pNext_
159772 Возвращает *this
```

<a id="sym-1975138"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159775 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentInfoKHR && VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 159775–159779

```
159777 Записывает в pNext значение pNext_
159778 Возвращает std::move( *this )
```

<a id="sym-1975139"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setWaitSemaphoreCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159781 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentInfoKHR & VULKAN_HPP_NAMESPACE::PresentInfoKHR::setWaitSemaphoreCount(uint32_t waitSemaphoreCount_)
```

Границы Ctags · строки 159781–159785

```
159783 Записывает в waitSemaphoreCount значение waitSemaphoreCount_
159784 Возвращает *this
```

<a id="sym-1975140"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setWaitSemaphoreCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159787 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentInfoKHR && VULKAN_HPP_NAMESPACE::PresentInfoKHR::setWaitSemaphoreCount(uint32_t waitSemaphoreCount_)
```

Границы Ctags · строки 159787–159791

```
159789 Записывает в waitSemaphoreCount значение waitSemaphoreCount_
159790 Возвращает std::move( *this )
```

<a id="sym-1975141"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPWaitSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159793 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentInfoKHR & VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPWaitSemaphores(const Semaphore * pWaitSemaphores_)
```

Границы Ctags · строки 159793–159797

```
159795 Записывает в pWaitSemaphores значение pWaitSemaphores_
159796 Возвращает *this
```

<a id="sym-1975142"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPWaitSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159799 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentInfoKHR && VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPWaitSemaphores(const Semaphore * pWaitSemaphores_)
```

Границы Ctags · строки 159799–159803

```
159801 Записывает в pWaitSemaphores значение pWaitSemaphores_
159802 Возвращает std::move( *this )
```

<a id="sym-1975143"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setWaitSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159806 · function

```
PresentInfoKHR & VULKAN_HPP_NAMESPACE::PresentInfoKHR::setWaitSemaphores(ArrayProxyNoTemporaries<const Semaphore> const & waitSemaphores_)
```

Границы Ctags · строки 159806–159811

```
159808 Записывает в waitSemaphoreCount значение static_cast<uint32_t>( waitSemaphores_.size() )
159809 Записывает в pWaitSemaphores значение waitSemaphores_.data()
159810 Возвращает *this
```

<a id="sym-1975144"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setSwapchainCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159814 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentInfoKHR & VULKAN_HPP_NAMESPACE::PresentInfoKHR::setSwapchainCount(uint32_t swapchainCount_)
```

Границы Ctags · строки 159814–159818

```
159816 Записывает в swapchainCount значение swapchainCount_
159817 Возвращает *this
```

<a id="sym-1975145"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setSwapchainCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159820 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentInfoKHR && VULKAN_HPP_NAMESPACE::PresentInfoKHR::setSwapchainCount(uint32_t swapchainCount_)
```

Границы Ctags · строки 159820–159824

```
159822 Записывает в swapchainCount значение swapchainCount_
159823 Возвращает std::move( *this )
```

<a id="sym-1975146"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPSwapchains

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159826 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentInfoKHR & VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPSwapchains(const SwapchainKHR * pSwapchains_)
```

Границы Ctags · строки 159826–159830

```
159828 Записывает в pSwapchains значение pSwapchains_
159829 Возвращает *this
```

<a id="sym-1975147"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPSwapchains

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159832 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentInfoKHR && VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPSwapchains(const SwapchainKHR * pSwapchains_)
```

Границы Ctags · строки 159832–159836

```
159834 Записывает в pSwapchains значение pSwapchains_
159835 Возвращает std::move( *this )
```

<a id="sym-1975148"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setSwapchains

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159839 · function

```
PresentInfoKHR & VULKAN_HPP_NAMESPACE::PresentInfoKHR::setSwapchains(ArrayProxyNoTemporaries<const SwapchainKHR> const & swapchains_)
```

Границы Ctags · строки 159839–159844

```
159841 Записывает в swapchainCount значение static_cast<uint32_t>( swapchains_.size() )
159842 Записывает в pSwapchains значение swapchains_.data()
159843 Возвращает *this
```

<a id="sym-1975149"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPImageIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159847 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentInfoKHR & VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPImageIndices(const uint32_t * pImageIndices_)
```

Границы Ctags · строки 159847–159851

```
159849 Записывает в pImageIndices значение pImageIndices_
159850 Возвращает *this
```

<a id="sym-1975150"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPImageIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159853 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentInfoKHR && VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPImageIndices(const uint32_t * pImageIndices_)
```

Границы Ctags · строки 159853–159857

```
159855 Записывает в pImageIndices значение pImageIndices_
159856 Возвращает std::move( *this )
```

<a id="sym-1975151"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setImageIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159860 · function

```
PresentInfoKHR & VULKAN_HPP_NAMESPACE::PresentInfoKHR::setImageIndices(ArrayProxyNoTemporaries<const uint32_t> const & imageIndices_)
```

Границы Ctags · строки 159860–159865

```
159862 Записывает в swapchainCount значение static_cast<uint32_t>( imageIndices_.size() )
159863 Записывает в pImageIndices значение imageIndices_.data()
159864 Возвращает *this
```

<a id="sym-1975152"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPResults

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159868 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentInfoKHR & VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPResults(Result * pResults_)
```

Границы Ctags · строки 159868–159872

```
159870 Записывает в pResults значение pResults_
159871 Возвращает *this
```

<a id="sym-1975153"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPResults

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159874 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentInfoKHR && VULKAN_HPP_NAMESPACE::PresentInfoKHR::setPResults(Result * pResults_)
```

Границы Ctags · строки 159874–159878

```
159876 Записывает в pResults значение pResults_
159877 Возвращает std::move( *this )
```

<a id="sym-1975154"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::setResults

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159881 · function

```
PresentInfoKHR & VULKAN_HPP_NAMESPACE::PresentInfoKHR::setResults(ArrayProxyNoTemporaries<Result> const & results_)
```

Границы Ctags · строки 159881–159886

```
159883 Записывает в swapchainCount значение static_cast<uint32_t>( results_.size() )
159884 Записывает в pResults значение results_.data()
159885 Возвращает *this
```

<a id="sym-1975155"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator VkPresentInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159890 · function

```
VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator VkPresentInfoKHR const&() const
```

Границы Ctags · строки 159890–159893

```
159892 Возвращает *reinterpret_cast<const VkPresentInfoKHR *>( this )
```

<a id="sym-1975156"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator VkPresentInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159895 · function

```
VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator VkPresentInfoKHR&()
```

Границы Ctags · строки 159895–159898

```
159897 Возвращает *reinterpret_cast<VkPresentInfoKHR *>( this )
```

<a id="sym-1975157"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator VkPresentInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159900 · function

```
VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator VkPresentInfoKHR const*() const
```

Границы Ctags · строки 159900–159903

```
159902 Возвращает reinterpret_cast<const VkPresentInfoKHR *>( this )
```

<a id="sym-1975158"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator VkPresentInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159905 · function

```
VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator VkPresentInfoKHR*()
```

Границы Ctags · строки 159905–159908

```
159907 Возвращает reinterpret_cast<VkPresentInfoKHR *>( this )
```

<a id="sym-1975159"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159919 · function

```
VULKAN_HPP_NAMESPACE::PresentInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, waitSemaphoreCount, pWaitSemaphores, swapchainCount, pSwapchains, pImageIndices, pResults . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159919–159922

```
159921 Возвращает std::tie( sType, pNext, waitSemaphoreCount, pWaitSemaphores, swapchainCount, pSwapchains, pImageIndices, pResults )
```

<a id="sym-1975160"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159926 · prototype

```
auto VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator <=>(PresentInfoKHR const &) const
```

Явное объявление · строки 159926–159926

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975161"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159928 · function

```
bool VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator ==(PresentInfoKHR const & rhs) const
```

AST · строки 159928–159937

```
159930 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
159931   Возвращает this->reflect() == rhs.reflect()
159932   Ветка препроцессора — # else
159933     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( waitSemaphoreCount == rhs.waitSemaphoreCount ) && ( pWaitSemaphores == rhs.pWaitSemaphores ) && ( swapchainCount == rhs.swapchainCount ) && ( pSwapchains == rhs.pSwapchains ) && ( pImageIndices == rhs.pImageIndices ) && ( pResults == rhs.pResults )
```

<a id="sym-1975162"></a>

## VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159939 · function

```
bool VULKAN_HPP_NAMESPACE::PresentInfoKHR::operator !=(PresentInfoKHR const & rhs) const
```

AST · строки 159939–159942

```
159941 Возвращает !operator==( rhs )
```

<a id="sym-1975163"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::RectLayerKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159976 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RectLayerKHR::RectLayerKHR(Offset2D offset_={},Extent2D extent_={},uint32_t layer_={} )
```

Границы Ctags · строки 159976–159981

```
159980 Пустое тело функции.
```

<a id="sym-1975164"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::RectLayerKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159983 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RectLayerKHR::RectLayerKHR(RectLayerKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975165"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::RectLayerKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159985 · function

```
VULKAN_HPP_NAMESPACE::RectLayerKHR::RectLayerKHR(VkRectLayerKHR const & rhs)
```

AST · строки 159985–159985

```
159985 Инициализирует — : RectLayerKHR( *reinterpret_cast<RectLayerKHR const *>( &rhs ) )
159985 Пустое тело функции.
```

<a id="sym-1975166"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::RectLayerKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159987 · function

```
VULKAN_HPP_NAMESPACE::RectLayerKHR::RectLayerKHR(Rect2D const & rect2D,uint32_t layer_={} )
```

AST · строки 159987–159987

```
159987 Инициализирует — : offset( rect2D.offset ), extent( rect2D.extent ), layer( layer_ )
159987 Пустое тело функции.
```

<a id="sym-1975167"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159989 · prototype

```
RectLayerKHR & VULKAN_HPP_NAMESPACE::RectLayerKHR::operator =(RectLayerKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975168"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159992 · function

```
RectLayerKHR & VULKAN_HPP_NAMESPACE::RectLayerKHR::operator =(VkRectLayerKHR const & rhs)
```

Границы Ctags · строки 159992–159996

```
159994 Записывает в *this значение *reinterpret_cast<RectLayerKHR const *>( &rhs )
159995 Возвращает *this
```

<a id="sym-1975169"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 159999 · function

```
VULKAN_HPP_CONSTEXPR_14 RectLayerKHR & VULKAN_HPP_NAMESPACE::RectLayerKHR::setOffset(Offset2D const & offset_)
```

Границы Ctags · строки 159999–160003

```
160001 Записывает в offset значение offset_
160002 Возвращает *this
```

<a id="sym-1975170"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160005 · function

```
VULKAN_HPP_CONSTEXPR_14 RectLayerKHR && VULKAN_HPP_NAMESPACE::RectLayerKHR::setOffset(Offset2D const & offset_)
```

Границы Ctags · строки 160005–160009

```
160007 Записывает в offset значение offset_
160008 Возвращает std::move( *this )
```

<a id="sym-1975171"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::setExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160011 · function

```
VULKAN_HPP_CONSTEXPR_14 RectLayerKHR & VULKAN_HPP_NAMESPACE::RectLayerKHR::setExtent(Extent2D const & extent_)
```

Границы Ctags · строки 160011–160015

```
160013 Записывает в extent значение extent_
160014 Возвращает *this
```

<a id="sym-1975172"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::setExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160017 · function

```
VULKAN_HPP_CONSTEXPR_14 RectLayerKHR && VULKAN_HPP_NAMESPACE::RectLayerKHR::setExtent(Extent2D const & extent_)
```

Границы Ctags · строки 160017–160021

```
160019 Записывает в extent значение extent_
160020 Возвращает std::move( *this )
```

<a id="sym-1975173"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::setLayer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160023 · function

```
VULKAN_HPP_CONSTEXPR_14 RectLayerKHR & VULKAN_HPP_NAMESPACE::RectLayerKHR::setLayer(uint32_t layer_)
```

Границы Ctags · строки 160023–160027

```
160025 Записывает в layer значение layer_
160026 Возвращает *this
```

<a id="sym-1975174"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::setLayer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160029 · function

```
VULKAN_HPP_CONSTEXPR_14 RectLayerKHR && VULKAN_HPP_NAMESPACE::RectLayerKHR::setLayer(uint32_t layer_)
```

Границы Ctags · строки 160029–160033

```
160031 Записывает в layer значение layer_
160032 Возвращает std::move( *this )
```

<a id="sym-1975175"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::operator VkRectLayerKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160036 · function

```
VULKAN_HPP_NAMESPACE::RectLayerKHR::operator VkRectLayerKHR const&() const
```

Границы Ctags · строки 160036–160039

```
160038 Возвращает *reinterpret_cast<const VkRectLayerKHR *>( this )
```

<a id="sym-1975176"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::operator VkRectLayerKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160041 · function

```
VULKAN_HPP_NAMESPACE::RectLayerKHR::operator VkRectLayerKHR&()
```

Границы Ctags · строки 160041–160044

```
160043 Возвращает *reinterpret_cast<VkRectLayerKHR *>( this )
```

<a id="sym-1975177"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::operator VkRectLayerKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160046 · function

```
VULKAN_HPP_NAMESPACE::RectLayerKHR::operator VkRectLayerKHR const*() const
```

Границы Ctags · строки 160046–160049

```
160048 Возвращает reinterpret_cast<const VkRectLayerKHR *>( this )
```

<a id="sym-1975178"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::operator VkRectLayerKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160051 · function

```
VULKAN_HPP_NAMESPACE::RectLayerKHR::operator VkRectLayerKHR*()
```

Границы Ctags · строки 160051–160054

```
160053 Возвращает reinterpret_cast<VkRectLayerKHR *>( this )
```

<a id="sym-1975179"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160057 · function

```
std::tuple<Offset2D const &,Extent2D const &,uint32_t const &> VULKAN_HPP_NAMESPACE::RectLayerKHR::reflect() const
```

Возвращает результат std::tie с аргументами  offset, extent, layer . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 160057–160060

```
160059 Возвращает std::tie( offset, extent, layer )
```

<a id="sym-1975180"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160064 · prototype

```
auto VULKAN_HPP_NAMESPACE::RectLayerKHR::operator <=>(RectLayerKHR const &) const
```

Явное объявление · строки 160064–160064

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975181"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160066 · function

```
bool VULKAN_HPP_NAMESPACE::RectLayerKHR::operator ==(RectLayerKHR const & rhs) const
```

AST · строки 160066–160073

```
160068 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
160069   Возвращает this->reflect() == rhs.reflect()
160070   Ветка препроцессора — # else
160071     Возвращает ( offset == rhs.offset ) && ( extent == rhs.extent ) && ( layer == rhs.layer )
```

<a id="sym-1975182"></a>

## VULKAN_HPP_NAMESPACE::RectLayerKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160075 · function

```
bool VULKAN_HPP_NAMESPACE::RectLayerKHR::operator !=(RectLayerKHR const & rhs) const
```

AST · строки 160075–160078

```
160077 Возвращает !operator==( rhs )
```

<a id="sym-1975183"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::PresentRegionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160101 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentRegionKHR::PresentRegionKHR(uint32_t rectangleCount_={},const RectLayerKHR * pRectangles_={} )
```

Границы Ctags · строки 160101–160105

```
160104 Пустое тело функции.
```

<a id="sym-1975184"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::PresentRegionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160107 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentRegionKHR::PresentRegionKHR(PresentRegionKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975185"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::PresentRegionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160109 · function

```
VULKAN_HPP_NAMESPACE::PresentRegionKHR::PresentRegionKHR(VkPresentRegionKHR const & rhs)
```

AST · строки 160109–160109

```
160109 Инициализирует — : PresentRegionKHR( *reinterpret_cast<PresentRegionKHR const *>( &rhs ) )
160109 Пустое тело функции.
```

<a id="sym-1975186"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::PresentRegionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160112 · function

```
VULKAN_HPP_NAMESPACE::PresentRegionKHR::PresentRegionKHR(ArrayProxyNoTemporaries<const RectLayerKHR> const & rectangles_)
```

AST · строки 160112–160115

```
160113 Инициализирует — : rectangleCount( static_cast<uint32_t>( rectangles_.size() ) ), pRectangles( rectangles_.data() )
160114 Пустое тело функции.
```

<a id="sym-1975187"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160118 · prototype

```
PresentRegionKHR & VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator =(PresentRegionKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975188"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160121 · function

```
PresentRegionKHR & VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator =(VkPresentRegionKHR const & rhs)
```

Границы Ctags · строки 160121–160125

```
160123 Записывает в *this значение *reinterpret_cast<PresentRegionKHR const *>( &rhs )
160124 Возвращает *this
```

<a id="sym-1975189"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::setRectangleCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160128 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentRegionKHR & VULKAN_HPP_NAMESPACE::PresentRegionKHR::setRectangleCount(uint32_t rectangleCount_)
```

Границы Ctags · строки 160128–160132

```
160130 Записывает в rectangleCount значение rectangleCount_
160131 Возвращает *this
```

<a id="sym-1975190"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::setRectangleCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160134 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentRegionKHR && VULKAN_HPP_NAMESPACE::PresentRegionKHR::setRectangleCount(uint32_t rectangleCount_)
```

Границы Ctags · строки 160134–160138

```
160136 Записывает в rectangleCount значение rectangleCount_
160137 Возвращает std::move( *this )
```

<a id="sym-1975191"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::setPRectangles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160140 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentRegionKHR & VULKAN_HPP_NAMESPACE::PresentRegionKHR::setPRectangles(const RectLayerKHR * pRectangles_)
```

Границы Ctags · строки 160140–160144

```
160142 Записывает в pRectangles значение pRectangles_
160143 Возвращает *this
```

<a id="sym-1975192"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::setPRectangles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160146 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentRegionKHR && VULKAN_HPP_NAMESPACE::PresentRegionKHR::setPRectangles(const RectLayerKHR * pRectangles_)
```

Границы Ctags · строки 160146–160150

```
160148 Записывает в pRectangles значение pRectangles_
160149 Возвращает std::move( *this )
```

<a id="sym-1975193"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::setRectangles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160153 · function

```
PresentRegionKHR & VULKAN_HPP_NAMESPACE::PresentRegionKHR::setRectangles(ArrayProxyNoTemporaries<const RectLayerKHR> const & rectangles_)
```

Границы Ctags · строки 160153–160158

```
160155 Записывает в rectangleCount значение static_cast<uint32_t>( rectangles_.size() )
160156 Записывает в pRectangles значение rectangles_.data()
160157 Возвращает *this
```

<a id="sym-1975194"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator VkPresentRegionKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160162 · function

```
VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator VkPresentRegionKHR const&() const
```

Границы Ctags · строки 160162–160165

```
160164 Возвращает *reinterpret_cast<const VkPresentRegionKHR *>( this )
```

<a id="sym-1975195"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator VkPresentRegionKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160167 · function

```
VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator VkPresentRegionKHR&()
```

Границы Ctags · строки 160167–160170

```
160169 Возвращает *reinterpret_cast<VkPresentRegionKHR *>( this )
```

<a id="sym-1975196"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator VkPresentRegionKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160172 · function

```
VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator VkPresentRegionKHR const*() const
```

Границы Ctags · строки 160172–160175

```
160174 Возвращает reinterpret_cast<const VkPresentRegionKHR *>( this )
```

<a id="sym-1975197"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator VkPresentRegionKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160177 · function

```
VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator VkPresentRegionKHR*()
```

Границы Ctags · строки 160177–160180

```
160179 Возвращает reinterpret_cast<VkPresentRegionKHR *>( this )
```

<a id="sym-1975198"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160183 · function

```
std::tuple<uint32_t const &,const RectLayerKHR * const &> VULKAN_HPP_NAMESPACE::PresentRegionKHR::reflect() const
```

Возвращает результат std::tie с аргументами  rectangleCount, pRectangles . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 160183–160186

```
160185 Возвращает std::tie( rectangleCount, pRectangles )
```

<a id="sym-1975199"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160190 · prototype

```
auto VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator <=>(PresentRegionKHR const &) const
```

Явное объявление · строки 160190–160190

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975200"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160192 · function

```
bool VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator ==(PresentRegionKHR const & rhs) const
```

AST · строки 160192–160199

```
160194 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
160195   Возвращает this->reflect() == rhs.reflect()
160196   Ветка препроцессора — # else
160197     Возвращает ( rectangleCount == rhs.rectangleCount ) && ( pRectangles == rhs.pRectangles )
```

<a id="sym-1975201"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160201 · function

```
bool VULKAN_HPP_NAMESPACE::PresentRegionKHR::operator !=(PresentRegionKHR const & rhs) const
```

AST · строки 160201–160204

```
160203 Возвращает !operator==( rhs )
```

<a id="sym-1975202"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::PresentRegionsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160230 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentRegionsKHR::PresentRegionsKHR(uint32_t swapchainCount_={},const PresentRegionKHR * pRegions_={},const void * pNext_=nullptr)
```

AST · строки 160230–160235

```
160231 Инициализирует — : pNext{ pNext_ } , swapchainCount{ swapchainCount_ } , pRegions{ pRegions_ }
160234 Пустое тело функции.
```

<a id="sym-1975203"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::PresentRegionsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160237 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentRegionsKHR::PresentRegionsKHR(PresentRegionsKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975204"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::PresentRegionsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160239 · function

```
VULKAN_HPP_NAMESPACE::PresentRegionsKHR::PresentRegionsKHR(VkPresentRegionsKHR const & rhs)
```

AST · строки 160239–160239

```
160239 Инициализирует — : PresentRegionsKHR( *reinterpret_cast<PresentRegionsKHR const *>( &rhs ) )
160239 Пустое тело функции.
```

<a id="sym-1975205"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::PresentRegionsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160242 · function

```
VULKAN_HPP_NAMESPACE::PresentRegionsKHR::PresentRegionsKHR(ArrayProxyNoTemporaries<const PresentRegionKHR> const & regions_,const void * pNext_=nullptr)
```

AST · строки 160242–160245

```
160243 Инициализирует — : pNext( pNext_ ), swapchainCount( static_cast<uint32_t>( regions_.size() ) ), pRegions( regions_.data() )
160244 Пустое тело функции.
```

<a id="sym-1975206"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160248 · prototype

```
PresentRegionsKHR & VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator =(PresentRegionsKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975207"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160251 · function

```
PresentRegionsKHR & VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator =(VkPresentRegionsKHR const & rhs)
```

Границы Ctags · строки 160251–160255

```
160253 Записывает в *this значение *reinterpret_cast<PresentRegionsKHR const *>( &rhs )
160254 Возвращает *this
```

<a id="sym-1975208"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160258 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentRegionsKHR & VULKAN_HPP_NAMESPACE::PresentRegionsKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 160258–160262

```
160260 Записывает в pNext значение pNext_
160261 Возвращает *this
```

<a id="sym-1975209"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160264 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentRegionsKHR && VULKAN_HPP_NAMESPACE::PresentRegionsKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 160264–160268

```
160266 Записывает в pNext значение pNext_
160267 Возвращает std::move( *this )
```

<a id="sym-1975210"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::setSwapchainCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160270 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentRegionsKHR & VULKAN_HPP_NAMESPACE::PresentRegionsKHR::setSwapchainCount(uint32_t swapchainCount_)
```

Границы Ctags · строки 160270–160274

```
160272 Записывает в swapchainCount значение swapchainCount_
160273 Возвращает *this
```

<a id="sym-1975211"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::setSwapchainCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160276 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentRegionsKHR && VULKAN_HPP_NAMESPACE::PresentRegionsKHR::setSwapchainCount(uint32_t swapchainCount_)
```

Границы Ctags · строки 160276–160280

```
160278 Записывает в swapchainCount значение swapchainCount_
160279 Возвращает std::move( *this )
```

<a id="sym-1975212"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::setPRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160282 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentRegionsKHR & VULKAN_HPP_NAMESPACE::PresentRegionsKHR::setPRegions(const PresentRegionKHR * pRegions_)
```

Границы Ctags · строки 160282–160286

```
160284 Записывает в pRegions значение pRegions_
160285 Возвращает *this
```

<a id="sym-1975213"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::setPRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160288 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentRegionsKHR && VULKAN_HPP_NAMESPACE::PresentRegionsKHR::setPRegions(const PresentRegionKHR * pRegions_)
```

Границы Ctags · строки 160288–160292

```
160290 Записывает в pRegions значение pRegions_
160291 Возвращает std::move( *this )
```

<a id="sym-1975214"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::setRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160295 · function

```
PresentRegionsKHR & VULKAN_HPP_NAMESPACE::PresentRegionsKHR::setRegions(ArrayProxyNoTemporaries<const PresentRegionKHR> const & regions_)
```

Границы Ctags · строки 160295–160300

```
160297 Записывает в swapchainCount значение static_cast<uint32_t>( regions_.size() )
160298 Записывает в pRegions значение regions_.data()
160299 Возвращает *this
```

<a id="sym-1975215"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator VkPresentRegionsKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160304 · function

```
VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator VkPresentRegionsKHR const&() const
```

Границы Ctags · строки 160304–160307

```
160306 Возвращает *reinterpret_cast<const VkPresentRegionsKHR *>( this )
```

<a id="sym-1975216"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator VkPresentRegionsKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160309 · function

```
VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator VkPresentRegionsKHR&()
```

Границы Ctags · строки 160309–160312

```
160311 Возвращает *reinterpret_cast<VkPresentRegionsKHR *>( this )
```

<a id="sym-1975217"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator VkPresentRegionsKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160314 · function

```
VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator VkPresentRegionsKHR const*() const
```

Границы Ctags · строки 160314–160317

```
160316 Возвращает reinterpret_cast<const VkPresentRegionsKHR *>( this )
```

<a id="sym-1975218"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator VkPresentRegionsKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160319 · function

```
VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator VkPresentRegionsKHR*()
```

Границы Ctags · строки 160319–160322

```
160321 Возвращает reinterpret_cast<VkPresentRegionsKHR *>( this )
```

<a id="sym-1975219"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160325 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const PresentRegionKHR * const &> VULKAN_HPP_NAMESPACE::PresentRegionsKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, swapchainCount, pRegions . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 160325–160328

```
160327 Возвращает std::tie( sType, pNext, swapchainCount, pRegions )
```

<a id="sym-1975220"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160332 · prototype

```
auto VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator <=>(PresentRegionsKHR const &) const
```

Явное объявление · строки 160332–160332

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975221"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160334 · function

```
bool VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator ==(PresentRegionsKHR const & rhs) const
```

AST · строки 160334–160341

```
160336 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
160337   Возвращает this->reflect() == rhs.reflect()
160338   Ветка препроцессора — # else
160339     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( swapchainCount == rhs.swapchainCount ) && ( pRegions == rhs.pRegions )
```

<a id="sym-1975222"></a>

## VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160343 · function

```
bool VULKAN_HPP_NAMESPACE::PresentRegionsKHR::operator !=(PresentRegionsKHR const & rhs) const
```

AST · строки 160343–160346

```
160345 Возвращает !operator==( rhs )
```

<a id="sym-1975223"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::PresentTimeGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160376 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::PresentTimeGOOGLE(uint32_t presentID_={},uint64_t desiredPresentTime_={} )
```

Границы Ctags · строки 160376–160380

```
160379 Пустое тело функции.
```

<a id="sym-1975224"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::PresentTimeGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160382 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::PresentTimeGOOGLE(PresentTimeGOOGLE const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975225"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::PresentTimeGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160384 · function

```
VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::PresentTimeGOOGLE(VkPresentTimeGOOGLE const & rhs)
```

AST · строки 160384–160384

```
160384 Инициализирует — : PresentTimeGOOGLE( *reinterpret_cast<PresentTimeGOOGLE const *>( &rhs ) )
160384 Пустое тело функции.
```

<a id="sym-1975226"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160386 · prototype

```
PresentTimeGOOGLE & VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator =(PresentTimeGOOGLE const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975227"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160389 · function

```
PresentTimeGOOGLE & VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator =(VkPresentTimeGOOGLE const & rhs)
```

Границы Ctags · строки 160389–160393

```
160391 Записывает в *this значение *reinterpret_cast<PresentTimeGOOGLE const *>( &rhs )
160392 Возвращает *this
```

<a id="sym-1975228"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::setPresentID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160396 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimeGOOGLE & VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::setPresentID(uint32_t presentID_)
```

Границы Ctags · строки 160396–160400

```
160398 Записывает в presentID значение presentID_
160399 Возвращает *this
```

<a id="sym-1975229"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::setPresentID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160402 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimeGOOGLE && VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::setPresentID(uint32_t presentID_)
```

Границы Ctags · строки 160402–160406

```
160404 Записывает в presentID значение presentID_
160405 Возвращает std::move( *this )
```

<a id="sym-1975230"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::setDesiredPresentTime

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160408 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimeGOOGLE & VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::setDesiredPresentTime(uint64_t desiredPresentTime_)
```

Границы Ctags · строки 160408–160412

```
160410 Записывает в desiredPresentTime значение desiredPresentTime_
160411 Возвращает *this
```

<a id="sym-1975231"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::setDesiredPresentTime

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160414 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimeGOOGLE && VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::setDesiredPresentTime(uint64_t desiredPresentTime_)
```

Границы Ctags · строки 160414–160418

```
160416 Записывает в desiredPresentTime значение desiredPresentTime_
160417 Возвращает std::move( *this )
```

<a id="sym-1975232"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator VkPresentTimeGOOGLE const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160421 · function

```
VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator VkPresentTimeGOOGLE const&() const
```

Границы Ctags · строки 160421–160424

```
160423 Возвращает *reinterpret_cast<const VkPresentTimeGOOGLE *>( this )
```

<a id="sym-1975233"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator VkPresentTimeGOOGLE&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160426 · function

```
VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator VkPresentTimeGOOGLE&()
```

Границы Ctags · строки 160426–160429

```
160428 Возвращает *reinterpret_cast<VkPresentTimeGOOGLE *>( this )
```

<a id="sym-1975234"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator VkPresentTimeGOOGLE const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160431 · function

```
VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator VkPresentTimeGOOGLE const*() const
```

Границы Ctags · строки 160431–160434

```
160433 Возвращает reinterpret_cast<const VkPresentTimeGOOGLE *>( this )
```

<a id="sym-1975235"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator VkPresentTimeGOOGLE*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160436 · function

```
VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator VkPresentTimeGOOGLE*()
```

Границы Ctags · строки 160436–160439

```
160438 Возвращает reinterpret_cast<VkPresentTimeGOOGLE *>( this )
```

<a id="sym-1975236"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160442 · function

```
std::tuple<uint32_t const &,uint64_t const &> VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::reflect() const
```

Возвращает результат std::tie с аргументами  presentID, desiredPresentTime . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 160442–160445

```
160444 Возвращает std::tie( presentID, desiredPresentTime )
```

<a id="sym-1975237"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160449 · prototype

```
auto VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator <=>(PresentTimeGOOGLE const &) const
```

Явное объявление · строки 160449–160449

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975238"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160451 · function

```
bool VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator ==(PresentTimeGOOGLE const & rhs) const
```

AST · строки 160451–160458

```
160453 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
160454   Возвращает this->reflect() == rhs.reflect()
160455   Ветка препроцессора — # else
160456     Возвращает ( presentID == rhs.presentID ) && ( desiredPresentTime == rhs.desiredPresentTime )
```

<a id="sym-1975239"></a>

## VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160460 · function

```
bool VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE::operator !=(PresentTimeGOOGLE const & rhs) const
```

AST · строки 160460–160463

```
160462 Возвращает !operator==( rhs )
```

<a id="sym-1975240"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::PresentTimesInfoGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160489 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::PresentTimesInfoGOOGLE(uint32_t swapchainCount_={},const PresentTimeGOOGLE * pTimes_={},const void * pNext_=nullptr)
```

AST · строки 160489–160494

```
160490 Инициализирует — : pNext{ pNext_ } , swapchainCount{ swapchainCount_ } , pTimes{ pTimes_ }
160493 Пустое тело функции.
```

<a id="sym-1975241"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::PresentTimesInfoGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160496 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::PresentTimesInfoGOOGLE(PresentTimesInfoGOOGLE const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975242"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::PresentTimesInfoGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160498 · function

```
VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::PresentTimesInfoGOOGLE(VkPresentTimesInfoGOOGLE const & rhs)
```

AST · строки 160498–160501

```
160499 Инициализирует — : PresentTimesInfoGOOGLE( *reinterpret_cast<PresentTimesInfoGOOGLE const *>( &rhs ) )
160500 Пустое тело функции.
```

<a id="sym-1975243"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::PresentTimesInfoGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160504 · function

```
VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::PresentTimesInfoGOOGLE(ArrayProxyNoTemporaries<const PresentTimeGOOGLE> const & times_,const void * pNext_=nullptr)
```

AST · строки 160504–160507

```
160505 Инициализирует — : pNext( pNext_ ), swapchainCount( static_cast<uint32_t>( times_.size() ) ), pTimes( times_.data() )
160506 Пустое тело функции.
```

<a id="sym-1975244"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160510 · prototype

```
PresentTimesInfoGOOGLE & VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator =(PresentTimesInfoGOOGLE const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975245"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160513 · function

```
PresentTimesInfoGOOGLE & VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator =(VkPresentTimesInfoGOOGLE const & rhs)
```

Границы Ctags · строки 160513–160517

```
160515 Записывает в *this значение *reinterpret_cast<PresentTimesInfoGOOGLE const *>( &rhs )
160516 Возвращает *this
```

<a id="sym-1975246"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160520 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimesInfoGOOGLE & VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::setPNext(const void * pNext_)
```

Границы Ctags · строки 160520–160524

```
160522 Записывает в pNext значение pNext_
160523 Возвращает *this
```

<a id="sym-1975247"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160526 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimesInfoGOOGLE && VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::setPNext(const void * pNext_)
```

Границы Ctags · строки 160526–160530

```
160528 Записывает в pNext значение pNext_
160529 Возвращает std::move( *this )
```

<a id="sym-1975248"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::setSwapchainCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160532 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimesInfoGOOGLE & VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::setSwapchainCount(uint32_t swapchainCount_)
```

Границы Ctags · строки 160532–160536

```
160534 Записывает в swapchainCount значение swapchainCount_
160535 Возвращает *this
```

<a id="sym-1975249"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::setSwapchainCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160538 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimesInfoGOOGLE && VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::setSwapchainCount(uint32_t swapchainCount_)
```

Границы Ctags · строки 160538–160542

```
160540 Записывает в swapchainCount значение swapchainCount_
160541 Возвращает std::move( *this )
```

<a id="sym-1975250"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::setPTimes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160544 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimesInfoGOOGLE & VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::setPTimes(const PresentTimeGOOGLE * pTimes_)
```

Границы Ctags · строки 160544–160548

```
160546 Записывает в pTimes значение pTimes_
160547 Возвращает *this
```

<a id="sym-1975251"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::setPTimes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160550 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimesInfoGOOGLE && VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::setPTimes(const PresentTimeGOOGLE * pTimes_)
```

Границы Ctags · строки 160550–160554

```
160552 Записывает в pTimes значение pTimes_
160553 Возвращает std::move( *this )
```

<a id="sym-1975252"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::setTimes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160557 · function

```
PresentTimesInfoGOOGLE & VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::setTimes(ArrayProxyNoTemporaries<const PresentTimeGOOGLE> const & times_)
```

Границы Ctags · строки 160557–160562

```
160559 Записывает в swapchainCount значение static_cast<uint32_t>( times_.size() )
160560 Записывает в pTimes значение times_.data()
160561 Возвращает *this
```

<a id="sym-1975253"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator VkPresentTimesInfoGOOGLE const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160566 · function

```
VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator VkPresentTimesInfoGOOGLE const&() const
```

Границы Ctags · строки 160566–160569

```
160568 Возвращает *reinterpret_cast<const VkPresentTimesInfoGOOGLE *>( this )
```

<a id="sym-1975254"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator VkPresentTimesInfoGOOGLE&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160571 · function

```
VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator VkPresentTimesInfoGOOGLE&()
```

Границы Ctags · строки 160571–160574

```
160573 Возвращает *reinterpret_cast<VkPresentTimesInfoGOOGLE *>( this )
```

<a id="sym-1975255"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator VkPresentTimesInfoGOOGLE const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160576 · function

```
VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator VkPresentTimesInfoGOOGLE const*() const
```

Границы Ctags · строки 160576–160579

```
160578 Возвращает reinterpret_cast<const VkPresentTimesInfoGOOGLE *>( this )
```

<a id="sym-1975256"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator VkPresentTimesInfoGOOGLE*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160581 · function

```
VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator VkPresentTimesInfoGOOGLE*()
```

Границы Ctags · строки 160581–160584

```
160583 Возвращает reinterpret_cast<VkPresentTimesInfoGOOGLE *>( this )
```

<a id="sym-1975257"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160587 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const PresentTimeGOOGLE * const &> VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, swapchainCount, pTimes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 160587–160590

```
160589 Возвращает std::tie( sType, pNext, swapchainCount, pTimes )
```

<a id="sym-1975258"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160594 · prototype

```
auto VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator <=>(PresentTimesInfoGOOGLE const &) const
```

Явное объявление · строки 160594–160594

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975259"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160596 · function

```
bool VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator ==(PresentTimesInfoGOOGLE const & rhs) const
```

AST · строки 160596–160603

```
160598 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
160599   Возвращает this->reflect() == rhs.reflect()
160600   Ветка препроцессора — # else
160601     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( swapchainCount == rhs.swapchainCount ) && ( pTimes == rhs.pTimes )
```

<a id="sym-1975260"></a>

## VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160605 · function

```
bool VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE::operator !=(PresentTimesInfoGOOGLE const & rhs) const
```

AST · строки 160605–160608

```
160607 Возвращает !operator==( rhs )
```

<a id="sym-1975261"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::PresentTimingInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160641 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::PresentTimingInfoEXT(PresentTimingInfoFlagsEXT flags_={},uint64_t targetTime_={},uint64_t timeDomainId_={},PresentStageFlagsEXT presentStageQueries_={},PresentStageFlagsEXT targetTimeDomainPresentStage_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 160641–160654

```
160653 Пустое тело функции.
```

<a id="sym-1975262"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::PresentTimingInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160656 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::PresentTimingInfoEXT(PresentTimingInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975263"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::PresentTimingInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160658 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::PresentTimingInfoEXT(VkPresentTimingInfoEXT const & rhs)
```

AST · строки 160658–160661

```
160659 Инициализирует — : PresentTimingInfoEXT( *reinterpret_cast<PresentTimingInfoEXT const *>( &rhs ) )
160660 Пустое тело функции.
```

<a id="sym-1975264"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160663 · prototype

```
PresentTimingInfoEXT & VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator =(PresentTimingInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975265"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160666 · function

```
PresentTimingInfoEXT & VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator =(VkPresentTimingInfoEXT const & rhs)
```

Границы Ctags · строки 160666–160670

```
160668 Записывает в *this значение *reinterpret_cast<PresentTimingInfoEXT const *>( &rhs )
160669 Возвращает *this
```

<a id="sym-1975266"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160673 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingInfoEXT & VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 160673–160677

```
160675 Записывает в pNext значение pNext_
160676 Возвращает *this
```

<a id="sym-1975267"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160679 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingInfoEXT && VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 160679–160683

```
160681 Записывает в pNext значение pNext_
160682 Возвращает std::move( *this )
```

<a id="sym-1975268"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160685 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingInfoEXT & VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setFlags(PresentTimingInfoFlagsEXT flags_)
```

Границы Ctags · строки 160685–160689

```
160687 Записывает в flags значение flags_
160688 Возвращает *this
```

<a id="sym-1975269"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160691 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingInfoEXT && VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setFlags(PresentTimingInfoFlagsEXT flags_)
```

Границы Ctags · строки 160691–160695

```
160693 Записывает в flags значение flags_
160694 Возвращает std::move( *this )
```

<a id="sym-1975270"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setTargetTime

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160697 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingInfoEXT & VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setTargetTime(uint64_t targetTime_)
```

Границы Ctags · строки 160697–160701

```
160699 Записывает в targetTime значение targetTime_
160700 Возвращает *this
```

<a id="sym-1975271"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setTargetTime

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160703 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingInfoEXT && VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setTargetTime(uint64_t targetTime_)
```

Границы Ctags · строки 160703–160707

```
160705 Записывает в targetTime значение targetTime_
160706 Возвращает std::move( *this )
```

<a id="sym-1975272"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setTimeDomainId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160709 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingInfoEXT & VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setTimeDomainId(uint64_t timeDomainId_)
```

Границы Ctags · строки 160709–160713

```
160711 Записывает в timeDomainId значение timeDomainId_
160712 Возвращает *this
```

<a id="sym-1975273"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setTimeDomainId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160715 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingInfoEXT && VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setTimeDomainId(uint64_t timeDomainId_)
```

Границы Ctags · строки 160715–160719

```
160717 Записывает в timeDomainId значение timeDomainId_
160718 Возвращает std::move( *this )
```

<a id="sym-1975274"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setPresentStageQueries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160721 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingInfoEXT & VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setPresentStageQueries(PresentStageFlagsEXT presentStageQueries_)
```

Границы Ctags · строки 160721–160725

```
160723 Записывает в presentStageQueries значение presentStageQueries_
160724 Возвращает *this
```

<a id="sym-1975275"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setPresentStageQueries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160727 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingInfoEXT && VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setPresentStageQueries(PresentStageFlagsEXT presentStageQueries_)
```

Границы Ctags · строки 160727–160731

```
160729 Записывает в presentStageQueries значение presentStageQueries_
160730 Возвращает std::move( *this )
```

<a id="sym-1975276"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setTargetTimeDomainPresentStage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160733 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingInfoEXT & VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setTargetTimeDomainPresentStage(PresentStageFlagsEXT targetTimeDomainPresentStage_)
```

Границы Ctags · строки 160733–160737

```
160735 Записывает в targetTimeDomainPresentStage значение targetTimeDomainPresentStage_
160736 Возвращает *this
```

<a id="sym-1975277"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setTargetTimeDomainPresentStage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160739 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingInfoEXT && VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::setTargetTimeDomainPresentStage(PresentStageFlagsEXT targetTimeDomainPresentStage_)
```

Границы Ctags · строки 160739–160743

```
160741 Записывает в targetTimeDomainPresentStage значение targetTimeDomainPresentStage_
160742 Возвращает std::move( *this )
```

<a id="sym-1975278"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator VkPresentTimingInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160746 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator VkPresentTimingInfoEXT const&() const
```

Границы Ctags · строки 160746–160749

```
160748 Возвращает *reinterpret_cast<const VkPresentTimingInfoEXT *>( this )
```

<a id="sym-1975279"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator VkPresentTimingInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160751 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator VkPresentTimingInfoEXT&()
```

Границы Ctags · строки 160751–160754

```
160753 Возвращает *reinterpret_cast<VkPresentTimingInfoEXT *>( this )
```

<a id="sym-1975280"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator VkPresentTimingInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160756 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator VkPresentTimingInfoEXT const*() const
```

Границы Ctags · строки 160756–160759

```
160758 Возвращает reinterpret_cast<const VkPresentTimingInfoEXT *>( this )
```

<a id="sym-1975281"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator VkPresentTimingInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160761 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator VkPresentTimingInfoEXT*()
```

Границы Ctags · строки 160761–160764

```
160763 Возвращает reinterpret_cast<VkPresentTimingInfoEXT *>( this )
```

<a id="sym-1975282"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160774 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, targetTime, timeDomainId, presentStageQueries, targetTimeDomainPresentStage . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160774–160777

```
160776 Возвращает std::tie( sType, pNext, flags, targetTime, timeDomainId, presentStageQueries, targetTimeDomainPresentStage )
```

<a id="sym-1975283"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160781 · prototype

```
auto VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator <=>(PresentTimingInfoEXT const &) const
```

Явное объявление · строки 160781–160781

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975284"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160783 · function

```
bool VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator ==(PresentTimingInfoEXT const & rhs) const
```

AST · строки 160783–160792

```
160785 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
160786   Возвращает this->reflect() == rhs.reflect()
160787   Ветка препроцессора — # else
160788     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( targetTime == rhs.targetTime ) && ( timeDomainId == rhs.timeDomainId ) && ( presentStageQueries == rhs.presentStageQueries ) && ( targetTimeDomainPresentStage == rhs.targetTimeDomainPresentStage )
```

<a id="sym-1975285"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160794 · function

```
bool VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT::operator !=(PresentTimingInfoEXT const & rhs) const
```

AST · строки 160794–160797

```
160796 Возвращает !operator==( rhs )
```

<a id="sym-1975286"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::PresentTimingSurfaceCapabilitiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160834 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::PresentTimingSurfaceCapabilitiesEXT(Bool32 presentTimingSupported_={},Bool32 presentAtAbsoluteTimeSupported_={},Bool32 presentAtRelativeTimeSupported_={},PresentStageFlagsEXT presentStageQueries_={},void * pNext_=nullptr)
```

Границы Ctags · строки 160834–160845

```
160844 Пустое тело функции.
```

<a id="sym-1975287"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::PresentTimingSurfaceCapabilitiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160847 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::PresentTimingSurfaceCapabilitiesEXT(PresentTimingSurfaceCapabilitiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975288"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::PresentTimingSurfaceCapabilitiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160849 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::PresentTimingSurfaceCapabilitiesEXT(VkPresentTimingSurfaceCapabilitiesEXT const & rhs)
```

AST · строки 160849–160852

```
160850 Инициализирует — : PresentTimingSurfaceCapabilitiesEXT( *reinterpret_cast<PresentTimingSurfaceCapabilitiesEXT const *>( &rhs ) )
160851 Пустое тело функции.
```

<a id="sym-1975289"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160854 · prototype

```
PresentTimingSurfaceCapabilitiesEXT & VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator =(PresentTimingSurfaceCapabilitiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975290"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160857 · function

```
PresentTimingSurfaceCapabilitiesEXT & VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator =(VkPresentTimingSurfaceCapabilitiesEXT const & rhs)
```

Границы Ctags · строки 160857–160861

```
160859 Записывает в *this значение *reinterpret_cast<PresentTimingSurfaceCapabilitiesEXT const *>( &rhs )
160860 Возвращает *this
```

<a id="sym-1975291"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator VkPresentTimingSurfaceCapabilitiesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160863 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator VkPresentTimingSurfaceCapabilitiesEXT const&() const
```

Границы Ctags · строки 160863–160866

```
160865 Возвращает *reinterpret_cast<const VkPresentTimingSurfaceCapabilitiesEXT *>( this )
```

<a id="sym-1975292"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator VkPresentTimingSurfaceCapabilitiesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160868 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator VkPresentTimingSurfaceCapabilitiesEXT&()
```

Границы Ctags · строки 160868–160871

```
160870 Возвращает *reinterpret_cast<VkPresentTimingSurfaceCapabilitiesEXT *>( this )
```

<a id="sym-1975293"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator VkPresentTimingSurfaceCapabilitiesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160873 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator VkPresentTimingSurfaceCapabilitiesEXT const*() const
```

Границы Ctags · строки 160873–160876

```
160875 Возвращает reinterpret_cast<const VkPresentTimingSurfaceCapabilitiesEXT *>( this )
```

<a id="sym-1975294"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator VkPresentTimingSurfaceCapabilitiesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160878 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator VkPresentTimingSurfaceCapabilitiesEXT*()
```

Границы Ctags · строки 160878–160881

```
160880 Возвращает reinterpret_cast<VkPresentTimingSurfaceCapabilitiesEXT *>( this )
```

<a id="sym-1975295"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160885 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &,Bool32 const &,PresentStageFlagsEXT const &> VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, presentTimingSupported, presentAtAbsoluteTimeSupported, presentAtRelativeTimeSupported, presentStageQueries . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160885–160888

```
160887 Возвращает std::tie( sType, pNext, presentTimingSupported, presentAtAbsoluteTimeSupported, presentAtRelativeTimeSupported, presentStageQueries )
```

<a id="sym-1975296"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160892 · prototype

```
auto VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator <=>(PresentTimingSurfaceCapabilitiesEXT const &) const
```

Явное объявление · строки 160892–160892

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975297"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160894 · function

```
bool VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator ==(PresentTimingSurfaceCapabilitiesEXT const & rhs) const
```

AST · строки 160894–160903

```
160896 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
160897   Возвращает this->reflect() == rhs.reflect()
160898   Ветка препроцессора — # else
160899     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( presentTimingSupported == rhs.presentTimingSupported ) && ( presentAtAbsoluteTimeSupported == rhs.presentAtAbsoluteTimeSupported ) && ( presentAtRelativeTimeSupported == rhs.presentAtRelativeTimeSupported ) && ( presentStageQueries == rhs.presentStageQueries )
```

<a id="sym-1975298"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160905 · function

```
bool VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT::operator !=(PresentTimingSurfaceCapabilitiesEXT const & rhs) const
```

AST · строки 160905–160908

```
160907 Возвращает !operator==( rhs )
```

<a id="sym-1975299"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::PresentTimingsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160944 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::PresentTimingsInfoEXT(uint32_t swapchainCount_={},const PresentTimingInfoEXT * pTimingInfos_={},const void * pNext_=nullptr)
```

AST · строки 160944–160949

```
160945 Инициализирует — : pNext{ pNext_ } , swapchainCount{ swapchainCount_ } , pTimingInfos{ pTimingInfos_ }
160948 Пустое тело функции.
```

<a id="sym-1975300"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::PresentTimingsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160951 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::PresentTimingsInfoEXT(PresentTimingsInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975301"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::PresentTimingsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160953 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::PresentTimingsInfoEXT(VkPresentTimingsInfoEXT const & rhs)
```

AST · строки 160953–160956

```
160954 Инициализирует — : PresentTimingsInfoEXT( *reinterpret_cast<PresentTimingsInfoEXT const *>( &rhs ) )
160955 Пустое тело функции.
```

<a id="sym-1975302"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::PresentTimingsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160959 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::PresentTimingsInfoEXT(ArrayProxyNoTemporaries<const PresentTimingInfoEXT> const & timingInfos_,const void * pNext_=nullptr)
```

AST · строки 160959–160962

```
160960 Инициализирует — : pNext( pNext_ ), swapchainCount( static_cast<uint32_t>( timingInfos_.size() ) ), pTimingInfos( timingInfos_.data() )
160961 Пустое тело функции.
```

<a id="sym-1975303"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160965 · prototype

```
PresentTimingsInfoEXT & VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator =(PresentTimingsInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975304"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160968 · function

```
PresentTimingsInfoEXT & VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator =(VkPresentTimingsInfoEXT const & rhs)
```

Границы Ctags · строки 160968–160972

```
160970 Записывает в *this значение *reinterpret_cast<PresentTimingsInfoEXT const *>( &rhs )
160971 Возвращает *this
```

<a id="sym-1975305"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160975 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingsInfoEXT & VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 160975–160979

```
160977 Записывает в pNext значение pNext_
160978 Возвращает *this
```

<a id="sym-1975306"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160981 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingsInfoEXT && VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 160981–160985

```
160983 Записывает в pNext значение pNext_
160984 Возвращает std::move( *this )
```

<a id="sym-1975307"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::setSwapchainCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160987 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingsInfoEXT & VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::setSwapchainCount(uint32_t swapchainCount_)
```

Границы Ctags · строки 160987–160991

```
160989 Записывает в swapchainCount значение swapchainCount_
160990 Возвращает *this
```

<a id="sym-1975308"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::setSwapchainCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160993 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingsInfoEXT && VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::setSwapchainCount(uint32_t swapchainCount_)
```

Границы Ctags · строки 160993–160997

```
160995 Записывает в swapchainCount значение swapchainCount_
160996 Возвращает std::move( *this )
```

<a id="sym-1975309"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::setPTimingInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 160999 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingsInfoEXT & VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::setPTimingInfos(const PresentTimingInfoEXT * pTimingInfos_)
```

Границы Ctags · строки 160999–161003

```
161001 Записывает в pTimingInfos значение pTimingInfos_
161002 Возвращает *this
```

<a id="sym-1975310"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::setPTimingInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161005 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentTimingsInfoEXT && VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::setPTimingInfos(const PresentTimingInfoEXT * pTimingInfos_)
```

Границы Ctags · строки 161005–161009

```
161007 Записывает в pTimingInfos значение pTimingInfos_
161008 Возвращает std::move( *this )
```

<a id="sym-1975311"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::setTimingInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161012 · function

```
PresentTimingsInfoEXT & VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::setTimingInfos(ArrayProxyNoTemporaries<const PresentTimingInfoEXT> const & timingInfos_)
```

Границы Ctags · строки 161012–161017

```
161014 Записывает в swapchainCount значение static_cast<uint32_t>( timingInfos_.size() )
161015 Записывает в pTimingInfos значение timingInfos_.data()
161016 Возвращает *this
```

<a id="sym-1975312"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator VkPresentTimingsInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161021 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator VkPresentTimingsInfoEXT const&() const
```

Границы Ctags · строки 161021–161024

```
161023 Возвращает *reinterpret_cast<const VkPresentTimingsInfoEXT *>( this )
```

<a id="sym-1975313"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator VkPresentTimingsInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161026 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator VkPresentTimingsInfoEXT&()
```

Границы Ctags · строки 161026–161029

```
161028 Возвращает *reinterpret_cast<VkPresentTimingsInfoEXT *>( this )
```

<a id="sym-1975314"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator VkPresentTimingsInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161031 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator VkPresentTimingsInfoEXT const*() const
```

Границы Ctags · строки 161031–161034

```
161033 Возвращает reinterpret_cast<const VkPresentTimingsInfoEXT *>( this )
```

<a id="sym-1975315"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator VkPresentTimingsInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161036 · function

```
VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator VkPresentTimingsInfoEXT*()
```

Границы Ctags · строки 161036–161039

```
161038 Возвращает reinterpret_cast<VkPresentTimingsInfoEXT *>( this )
```

<a id="sym-1975316"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161042 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const PresentTimingInfoEXT * const &> VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, swapchainCount, pTimingInfos . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 161042–161045

```
161044 Возвращает std::tie( sType, pNext, swapchainCount, pTimingInfos )
```

<a id="sym-1975317"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161049 · prototype

```
auto VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator <=>(PresentTimingsInfoEXT const &) const
```

Явное объявление · строки 161049–161049

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975318"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161051 · function

```
bool VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator ==(PresentTimingsInfoEXT const & rhs) const
```

AST · строки 161051–161058

```
161053 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
161054   Возвращает this->reflect() == rhs.reflect()
161055   Ветка препроцессора — # else
161056     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( swapchainCount == rhs.swapchainCount ) && ( pTimingInfos == rhs.pTimingInfos )
```

<a id="sym-1975319"></a>

## VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161060 · function

```
bool VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT::operator !=(PresentTimingsInfoEXT const & rhs) const
```

AST · строки 161060–161063

```
161062 Возвращает !operator==( rhs )
```

<a id="sym-1975320"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::PresentWait2InfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161096 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::PresentWait2InfoKHR(uint64_t presentId_={},uint64_t timeout_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 161096–161101

```
161100 Пустое тело функции.
```

<a id="sym-1975321"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::PresentWait2InfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161103 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::PresentWait2InfoKHR(PresentWait2InfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975322"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::PresentWait2InfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161105 · function

```
VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::PresentWait2InfoKHR(VkPresentWait2InfoKHR const & rhs)
```

AST · строки 161105–161107

```
161105 Инициализирует — : PresentWait2InfoKHR( *reinterpret_cast<PresentWait2InfoKHR const *>( &rhs ) )
161106 Пустое тело функции.
```

<a id="sym-1975323"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161109 · prototype

```
PresentWait2InfoKHR & VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator =(PresentWait2InfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975324"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161112 · function

```
PresentWait2InfoKHR & VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator =(VkPresentWait2InfoKHR const & rhs)
```

Границы Ctags · строки 161112–161116

```
161114 Записывает в *this значение *reinterpret_cast<PresentWait2InfoKHR const *>( &rhs )
161115 Возвращает *this
```

<a id="sym-1975325"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161119 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentWait2InfoKHR & VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 161119–161123

```
161121 Записывает в pNext значение pNext_
161122 Возвращает *this
```

<a id="sym-1975326"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161125 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentWait2InfoKHR && VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 161125–161129

```
161127 Записывает в pNext значение pNext_
161128 Возвращает std::move( *this )
```

<a id="sym-1975327"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::setPresentId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161131 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentWait2InfoKHR & VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::setPresentId(uint64_t presentId_)
```

Границы Ctags · строки 161131–161135

```
161133 Записывает в presentId значение presentId_
161134 Возвращает *this
```

<a id="sym-1975328"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::setPresentId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161137 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentWait2InfoKHR && VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::setPresentId(uint64_t presentId_)
```

Границы Ctags · строки 161137–161141

```
161139 Записывает в presentId значение presentId_
161140 Возвращает std::move( *this )
```

<a id="sym-1975329"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::setTimeout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161143 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentWait2InfoKHR & VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::setTimeout(uint64_t timeout_)
```

Границы Ctags · строки 161143–161147

```
161145 Записывает в timeout значение timeout_
161146 Возвращает *this
```

<a id="sym-1975330"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::setTimeout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161149 · function

```
VULKAN_HPP_CONSTEXPR_14 PresentWait2InfoKHR && VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::setTimeout(uint64_t timeout_)
```

Границы Ctags · строки 161149–161153

```
161151 Записывает в timeout значение timeout_
161152 Возвращает std::move( *this )
```

<a id="sym-1975331"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator VkPresentWait2InfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161156 · function

```
VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator VkPresentWait2InfoKHR const&() const
```

Границы Ctags · строки 161156–161159

```
161158 Возвращает *reinterpret_cast<const VkPresentWait2InfoKHR *>( this )
```

<a id="sym-1975332"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator VkPresentWait2InfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161161 · function

```
VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator VkPresentWait2InfoKHR&()
```

Границы Ctags · строки 161161–161164

```
161163 Возвращает *reinterpret_cast<VkPresentWait2InfoKHR *>( this )
```

<a id="sym-1975333"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator VkPresentWait2InfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161166 · function

```
VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator VkPresentWait2InfoKHR const*() const
```

Границы Ctags · строки 161166–161169

```
161168 Возвращает reinterpret_cast<const VkPresentWait2InfoKHR *>( this )
```

<a id="sym-1975334"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator VkPresentWait2InfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161171 · function

```
VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator VkPresentWait2InfoKHR*()
```

Границы Ctags · строки 161171–161174

```
161173 Возвращает reinterpret_cast<VkPresentWait2InfoKHR *>( this )
```

<a id="sym-1975335"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161177 · function

```
std::tuple<StructureType const &,const void * const &,uint64_t const &,uint64_t const &> VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, presentId, timeout . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 161177–161180

```
161179 Возвращает std::tie( sType, pNext, presentId, timeout )
```

<a id="sym-1975336"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161184 · prototype

```
auto VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator <=>(PresentWait2InfoKHR const &) const
```

Явное объявление · строки 161184–161184

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975337"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161186 · function

```
bool VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator ==(PresentWait2InfoKHR const & rhs) const
```

AST · строки 161186–161193

```
161188 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
161189   Возвращает this->reflect() == rhs.reflect()
161190   Ветка препроцессора — # else
161191     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( presentId == rhs.presentId ) && ( timeout == rhs.timeout )
```

<a id="sym-1975338"></a>

## VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161195 · function

```
bool VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR::operator !=(PresentWait2InfoKHR const & rhs) const
```

AST · строки 161195–161198

```
161197 Возвращает !operator==( rhs )
```

<a id="sym-1975339"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::PrivateDataSlotCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161231 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::PrivateDataSlotCreateInfo(PrivateDataSlotCreateFlags flags_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 161231–161235

```
161234 Пустое тело функции.
```

<a id="sym-1975340"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::PrivateDataSlotCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161237 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::PrivateDataSlotCreateInfo(PrivateDataSlotCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975341"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::PrivateDataSlotCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161239 · function

```
VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::PrivateDataSlotCreateInfo(VkPrivateDataSlotCreateInfo const & rhs)
```

AST · строки 161239–161242

```
161240 Инициализирует — : PrivateDataSlotCreateInfo( *reinterpret_cast<PrivateDataSlotCreateInfo const *>( &rhs ) )
161241 Пустое тело функции.
```

<a id="sym-1975342"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161244 · prototype

```
PrivateDataSlotCreateInfo & VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator =(PrivateDataSlotCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975343"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161247 · function

```
PrivateDataSlotCreateInfo & VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator =(VkPrivateDataSlotCreateInfo const & rhs)
```

Границы Ctags · строки 161247–161251

```
161249 Записывает в *this значение *reinterpret_cast<PrivateDataSlotCreateInfo const *>( &rhs )
161250 Возвращает *this
```

<a id="sym-1975344"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161254 · function

```
VULKAN_HPP_CONSTEXPR_14 PrivateDataSlotCreateInfo & VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 161254–161258

```
161256 Записывает в pNext значение pNext_
161257 Возвращает *this
```

<a id="sym-1975345"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161260 · function

```
VULKAN_HPP_CONSTEXPR_14 PrivateDataSlotCreateInfo && VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 161260–161264

```
161262 Записывает в pNext значение pNext_
161263 Возвращает std::move( *this )
```

<a id="sym-1975346"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161266 · function

```
VULKAN_HPP_CONSTEXPR_14 PrivateDataSlotCreateInfo & VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::setFlags(PrivateDataSlotCreateFlags flags_)
```

Границы Ctags · строки 161266–161270

```
161268 Записывает в flags значение flags_
161269 Возвращает *this
```

<a id="sym-1975347"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161272 · function

```
VULKAN_HPP_CONSTEXPR_14 PrivateDataSlotCreateInfo && VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::setFlags(PrivateDataSlotCreateFlags flags_)
```

Границы Ctags · строки 161272–161276

```
161274 Записывает в flags значение flags_
161275 Возвращает std::move( *this )
```

<a id="sym-1975348"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator VkPrivateDataSlotCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161279 · function

```
VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator VkPrivateDataSlotCreateInfo const&() const
```

Границы Ctags · строки 161279–161282

```
161281 Возвращает *reinterpret_cast<const VkPrivateDataSlotCreateInfo *>( this )
```

<a id="sym-1975349"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator VkPrivateDataSlotCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161284 · function

```
VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator VkPrivateDataSlotCreateInfo&()
```

Границы Ctags · строки 161284–161287

```
161286 Возвращает *reinterpret_cast<VkPrivateDataSlotCreateInfo *>( this )
```

<a id="sym-1975350"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator VkPrivateDataSlotCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161289 · function

```
VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator VkPrivateDataSlotCreateInfo const*() const
```

Границы Ctags · строки 161289–161292

```
161291 Возвращает reinterpret_cast<const VkPrivateDataSlotCreateInfo *>( this )
```

<a id="sym-1975351"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator VkPrivateDataSlotCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161294 · function

```
VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator VkPrivateDataSlotCreateInfo*()
```

Границы Ctags · строки 161294–161297

```
161296 Возвращает reinterpret_cast<VkPrivateDataSlotCreateInfo *>( this )
```

<a id="sym-1975352"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161300 · function

```
std::tuple<StructureType const &,const void * const &,PrivateDataSlotCreateFlags const &> VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 161300–161303

```
161302 Возвращает std::tie( sType, pNext, flags )
```

<a id="sym-1975353"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161307 · prototype

```
auto VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator <=>(PrivateDataSlotCreateInfo const &) const
```

Явное объявление · строки 161307–161307

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975354"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161309 · function

```
bool VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator ==(PrivateDataSlotCreateInfo const & rhs) const
```

AST · строки 161309–161316

```
161311 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
161312   Возвращает this->reflect() == rhs.reflect()
161313   Ветка препроцессора — # else
161314     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags )
```

<a id="sym-1975355"></a>

## VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161318 · function

```
bool VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo::operator !=(PrivateDataSlotCreateInfo const & rhs) const
```

AST · строки 161318–161321

```
161320 Возвращает !operator==( rhs )
```

<a id="sym-1975356"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::ProtectedSubmitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161355 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::ProtectedSubmitInfo(Bool32 protectedSubmit_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 161355–161359

```
161358 Пустое тело функции.
```

<a id="sym-1975357"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::ProtectedSubmitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161361 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::ProtectedSubmitInfo(ProtectedSubmitInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975358"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::ProtectedSubmitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161363 · function

```
VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::ProtectedSubmitInfo(VkProtectedSubmitInfo const & rhs)
```

AST · строки 161363–161365

```
161363 Инициализирует — : ProtectedSubmitInfo( *reinterpret_cast<ProtectedSubmitInfo const *>( &rhs ) )
161364 Пустое тело функции.
```

<a id="sym-1975359"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161367 · prototype

```
ProtectedSubmitInfo & VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator =(ProtectedSubmitInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975360"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161370 · function

```
ProtectedSubmitInfo & VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator =(VkProtectedSubmitInfo const & rhs)
```

Границы Ctags · строки 161370–161374

```
161372 Записывает в *this значение *reinterpret_cast<ProtectedSubmitInfo const *>( &rhs )
161373 Возвращает *this
```

<a id="sym-1975361"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161377 · function

```
VULKAN_HPP_CONSTEXPR_14 ProtectedSubmitInfo & VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 161377–161381

```
161379 Записывает в pNext значение pNext_
161380 Возвращает *this
```

<a id="sym-1975362"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161383 · function

```
VULKAN_HPP_CONSTEXPR_14 ProtectedSubmitInfo && VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 161383–161387

```
161385 Записывает в pNext значение pNext_
161386 Возвращает std::move( *this )
```

<a id="sym-1975363"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::setProtectedSubmit

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161389 · function

```
VULKAN_HPP_CONSTEXPR_14 ProtectedSubmitInfo & VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::setProtectedSubmit(Bool32 protectedSubmit_)
```

Границы Ctags · строки 161389–161393

```
161391 Записывает в protectedSubmit значение protectedSubmit_
161392 Возвращает *this
```

<a id="sym-1975364"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::setProtectedSubmit

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161395 · function

```
VULKAN_HPP_CONSTEXPR_14 ProtectedSubmitInfo && VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::setProtectedSubmit(Bool32 protectedSubmit_)
```

Границы Ctags · строки 161395–161399

```
161397 Записывает в protectedSubmit значение protectedSubmit_
161398 Возвращает std::move( *this )
```

<a id="sym-1975365"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator VkProtectedSubmitInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161402 · function

```
VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator VkProtectedSubmitInfo const&() const
```

Границы Ctags · строки 161402–161405

```
161404 Возвращает *reinterpret_cast<const VkProtectedSubmitInfo *>( this )
```

<a id="sym-1975366"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator VkProtectedSubmitInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161407 · function

```
VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator VkProtectedSubmitInfo&()
```

Границы Ctags · строки 161407–161410

```
161409 Возвращает *reinterpret_cast<VkProtectedSubmitInfo *>( this )
```

<a id="sym-1975367"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator VkProtectedSubmitInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161412 · function

```
VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator VkProtectedSubmitInfo const*() const
```

Границы Ctags · строки 161412–161415

```
161414 Возвращает reinterpret_cast<const VkProtectedSubmitInfo *>( this )
```

<a id="sym-1975368"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator VkProtectedSubmitInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161417 · function

```
VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator VkProtectedSubmitInfo*()
```

Границы Ctags · строки 161417–161420

```
161419 Возвращает reinterpret_cast<VkProtectedSubmitInfo *>( this )
```

<a id="sym-1975369"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161423 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, protectedSubmit . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 161423–161426

```
161425 Возвращает std::tie( sType, pNext, protectedSubmit )
```

<a id="sym-1975370"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161430 · prototype

```
auto VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator <=>(ProtectedSubmitInfo const &) const
```

Явное объявление · строки 161430–161430

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975371"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161432 · function

```
bool VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator ==(ProtectedSubmitInfo const & rhs) const
```

AST · строки 161432–161439

```
161434 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
161435   Возвращает this->reflect() == rhs.reflect()
161436   Ветка препроцессора — # else
161437     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( protectedSubmit == rhs.protectedSubmit )
```

<a id="sym-1975372"></a>

## VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161441 · function

```
bool VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo::operator !=(ProtectedSubmitInfo const & rhs) const
```

AST · строки 161441–161444

```
161443 Возвращает !operator==( rhs )
```

<a id="sym-1975373"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::PushConstantBankInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161476 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::PushConstantBankInfoNV(uint32_t bank_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 161476–161480

```
161479 Пустое тело функции.
```

<a id="sym-1975374"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::PushConstantBankInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161482 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::PushConstantBankInfoNV(PushConstantBankInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975375"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::PushConstantBankInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161484 · function

```
VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::PushConstantBankInfoNV(VkPushConstantBankInfoNV const & rhs)
```

AST · строки 161484–161487

```
161485 Инициализирует — : PushConstantBankInfoNV( *reinterpret_cast<PushConstantBankInfoNV const *>( &rhs ) )
161486 Пустое тело функции.
```

<a id="sym-1975376"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161489 · prototype

```
PushConstantBankInfoNV & VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator =(PushConstantBankInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975377"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161492 · function

```
PushConstantBankInfoNV & VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator =(VkPushConstantBankInfoNV const & rhs)
```

Границы Ctags · строки 161492–161496

```
161494 Записывает в *this значение *reinterpret_cast<PushConstantBankInfoNV const *>( &rhs )
161495 Возвращает *this
```

<a id="sym-1975378"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161499 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantBankInfoNV & VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 161499–161503

```
161501 Записывает в pNext значение pNext_
161502 Возвращает *this
```

<a id="sym-1975379"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161505 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantBankInfoNV && VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 161505–161509

```
161507 Записывает в pNext значение pNext_
161508 Возвращает std::move( *this )
```

<a id="sym-1975380"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::setBank

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161511 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantBankInfoNV & VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::setBank(uint32_t bank_)
```

Границы Ctags · строки 161511–161515

```
161513 Записывает в bank значение bank_
161514 Возвращает *this
```

<a id="sym-1975381"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::setBank

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161517 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantBankInfoNV && VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::setBank(uint32_t bank_)
```

Границы Ctags · строки 161517–161521

```
161519 Записывает в bank значение bank_
161520 Возвращает std::move( *this )
```

<a id="sym-1975382"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator VkPushConstantBankInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161524 · function

```
VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator VkPushConstantBankInfoNV const&() const
```

Границы Ctags · строки 161524–161527

```
161526 Возвращает *reinterpret_cast<const VkPushConstantBankInfoNV *>( this )
```

<a id="sym-1975383"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator VkPushConstantBankInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161529 · function

```
VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator VkPushConstantBankInfoNV&()
```

Границы Ctags · строки 161529–161532

```
161531 Возвращает *reinterpret_cast<VkPushConstantBankInfoNV *>( this )
```

<a id="sym-1975384"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator VkPushConstantBankInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161534 · function

```
VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator VkPushConstantBankInfoNV const*() const
```

Границы Ctags · строки 161534–161537

```
161536 Возвращает reinterpret_cast<const VkPushConstantBankInfoNV *>( this )
```

<a id="sym-1975385"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator VkPushConstantBankInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161539 · function

```
VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator VkPushConstantBankInfoNV*()
```

Границы Ctags · строки 161539–161542

```
161541 Возвращает reinterpret_cast<VkPushConstantBankInfoNV *>( this )
```

<a id="sym-1975386"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161545 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, bank . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 161545–161548

```
161547 Возвращает std::tie( sType, pNext, bank )
```

<a id="sym-1975387"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161552 · prototype

```
auto VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator <=>(PushConstantBankInfoNV const &) const
```

Явное объявление · строки 161552–161552

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975388"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161554 · function

```
bool VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator ==(PushConstantBankInfoNV const & rhs) const
```

AST · строки 161554–161561

```
161556 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
161557   Возвращает this->reflect() == rhs.reflect()
161558   Ветка препроцессора — # else
161559     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( bank == rhs.bank )
```

<a id="sym-1975389"></a>

## VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161563 · function

```
bool VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV::operator !=(PushConstantBankInfoNV const & rhs) const
```

AST · строки 161563–161566

```
161565 Возвращает !operator==( rhs )
```

<a id="sym-1975390"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::PushConstantsInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161598 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PushConstantsInfo::PushConstantsInfo(PipelineLayout layout_={},ShaderStageFlags stageFlags_={},uint32_t offset_={},uint32_t size_={},const void * pValues_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 161598–161611

```
161610 Пустое тело функции.
```

<a id="sym-1975391"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::PushConstantsInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161613 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PushConstantsInfo::PushConstantsInfo(PushConstantsInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975392"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::PushConstantsInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161615 · function

```
VULKAN_HPP_NAMESPACE::PushConstantsInfo::PushConstantsInfo(VkPushConstantsInfo const & rhs)
```

AST · строки 161615–161615

```
161615 Инициализирует — : PushConstantsInfo( *reinterpret_cast<PushConstantsInfo const *>( &rhs ) )
161615 Пустое тело функции.
```

<a id="sym-1975393"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::PushConstantsInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161619 · function

```
VULKAN_HPP_NAMESPACE::PushConstantsInfo::PushConstantsInfo(PipelineLayout layout_,ShaderStageFlags stageFlags_,uint32_t offset_,ArrayProxyNoTemporaries<const T> const & values_,const void * pNext_=nullptr)
```

AST · строки 161619–161628

```
161621 Инициализирует — : pNext( pNext_ ) , layout( layout_ ) , stageFlags( stageFlags_ ) , offset( offset_ ) , size( static_cast<uint32_t>( values_.size() * sizeof( T ) ) ) , pValues( values_.data() )
161627 Пустое тело функции.
```

<a id="sym-1975394"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161631 · prototype

```
PushConstantsInfo & VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator =(PushConstantsInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975395"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161634 · function

```
PushConstantsInfo & VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator =(VkPushConstantsInfo const & rhs)
```

Границы Ctags · строки 161634–161638

```
161636 Записывает в *this значение *reinterpret_cast<PushConstantsInfo const *>( &rhs )
161637 Возвращает *this
```

<a id="sym-1975396"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161641 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantsInfo & VULKAN_HPP_NAMESPACE::PushConstantsInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 161641–161645

```
161643 Записывает в pNext значение pNext_
161644 Возвращает *this
```

<a id="sym-1975397"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161647 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantsInfo && VULKAN_HPP_NAMESPACE::PushConstantsInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 161647–161651

```
161649 Записывает в pNext значение pNext_
161650 Возвращает std::move( *this )
```

<a id="sym-1975398"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161653 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantsInfo & VULKAN_HPP_NAMESPACE::PushConstantsInfo::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 161653–161657

```
161655 Записывает в layout значение layout_
161656 Возвращает *this
```

<a id="sym-1975399"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161659 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantsInfo && VULKAN_HPP_NAMESPACE::PushConstantsInfo::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 161659–161663

```
161661 Записывает в layout значение layout_
161662 Возвращает std::move( *this )
```

<a id="sym-1975400"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::setStageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161665 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantsInfo & VULKAN_HPP_NAMESPACE::PushConstantsInfo::setStageFlags(ShaderStageFlags stageFlags_)
```

Границы Ctags · строки 161665–161669

```
161667 Записывает в stageFlags значение stageFlags_
161668 Возвращает *this
```

<a id="sym-1975401"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::setStageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161671 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantsInfo && VULKAN_HPP_NAMESPACE::PushConstantsInfo::setStageFlags(ShaderStageFlags stageFlags_)
```

Границы Ctags · строки 161671–161675

```
161673 Записывает в stageFlags значение stageFlags_
161674 Возвращает std::move( *this )
```

<a id="sym-1975402"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161677 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantsInfo & VULKAN_HPP_NAMESPACE::PushConstantsInfo::setOffset(uint32_t offset_)
```

Границы Ctags · строки 161677–161681

```
161679 Записывает в offset значение offset_
161680 Возвращает *this
```

<a id="sym-1975403"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161683 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantsInfo && VULKAN_HPP_NAMESPACE::PushConstantsInfo::setOffset(uint32_t offset_)
```

Границы Ctags · строки 161683–161687

```
161685 Записывает в offset значение offset_
161686 Возвращает std::move( *this )
```

<a id="sym-1975404"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161689 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantsInfo & VULKAN_HPP_NAMESPACE::PushConstantsInfo::setSize(uint32_t size_)
```

Границы Ctags · строки 161689–161693

```
161691 Записывает в size значение size_
161692 Возвращает *this
```

<a id="sym-1975405"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161695 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantsInfo && VULKAN_HPP_NAMESPACE::PushConstantsInfo::setSize(uint32_t size_)
```

Границы Ctags · строки 161695–161699

```
161697 Записывает в size значение size_
161698 Возвращает std::move( *this )
```

<a id="sym-1975406"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::setPValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161701 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantsInfo & VULKAN_HPP_NAMESPACE::PushConstantsInfo::setPValues(const void * pValues_)
```

Границы Ctags · строки 161701–161705

```
161703 Записывает в pValues значение pValues_
161704 Возвращает *this
```

<a id="sym-1975407"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::setPValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161707 · function

```
VULKAN_HPP_CONSTEXPR_14 PushConstantsInfo && VULKAN_HPP_NAMESPACE::PushConstantsInfo::setPValues(const void * pValues_)
```

Границы Ctags · строки 161707–161711

```
161709 Записывает в pValues значение pValues_
161710 Возвращает std::move( *this )
```

<a id="sym-1975408"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::setValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161715 · function

```
PushConstantsInfo & VULKAN_HPP_NAMESPACE::PushConstantsInfo::setValues(ArrayProxyNoTemporaries<const T> const & values_)
```

Границы Ctags · строки 161715–161720

```
161717 Записывает в size значение static_cast<uint32_t>( values_.size() * sizeof( T ) )
161718 Записывает в pValues значение values_.data()
161719 Возвращает *this
```

<a id="sym-1975409"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator VkPushConstantsInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161724 · function

```
VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator VkPushConstantsInfo const&() const
```

Границы Ctags · строки 161724–161727

```
161726 Возвращает *reinterpret_cast<const VkPushConstantsInfo *>( this )
```

<a id="sym-1975410"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator VkPushConstantsInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161729 · function

```
VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator VkPushConstantsInfo&()
```

Границы Ctags · строки 161729–161732

```
161731 Возвращает *reinterpret_cast<VkPushConstantsInfo *>( this )
```

<a id="sym-1975411"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator VkPushConstantsInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161734 · function

```
VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator VkPushConstantsInfo const*() const
```

Границы Ctags · строки 161734–161737

```
161736 Возвращает reinterpret_cast<const VkPushConstantsInfo *>( this )
```

<a id="sym-1975412"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator VkPushConstantsInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161739 · function

```
VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator VkPushConstantsInfo*()
```

Границы Ctags · строки 161739–161742

```
161741 Возвращает reinterpret_cast<VkPushConstantsInfo *>( this )
```

<a id="sym-1975413"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161752 · function

```
VULKAN_HPP_NAMESPACE::PushConstantsInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, layout, stageFlags, offset, size, pValues . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161752–161755

```
161754 Возвращает std::tie( sType, pNext, layout, stageFlags, offset, size, pValues )
```

<a id="sym-1975414"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161759 · prototype

```
auto VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator <=>(PushConstantsInfo const &) const
```

Явное объявление · строки 161759–161759

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975415"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161761 · function

```
bool VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator ==(PushConstantsInfo const & rhs) const
```

AST · строки 161761–161769

```
161763 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
161764   Возвращает this->reflect() == rhs.reflect()
161765   Ветка препроцессора — # else
161766     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( layout == rhs.layout ) && ( stageFlags == rhs.stageFlags ) && ( offset == rhs.offset ) && ( size == rhs.size ) && ( pValues == rhs.pValues )
```

<a id="sym-1975416"></a>

## VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161771 · function

```
bool VULKAN_HPP_NAMESPACE::PushConstantsInfo::operator !=(PushConstantsInfo const & rhs) const
```

AST · строки 161771–161774

```
161773 Возвращает !operator==( rhs )
```

<a id="sym-1975417"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::PushDataInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161812 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PushDataInfoEXT::PushDataInfoEXT(uint32_t offset_={},HostAddressRangeConstEXT data_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 161812–161817

```
161816 Пустое тело функции.
```

<a id="sym-1975418"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::PushDataInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161819 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PushDataInfoEXT::PushDataInfoEXT(PushDataInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975419"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::PushDataInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161821 · function

```
VULKAN_HPP_NAMESPACE::PushDataInfoEXT::PushDataInfoEXT(VkPushDataInfoEXT const & rhs)
```

AST · строки 161821–161821

```
161821 Инициализирует — : PushDataInfoEXT( *reinterpret_cast<PushDataInfoEXT const *>( &rhs ) )
161821 Пустое тело функции.
```

<a id="sym-1975420"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161823 · prototype

```
PushDataInfoEXT & VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator =(PushDataInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975421"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161826 · function

```
PushDataInfoEXT & VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator =(VkPushDataInfoEXT const & rhs)
```

Границы Ctags · строки 161826–161830

```
161828 Записывает в *this значение *reinterpret_cast<PushDataInfoEXT const *>( &rhs )
161829 Возвращает *this
```

<a id="sym-1975422"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161833 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDataInfoEXT & VULKAN_HPP_NAMESPACE::PushDataInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 161833–161837

```
161835 Записывает в pNext значение pNext_
161836 Возвращает *this
```

<a id="sym-1975423"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161839 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDataInfoEXT && VULKAN_HPP_NAMESPACE::PushDataInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 161839–161843

```
161841 Записывает в pNext значение pNext_
161842 Возвращает std::move( *this )
```

<a id="sym-1975424"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161845 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDataInfoEXT & VULKAN_HPP_NAMESPACE::PushDataInfoEXT::setOffset(uint32_t offset_)
```

Границы Ctags · строки 161845–161849

```
161847 Записывает в offset значение offset_
161848 Возвращает *this
```

<a id="sym-1975425"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161851 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDataInfoEXT && VULKAN_HPP_NAMESPACE::PushDataInfoEXT::setOffset(uint32_t offset_)
```

Границы Ctags · строки 161851–161855

```
161853 Записывает в offset значение offset_
161854 Возвращает std::move( *this )
```

<a id="sym-1975426"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161857 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDataInfoEXT & VULKAN_HPP_NAMESPACE::PushDataInfoEXT::setData(HostAddressRangeConstEXT const & data_)
```

Границы Ctags · строки 161857–161861

```
161859 Записывает в data значение data_
161860 Возвращает *this
```

<a id="sym-1975427"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161863 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDataInfoEXT && VULKAN_HPP_NAMESPACE::PushDataInfoEXT::setData(HostAddressRangeConstEXT const & data_)
```

Границы Ctags · строки 161863–161867

```
161865 Записывает в data значение data_
161866 Возвращает std::move( *this )
```

<a id="sym-1975428"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator VkPushDataInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161870 · function

```
VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator VkPushDataInfoEXT const&() const
```

Границы Ctags · строки 161870–161873

```
161872 Возвращает *reinterpret_cast<const VkPushDataInfoEXT *>( this )
```

<a id="sym-1975429"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator VkPushDataInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161875 · function

```
VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator VkPushDataInfoEXT&()
```

Границы Ctags · строки 161875–161878

```
161877 Возвращает *reinterpret_cast<VkPushDataInfoEXT *>( this )
```

<a id="sym-1975430"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator VkPushDataInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161880 · function

```
VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator VkPushDataInfoEXT const*() const
```

Границы Ctags · строки 161880–161883

```
161882 Возвращает reinterpret_cast<const VkPushDataInfoEXT *>( this )
```

<a id="sym-1975431"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator VkPushDataInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161885 · function

```
VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator VkPushDataInfoEXT*()
```

Границы Ctags · строки 161885–161888

```
161887 Возвращает reinterpret_cast<VkPushDataInfoEXT *>( this )
```

<a id="sym-1975432"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161891 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,HostAddressRangeConstEXT const &> VULKAN_HPP_NAMESPACE::PushDataInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, offset, data . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 161891–161894

```
161893 Возвращает std::tie( sType, pNext, offset, data )
```

<a id="sym-1975433"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161898 · prototype

```
auto VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator <=>(PushDataInfoEXT const &) const
```

Явное объявление · строки 161898–161898

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975434"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161900 · function

```
bool VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator ==(PushDataInfoEXT const & rhs) const
```

AST · строки 161900–161907

```
161902 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
161903   Возвращает this->reflect() == rhs.reflect()
161904   Ветка препроцессора — # else
161905     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( offset == rhs.offset ) && ( data == rhs.data )
```

<a id="sym-1975435"></a>

## VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161909 · function

```
bool VULKAN_HPP_NAMESPACE::PushDataInfoEXT::operator !=(PushDataInfoEXT const & rhs) const
```

AST · строки 161909–161912

```
161911 Возвращает !operator==( rhs )
```

<a id="sym-1975436"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::WriteDescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161945 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WriteDescriptorSet::WriteDescriptorSet(DescriptorSet dstSet_={},uint32_t dstBinding_={},uint32_t dstArrayElement_={},uint32_t descriptorCount_={},DescriptorType descriptorType_=DescriptorType::eSampler,const DescriptorImageInfo * pImageInfo_={},const DescriptorBufferInfo * pBufferInfo_={},const BufferView * pTexelBufferView_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 161945–161964

```
161963 Пустое тело функции.
```

<a id="sym-1975437"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::WriteDescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161966 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::WriteDescriptorSet::WriteDescriptorSet(WriteDescriptorSet const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975438"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::WriteDescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161968 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSet::WriteDescriptorSet(VkWriteDescriptorSet const & rhs)
```

AST · строки 161968–161968

```
161968 Инициализирует — : WriteDescriptorSet( *reinterpret_cast<WriteDescriptorSet const *>( &rhs ) )
161968 Пустое тело функции.
```

<a id="sym-1975439"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::WriteDescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 161971 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSet::WriteDescriptorSet(DescriptorSet dstSet_,uint32_t dstBinding_,uint32_t dstArrayElement_,DescriptorType descriptorType_,ArrayProxyNoTemporaries<const DescriptorImageInfo> const & imageInfo_,ArrayProxyNoTemporaries<const DescriptorBufferInfo> const & bufferInfo_={},ArrayProxyNoTemporaries<const BufferView> const & texelBufferView_={},const void * pNext_=nullptr)
```

AST · строки 161971–162000

```
161979 Инициализирует — : pNext( pNext_ ) , dstSet( dstSet_ ) , dstBinding( dstBinding_ ) , dstArrayElement( dstArrayElement_ ) , descriptorCount( static_cast<uint32_t>( !imageInfo_.empty() ? imageInfo_.size() : !bufferInfo_.empty() ? bufferInfo_.size() : texelBufferView_.size() ) ) , descriptorType( descriptorType_ ) , pImageInfo( imageInfo_.data() ) , pBufferInfo( bufferInfo_.data() ) , pTexelBufferView( texelBufferView_.data() )
161991 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
161992   Вызывает VULKAN_HPP_ASSERT( ( !imageInfo_.empty() + !bufferInfo_.empty() + !texelBufferView_.empty() ) <= 1 )
161993   Ветка препроцессора — # else
161994     Если ( 1 < ( !imageInfo_.empty() + !bufferInfo_.empty() + !texelBufferView_.empty() ) )
161996       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::WriteDescriptorSet::WriteDescriptorSet: 1 < ( !imageInfo_.empty() + !bufferInfo_.empty() + !texelBufferView_.empty() )" );
```

<a id="sym-1975440"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162003 · prototype

```
WriteDescriptorSet & VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator =(WriteDescriptorSet const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975441"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162006 · function

```
WriteDescriptorSet & VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator =(VkWriteDescriptorSet const & rhs)
```

Границы Ctags · строки 162006–162010

```
162008 Записывает в *this значение *reinterpret_cast<WriteDescriptorSet const *>( &rhs )
162009 Возвращает *this
```

<a id="sym-1975442"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162013 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet & VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setPNext(const void * pNext_)
```

Границы Ctags · строки 162013–162017

```
162015 Записывает в pNext значение pNext_
162016 Возвращает *this
```

<a id="sym-1975443"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162019 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet && VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setPNext(const void * pNext_)
```

Границы Ctags · строки 162019–162023

```
162021 Записывает в pNext значение pNext_
162022 Возвращает std::move( *this )
```

<a id="sym-1975444"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDstSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162025 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet & VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDstSet(DescriptorSet dstSet_)
```

Границы Ctags · строки 162025–162029

```
162027 Записывает в dstSet значение dstSet_
162028 Возвращает *this
```

<a id="sym-1975445"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDstSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162031 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet && VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDstSet(DescriptorSet dstSet_)
```

Границы Ctags · строки 162031–162035

```
162033 Записывает в dstSet значение dstSet_
162034 Возвращает std::move( *this )
```

<a id="sym-1975446"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDstBinding

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162037 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet & VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDstBinding(uint32_t dstBinding_)
```

Границы Ctags · строки 162037–162041

```
162039 Записывает в dstBinding значение dstBinding_
162040 Возвращает *this
```

<a id="sym-1975447"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDstBinding

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162043 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet && VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDstBinding(uint32_t dstBinding_)
```

Границы Ctags · строки 162043–162047

```
162045 Записывает в dstBinding значение dstBinding_
162046 Возвращает std::move( *this )
```

<a id="sym-1975448"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDstArrayElement

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162049 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet & VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDstArrayElement(uint32_t dstArrayElement_)
```

Границы Ctags · строки 162049–162053

```
162051 Записывает в dstArrayElement значение dstArrayElement_
162052 Возвращает *this
```

<a id="sym-1975449"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDstArrayElement

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162055 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet && VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDstArrayElement(uint32_t dstArrayElement_)
```

Границы Ctags · строки 162055–162059

```
162057 Записывает в dstArrayElement значение dstArrayElement_
162058 Возвращает std::move( *this )
```

<a id="sym-1975450"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDescriptorCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162061 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet & VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDescriptorCount(uint32_t descriptorCount_)
```

Границы Ctags · строки 162061–162065

```
162063 Записывает в descriptorCount значение descriptorCount_
162064 Возвращает *this
```

<a id="sym-1975451"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDescriptorCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162067 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet && VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDescriptorCount(uint32_t descriptorCount_)
```

Границы Ctags · строки 162067–162071

```
162069 Записывает в descriptorCount значение descriptorCount_
162070 Возвращает std::move( *this )
```

<a id="sym-1975452"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDescriptorType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162073 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet & VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDescriptorType(DescriptorType descriptorType_)
```

Границы Ctags · строки 162073–162077

```
162075 Записывает в descriptorType значение descriptorType_
162076 Возвращает *this
```

<a id="sym-1975453"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDescriptorType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162079 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet && VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setDescriptorType(DescriptorType descriptorType_)
```

Границы Ctags · строки 162079–162083

```
162081 Записывает в descriptorType значение descriptorType_
162082 Возвращает std::move( *this )
```

<a id="sym-1975454"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setPImageInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162085 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet & VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setPImageInfo(const DescriptorImageInfo * pImageInfo_)
```

Границы Ctags · строки 162085–162089

```
162087 Записывает в pImageInfo значение pImageInfo_
162088 Возвращает *this
```

<a id="sym-1975455"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setPImageInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162091 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet && VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setPImageInfo(const DescriptorImageInfo * pImageInfo_)
```

Границы Ctags · строки 162091–162095

```
162093 Записывает в pImageInfo значение pImageInfo_
162094 Возвращает std::move( *this )
```

<a id="sym-1975456"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setImageInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162098 · function

```
WriteDescriptorSet & VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setImageInfo(ArrayProxyNoTemporaries<const DescriptorImageInfo> const & imageInfo_)
```

Границы Ctags · строки 162098–162103

```
162100 Записывает в descriptorCount значение static_cast<uint32_t>( imageInfo_.size() )
162101 Записывает в pImageInfo значение imageInfo_.data()
162102 Возвращает *this
```

<a id="sym-1975457"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setPBufferInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162106 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet & VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setPBufferInfo(const DescriptorBufferInfo * pBufferInfo_)
```

Границы Ctags · строки 162106–162110

```
162108 Записывает в pBufferInfo значение pBufferInfo_
162109 Возвращает *this
```

<a id="sym-1975458"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setPBufferInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162112 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet && VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setPBufferInfo(const DescriptorBufferInfo * pBufferInfo_)
```

Границы Ctags · строки 162112–162116

```
162114 Записывает в pBufferInfo значение pBufferInfo_
162115 Возвращает std::move( *this )
```

<a id="sym-1975459"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setBufferInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162119 · function

```
WriteDescriptorSet & VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setBufferInfo(ArrayProxyNoTemporaries<const DescriptorBufferInfo> const & bufferInfo_)
```

Границы Ctags · строки 162119–162124

```
162121 Записывает в descriptorCount значение static_cast<uint32_t>( bufferInfo_.size() )
162122 Записывает в pBufferInfo значение bufferInfo_.data()
162123 Возвращает *this
```

<a id="sym-1975460"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setPTexelBufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162127 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet & VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setPTexelBufferView(const BufferView * pTexelBufferView_)
```

Границы Ctags · строки 162127–162131

```
162129 Записывает в pTexelBufferView значение pTexelBufferView_
162130 Возвращает *this
```

<a id="sym-1975461"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setPTexelBufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162133 · function

```
VULKAN_HPP_CONSTEXPR_14 WriteDescriptorSet && VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setPTexelBufferView(const BufferView * pTexelBufferView_)
```

Границы Ctags · строки 162133–162137

```
162135 Записывает в pTexelBufferView значение pTexelBufferView_
162136 Возвращает std::move( *this )
```

<a id="sym-1975462"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setTexelBufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162140 · function

```
WriteDescriptorSet & VULKAN_HPP_NAMESPACE::WriteDescriptorSet::setTexelBufferView(ArrayProxyNoTemporaries<const BufferView> const & texelBufferView_)
```

Границы Ctags · строки 162140–162145

```
162142 Записывает в descriptorCount значение static_cast<uint32_t>( texelBufferView_.size() )
162143 Записывает в pTexelBufferView значение texelBufferView_.data()
162144 Возвращает *this
```

<a id="sym-1975463"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator VkWriteDescriptorSet const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162149 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator VkWriteDescriptorSet const&() const
```

Границы Ctags · строки 162149–162152

```
162151 Возвращает *reinterpret_cast<const VkWriteDescriptorSet *>( this )
```

<a id="sym-1975464"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator VkWriteDescriptorSet&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162154 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator VkWriteDescriptorSet&()
```

Границы Ctags · строки 162154–162157

```
162156 Возвращает *reinterpret_cast<VkWriteDescriptorSet *>( this )
```

<a id="sym-1975465"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator VkWriteDescriptorSet const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162159 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator VkWriteDescriptorSet const*() const
```

Границы Ctags · строки 162159–162162

```
162161 Возвращает reinterpret_cast<const VkWriteDescriptorSet *>( this )
```

<a id="sym-1975466"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator VkWriteDescriptorSet*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162164 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator VkWriteDescriptorSet*()
```

Границы Ctags · строки 162164–162167

```
162166 Возвращает reinterpret_cast<VkWriteDescriptorSet *>( this )
```

<a id="sym-1975467"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162180 · function

```
VULKAN_HPP_NAMESPACE::WriteDescriptorSet::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, dstSet, dstBinding, dstArrayElement, descriptorCount, descriptorType, pImageInfo, pBufferInfo, pTexelBufferView . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162180–162183

```
162182 Возвращает std::tie( sType, pNext, dstSet, dstBinding, dstArrayElement, descriptorCount, descriptorType, pImageInfo, pBufferInfo, pTexelBufferView )
```

<a id="sym-1975468"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162187 · prototype

```
auto VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator <=>(WriteDescriptorSet const &) const
```

Явное объявление · строки 162187–162187

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975469"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162189 · function

```
bool VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator ==(WriteDescriptorSet const & rhs) const
```

AST · строки 162189–162198

```
162191 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
162192   Возвращает this->reflect() == rhs.reflect()
162193   Ветка препроцессора — # else
162194     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( dstSet == rhs.dstSet ) && ( dstBinding == rhs.dstBinding ) && ( dstArrayElement == rhs.dstArrayElement ) && ( descriptorCount == rhs.descriptorCount ) && ( descriptorType == rhs.descriptorType ) && ( pImageInfo == rhs.pImageInfo ) && ( pBufferInfo == rhs.pBufferInfo ) && ( pTexelBufferView == rhs.pTexelBufferView )
```

<a id="sym-1975470"></a>

## VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162200 · function

```
bool VULKAN_HPP_NAMESPACE::WriteDescriptorSet::operator !=(WriteDescriptorSet const & rhs) const
```

AST · строки 162200–162203

```
162202 Возвращает !operator==( rhs )
```

<a id="sym-1975471"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::PushDescriptorSetInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162242 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::PushDescriptorSetInfo(ShaderStageFlags stageFlags_={},PipelineLayout layout_={},uint32_t set_={},uint32_t descriptorWriteCount_={},const WriteDescriptorSet * pDescriptorWrites_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 162242–162255

```
162254 Пустое тело функции.
```

<a id="sym-1975472"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::PushDescriptorSetInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162257 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::PushDescriptorSetInfo(PushDescriptorSetInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975473"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::PushDescriptorSetInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162259 · function

```
VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::PushDescriptorSetInfo(VkPushDescriptorSetInfo const & rhs)
```

AST · строки 162259–162262

```
162260 Инициализирует — : PushDescriptorSetInfo( *reinterpret_cast<PushDescriptorSetInfo const *>( &rhs ) )
162261 Пустое тело функции.
```

<a id="sym-1975474"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::PushDescriptorSetInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162265 · function

```
VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::PushDescriptorSetInfo(ShaderStageFlags stageFlags_,PipelineLayout layout_,uint32_t set_,ArrayProxyNoTemporaries<const WriteDescriptorSet> const & descriptorWrites_,const void * pNext_=nullptr)
```

AST · строки 162265–162277

```
162270 Инициализирует — : pNext( pNext_ ) , stageFlags( stageFlags_ ) , layout( layout_ ) , set( set_ ) , descriptorWriteCount( static_cast<uint32_t>( descriptorWrites_.size() ) ) , pDescriptorWrites( descriptorWrites_.data() )
162276 Пустое тело функции.
```

<a id="sym-1975475"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162280 · prototype

```
PushDescriptorSetInfo & VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator =(PushDescriptorSetInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975476"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162283 · function

```
PushDescriptorSetInfo & VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator =(VkPushDescriptorSetInfo const & rhs)
```

Границы Ctags · строки 162283–162287

```
162285 Записывает в *this значение *reinterpret_cast<PushDescriptorSetInfo const *>( &rhs )
162286 Возвращает *this
```

<a id="sym-1975477"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162290 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetInfo & VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 162290–162294

```
162292 Записывает в pNext значение pNext_
162293 Возвращает *this
```

<a id="sym-1975478"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162296 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetInfo && VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 162296–162300

```
162298 Записывает в pNext значение pNext_
162299 Возвращает std::move( *this )
```

<a id="sym-1975479"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setStageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162302 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetInfo & VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setStageFlags(ShaderStageFlags stageFlags_)
```

Границы Ctags · строки 162302–162306

```
162304 Записывает в stageFlags значение stageFlags_
162305 Возвращает *this
```

<a id="sym-1975480"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setStageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162308 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetInfo && VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setStageFlags(ShaderStageFlags stageFlags_)
```

Границы Ctags · строки 162308–162312

```
162310 Записывает в stageFlags значение stageFlags_
162311 Возвращает std::move( *this )
```

<a id="sym-1975481"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162314 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetInfo & VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 162314–162318

```
162316 Записывает в layout значение layout_
162317 Возвращает *this
```

<a id="sym-1975482"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162320 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetInfo && VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 162320–162324

```
162322 Записывает в layout значение layout_
162323 Возвращает std::move( *this )
```

<a id="sym-1975483"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162326 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetInfo & VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setSet(uint32_t set_)
```

Границы Ctags · строки 162326–162330

```
162328 Записывает в set значение set_
162329 Возвращает *this
```

<a id="sym-1975484"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162332 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetInfo && VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setSet(uint32_t set_)
```

Границы Ctags · строки 162332–162336

```
162334 Записывает в set значение set_
162335 Возвращает std::move( *this )
```

<a id="sym-1975485"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setDescriptorWriteCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162338 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetInfo & VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setDescriptorWriteCount(uint32_t descriptorWriteCount_)
```

Границы Ctags · строки 162338–162342

```
162340 Записывает в descriptorWriteCount значение descriptorWriteCount_
162341 Возвращает *this
```

<a id="sym-1975486"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setDescriptorWriteCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162344 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetInfo && VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setDescriptorWriteCount(uint32_t descriptorWriteCount_)
```

Границы Ctags · строки 162344–162348

```
162346 Записывает в descriptorWriteCount значение descriptorWriteCount_
162347 Возвращает std::move( *this )
```

<a id="sym-1975487"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setPDescriptorWrites

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162350 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetInfo & VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setPDescriptorWrites(const WriteDescriptorSet * pDescriptorWrites_)
```

Границы Ctags · строки 162350–162354

```
162352 Записывает в pDescriptorWrites значение pDescriptorWrites_
162353 Возвращает *this
```

<a id="sym-1975488"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setPDescriptorWrites

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162356 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetInfo && VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setPDescriptorWrites(const WriteDescriptorSet * pDescriptorWrites_)
```

Границы Ctags · строки 162356–162360

```
162358 Записывает в pDescriptorWrites значение pDescriptorWrites_
162359 Возвращает std::move( *this )
```

<a id="sym-1975489"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setDescriptorWrites

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162363 · function

```
PushDescriptorSetInfo & VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::setDescriptorWrites(ArrayProxyNoTemporaries<const WriteDescriptorSet> const & descriptorWrites_)
```

Границы Ctags · строки 162363–162368

```
162365 Записывает в descriptorWriteCount значение static_cast<uint32_t>( descriptorWrites_.size() )
162366 Записывает в pDescriptorWrites значение descriptorWrites_.data()
162367 Возвращает *this
```

<a id="sym-1975490"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator VkPushDescriptorSetInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162372 · function

```
VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator VkPushDescriptorSetInfo const&() const
```

Границы Ctags · строки 162372–162375

```
162374 Возвращает *reinterpret_cast<const VkPushDescriptorSetInfo *>( this )
```

<a id="sym-1975491"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator VkPushDescriptorSetInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162377 · function

```
VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator VkPushDescriptorSetInfo&()
```

Границы Ctags · строки 162377–162380

```
162379 Возвращает *reinterpret_cast<VkPushDescriptorSetInfo *>( this )
```

<a id="sym-1975492"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator VkPushDescriptorSetInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162382 · function

```
VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator VkPushDescriptorSetInfo const*() const
```

Границы Ctags · строки 162382–162385

```
162384 Возвращает reinterpret_cast<const VkPushDescriptorSetInfo *>( this )
```

<a id="sym-1975493"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator VkPushDescriptorSetInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162387 · function

```
VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator VkPushDescriptorSetInfo*()
```

Границы Ctags · строки 162387–162390

```
162389 Возвращает reinterpret_cast<VkPushDescriptorSetInfo *>( this )
```

<a id="sym-1975494"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162400 · function

```
VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stageFlags, layout, set, descriptorWriteCount, pDescriptorWrites . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162400–162403

```
162402 Возвращает std::tie( sType, pNext, stageFlags, layout, set, descriptorWriteCount, pDescriptorWrites )
```

<a id="sym-1975495"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162407 · prototype

```
auto VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator <=>(PushDescriptorSetInfo const &) const
```

Явное объявление · строки 162407–162407

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975496"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162409 · function

```
bool VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator ==(PushDescriptorSetInfo const & rhs) const
```

AST · строки 162409–162417

```
162411 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
162412   Возвращает this->reflect() == rhs.reflect()
162413   Ветка препроцессора — # else
162414     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( stageFlags == rhs.stageFlags ) && ( layout == rhs.layout ) && ( set == rhs.set ) && ( descriptorWriteCount == rhs.descriptorWriteCount ) && ( pDescriptorWrites == rhs.pDescriptorWrites )
```

<a id="sym-1975497"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162419 · function

```
bool VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo::operator !=(PushDescriptorSetInfo const & rhs) const
```

AST · строки 162419–162422

```
162421 Возвращает !operator==( rhs )
```

<a id="sym-1975498"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::PushDescriptorSetWithTemplateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162461 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::PushDescriptorSetWithTemplateInfo(DescriptorUpdateTemplate descriptorUpdateTemplate_={},PipelineLayout layout_={},uint32_t set_={},const void * pData_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 162461–162472

```
162471 Пустое тело функции.
```

<a id="sym-1975499"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::PushDescriptorSetWithTemplateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162474 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::PushDescriptorSetWithTemplateInfo(PushDescriptorSetWithTemplateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975500"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::PushDescriptorSetWithTemplateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162476 · function

```
VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::PushDescriptorSetWithTemplateInfo(VkPushDescriptorSetWithTemplateInfo const & rhs)
```

AST · строки 162476–162479

```
162477 Инициализирует — : PushDescriptorSetWithTemplateInfo( *reinterpret_cast<PushDescriptorSetWithTemplateInfo const *>( &rhs ) )
162478 Пустое тело функции.
```

<a id="sym-1975501"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162481 · prototype

```
PushDescriptorSetWithTemplateInfo & VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator =(PushDescriptorSetWithTemplateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975502"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162484 · function

```
PushDescriptorSetWithTemplateInfo & VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator =(VkPushDescriptorSetWithTemplateInfo const & rhs)
```

Границы Ctags · строки 162484–162488

```
162486 Записывает в *this значение *reinterpret_cast<PushDescriptorSetWithTemplateInfo const *>( &rhs )
162487 Возвращает *this
```

<a id="sym-1975503"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162491 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetWithTemplateInfo & VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 162491–162495

```
162493 Записывает в pNext значение pNext_
162494 Возвращает *this
```

<a id="sym-1975504"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162497 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetWithTemplateInfo && VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 162497–162501

```
162499 Записывает в pNext значение pNext_
162500 Возвращает std::move( *this )
```

<a id="sym-1975505"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setDescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162503 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetWithTemplateInfo & VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setDescriptorUpdateTemplate(DescriptorUpdateTemplate descriptorUpdateTemplate_)
```

Границы Ctags · строки 162503–162508

```
162506 Записывает в descriptorUpdateTemplate значение descriptorUpdateTemplate_
162507 Возвращает *this
```

<a id="sym-1975506"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setDescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162510 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetWithTemplateInfo && VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setDescriptorUpdateTemplate(DescriptorUpdateTemplate descriptorUpdateTemplate_)
```

Границы Ctags · строки 162510–162515

```
162513 Записывает в descriptorUpdateTemplate значение descriptorUpdateTemplate_
162514 Возвращает std::move( *this )
```

<a id="sym-1975507"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162517 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetWithTemplateInfo & VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 162517–162521

```
162519 Записывает в layout значение layout_
162520 Возвращает *this
```

<a id="sym-1975508"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162523 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetWithTemplateInfo && VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 162523–162527

```
162525 Записывает в layout значение layout_
162526 Возвращает std::move( *this )
```

<a id="sym-1975509"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162529 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetWithTemplateInfo & VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setSet(uint32_t set_)
```

Границы Ctags · строки 162529–162533

```
162531 Записывает в set значение set_
162532 Возвращает *this
```

<a id="sym-1975510"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162535 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetWithTemplateInfo && VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setSet(uint32_t set_)
```

Границы Ctags · строки 162535–162539

```
162537 Записывает в set значение set_
162538 Возвращает std::move( *this )
```

<a id="sym-1975511"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setPData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162541 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetWithTemplateInfo & VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setPData(const void * pData_)
```

Границы Ctags · строки 162541–162545

```
162543 Записывает в pData значение pData_
162544 Возвращает *this
```

<a id="sym-1975512"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setPData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162547 · function

```
VULKAN_HPP_CONSTEXPR_14 PushDescriptorSetWithTemplateInfo && VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::setPData(const void * pData_)
```

Границы Ctags · строки 162547–162551

```
162549 Записывает в pData значение pData_
162550 Возвращает std::move( *this )
```

<a id="sym-1975513"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator VkPushDescriptorSetWithTemplateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162554 · function

```
VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator VkPushDescriptorSetWithTemplateInfo const&() const
```

Границы Ctags · строки 162554–162557

```
162556 Возвращает *reinterpret_cast<const VkPushDescriptorSetWithTemplateInfo *>( this )
```

<a id="sym-1975514"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator VkPushDescriptorSetWithTemplateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162559 · function

```
VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator VkPushDescriptorSetWithTemplateInfo&()
```

Границы Ctags · строки 162559–162562

```
162561 Возвращает *reinterpret_cast<VkPushDescriptorSetWithTemplateInfo *>( this )
```

<a id="sym-1975515"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator VkPushDescriptorSetWithTemplateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162564 · function

```
VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator VkPushDescriptorSetWithTemplateInfo const*() const
```

Границы Ctags · строки 162564–162567

```
162566 Возвращает reinterpret_cast<const VkPushDescriptorSetWithTemplateInfo *>( this )
```

<a id="sym-1975516"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator VkPushDescriptorSetWithTemplateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162569 · function

```
VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator VkPushDescriptorSetWithTemplateInfo*()
```

Границы Ctags · строки 162569–162572

```
162571 Возвращает reinterpret_cast<VkPushDescriptorSetWithTemplateInfo *>( this )
```

<a id="sym-1975517"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162576 · function

```
VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, descriptorUpdateTemplate, layout, set, pData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162576–162579

```
162578 Возвращает std::tie( sType, pNext, descriptorUpdateTemplate, layout, set, pData )
```

<a id="sym-1975518"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162583 · prototype

```
auto VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator <=>(PushDescriptorSetWithTemplateInfo const &) const
```

Явное объявление · строки 162583–162583

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975519"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162585 · function

```
bool VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator ==(PushDescriptorSetWithTemplateInfo const & rhs) const
```

AST · строки 162585–162593

```
162587 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
162588   Возвращает this->reflect() == rhs.reflect()
162589   Ветка препроцессора — # else
162590     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( descriptorUpdateTemplate == rhs.descriptorUpdateTemplate ) && ( layout == rhs.layout ) && ( set == rhs.set ) && ( pData == rhs.pData )
```

<a id="sym-1975520"></a>

## VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162595 · function

```
bool VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo::operator !=(PushDescriptorSetWithTemplateInfo const & rhs) const
```

AST · строки 162595–162598

```
162597 Возвращает !operator==( rhs )
```

<a id="sym-1975521"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::QueryLowLatencySupportNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162635 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::QueryLowLatencySupportNV(void * pQueriedLowLatencyData_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 162635–162639

```
162638 Пустое тело функции.
```

<a id="sym-1975522"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::QueryLowLatencySupportNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162641 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::QueryLowLatencySupportNV(QueryLowLatencySupportNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975523"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::QueryLowLatencySupportNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162643 · function

```
VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::QueryLowLatencySupportNV(VkQueryLowLatencySupportNV const & rhs)
```

AST · строки 162643–162646

```
162644 Инициализирует — : QueryLowLatencySupportNV( *reinterpret_cast<QueryLowLatencySupportNV const *>( &rhs ) )
162645 Пустое тело функции.
```

<a id="sym-1975524"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162648 · prototype

```
QueryLowLatencySupportNV & VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator =(QueryLowLatencySupportNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975525"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162651 · function

```
QueryLowLatencySupportNV & VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator =(VkQueryLowLatencySupportNV const & rhs)
```

Границы Ctags · строки 162651–162655

```
162653 Записывает в *this значение *reinterpret_cast<QueryLowLatencySupportNV const *>( &rhs )
162654 Возвращает *this
```

<a id="sym-1975526"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162658 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryLowLatencySupportNV & VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 162658–162662

```
162660 Записывает в pNext значение pNext_
162661 Возвращает *this
```

<a id="sym-1975527"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162664 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryLowLatencySupportNV && VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 162664–162668

```
162666 Записывает в pNext значение pNext_
162667 Возвращает std::move( *this )
```

<a id="sym-1975528"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::setPQueriedLowLatencyData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162670 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryLowLatencySupportNV & VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::setPQueriedLowLatencyData(void * pQueriedLowLatencyData_)
```

Границы Ctags · строки 162670–162674

```
162672 Записывает в pQueriedLowLatencyData значение pQueriedLowLatencyData_
162673 Возвращает *this
```

<a id="sym-1975529"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::setPQueriedLowLatencyData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162676 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryLowLatencySupportNV && VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::setPQueriedLowLatencyData(void * pQueriedLowLatencyData_)
```

Границы Ctags · строки 162676–162680

```
162678 Записывает в pQueriedLowLatencyData значение pQueriedLowLatencyData_
162679 Возвращает std::move( *this )
```

<a id="sym-1975530"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator VkQueryLowLatencySupportNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162683 · function

```
VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator VkQueryLowLatencySupportNV const&() const
```

Границы Ctags · строки 162683–162686

```
162685 Возвращает *reinterpret_cast<const VkQueryLowLatencySupportNV *>( this )
```

<a id="sym-1975531"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator VkQueryLowLatencySupportNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162688 · function

```
VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator VkQueryLowLatencySupportNV&()
```

Границы Ctags · строки 162688–162691

```
162690 Возвращает *reinterpret_cast<VkQueryLowLatencySupportNV *>( this )
```

<a id="sym-1975532"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator VkQueryLowLatencySupportNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162693 · function

```
VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator VkQueryLowLatencySupportNV const*() const
```

Границы Ctags · строки 162693–162696

```
162695 Возвращает reinterpret_cast<const VkQueryLowLatencySupportNV *>( this )
```

<a id="sym-1975533"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator VkQueryLowLatencySupportNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162698 · function

```
VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator VkQueryLowLatencySupportNV*()
```

Границы Ctags · строки 162698–162701

```
162700 Возвращает reinterpret_cast<VkQueryLowLatencySupportNV *>( this )
```

<a id="sym-1975534"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162704 · function

```
std::tuple<StructureType const &,const void * const &,void * const &> VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pQueriedLowLatencyData . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 162704–162707

```
162706 Возвращает std::tie( sType, pNext, pQueriedLowLatencyData )
```

<a id="sym-1975535"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162711 · prototype

```
auto VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator <=>(QueryLowLatencySupportNV const &) const
```

Явное объявление · строки 162711–162711

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975536"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162713 · function

```
bool VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator ==(QueryLowLatencySupportNV const & rhs) const
```

AST · строки 162713–162720

```
162715 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
162716   Возвращает this->reflect() == rhs.reflect()
162717   Ветка препроцессора — # else
162718     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pQueriedLowLatencyData == rhs.pQueriedLowLatencyData )
```

<a id="sym-1975537"></a>

## VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162722 · function

```
bool VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV::operator !=(QueryLowLatencySupportNV const & rhs) const
```

AST · строки 162722–162725

```
162724 Возвращает !operator==( rhs )
```

<a id="sym-1975538"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::QueryPoolCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162757 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::QueryPoolCreateInfo(QueryPoolCreateFlags flags_={},QueryType queryType_=QueryType::eOcclusion,uint32_t queryCount_={},QueryPipelineStatisticFlags pipelineStatistics_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 162757–162768

```
162767 Пустое тело функции.
```

<a id="sym-1975539"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::QueryPoolCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162770 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::QueryPoolCreateInfo(QueryPoolCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975540"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::QueryPoolCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162772 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::QueryPoolCreateInfo(VkQueryPoolCreateInfo const & rhs)
```

AST · строки 162772–162774

```
162772 Инициализирует — : QueryPoolCreateInfo( *reinterpret_cast<QueryPoolCreateInfo const *>( &rhs ) )
162773 Пустое тело функции.
```

<a id="sym-1975541"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162776 · prototype

```
QueryPoolCreateInfo & VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator =(QueryPoolCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975542"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162779 · function

```
QueryPoolCreateInfo & VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator =(VkQueryPoolCreateInfo const & rhs)
```

Границы Ctags · строки 162779–162783

```
162781 Записывает в *this значение *reinterpret_cast<QueryPoolCreateInfo const *>( &rhs )
162782 Возвращает *this
```

<a id="sym-1975543"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162786 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolCreateInfo & VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 162786–162790

```
162788 Записывает в pNext значение pNext_
162789 Возвращает *this
```

<a id="sym-1975544"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162792 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolCreateInfo && VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 162792–162796

```
162794 Записывает в pNext значение pNext_
162795 Возвращает std::move( *this )
```

<a id="sym-1975545"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162798 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolCreateInfo & VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setFlags(QueryPoolCreateFlags flags_)
```

Границы Ctags · строки 162798–162802

```
162800 Записывает в flags значение flags_
162801 Возвращает *this
```

<a id="sym-1975546"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162804 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolCreateInfo && VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setFlags(QueryPoolCreateFlags flags_)
```

Границы Ctags · строки 162804–162808

```
162806 Записывает в flags значение flags_
162807 Возвращает std::move( *this )
```

<a id="sym-1975547"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setQueryType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162810 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolCreateInfo & VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setQueryType(QueryType queryType_)
```

Границы Ctags · строки 162810–162814

```
162812 Записывает в queryType значение queryType_
162813 Возвращает *this
```

<a id="sym-1975548"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setQueryType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162816 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolCreateInfo && VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setQueryType(QueryType queryType_)
```

Границы Ctags · строки 162816–162820

```
162818 Записывает в queryType значение queryType_
162819 Возвращает std::move( *this )
```

<a id="sym-1975549"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setQueryCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162822 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolCreateInfo & VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setQueryCount(uint32_t queryCount_)
```

Границы Ctags · строки 162822–162826

```
162824 Записывает в queryCount значение queryCount_
162825 Возвращает *this
```

<a id="sym-1975550"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setQueryCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162828 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolCreateInfo && VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setQueryCount(uint32_t queryCount_)
```

Границы Ctags · строки 162828–162832

```
162830 Записывает в queryCount значение queryCount_
162831 Возвращает std::move( *this )
```

<a id="sym-1975551"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setPipelineStatistics

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162834 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolCreateInfo & VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setPipelineStatistics(QueryPipelineStatisticFlags pipelineStatistics_)
```

Границы Ctags · строки 162834–162838

```
162836 Записывает в pipelineStatistics значение pipelineStatistics_
162837 Возвращает *this
```

<a id="sym-1975552"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setPipelineStatistics

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162840 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolCreateInfo && VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::setPipelineStatistics(QueryPipelineStatisticFlags pipelineStatistics_)
```

Границы Ctags · строки 162840–162844

```
162842 Записывает в pipelineStatistics значение pipelineStatistics_
162843 Возвращает std::move( *this )
```

<a id="sym-1975553"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator VkQueryPoolCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162847 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator VkQueryPoolCreateInfo const&() const
```

Границы Ctags · строки 162847–162850

```
162849 Возвращает *reinterpret_cast<const VkQueryPoolCreateInfo *>( this )
```

<a id="sym-1975554"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator VkQueryPoolCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162852 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator VkQueryPoolCreateInfo&()
```

Границы Ctags · строки 162852–162855

```
162854 Возвращает *reinterpret_cast<VkQueryPoolCreateInfo *>( this )
```

<a id="sym-1975555"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator VkQueryPoolCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162857 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator VkQueryPoolCreateInfo const*() const
```

Границы Ctags · строки 162857–162860

```
162859 Возвращает reinterpret_cast<const VkQueryPoolCreateInfo *>( this )
```

<a id="sym-1975556"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator VkQueryPoolCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162862 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator VkQueryPoolCreateInfo*()
```

Границы Ctags · строки 162862–162865

```
162864 Возвращает reinterpret_cast<VkQueryPoolCreateInfo *>( this )
```

<a id="sym-1975557"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162870 · function

```
std::tuple<StructureType const &,const void * const &,QueryPoolCreateFlags const &,QueryType const &,uint32_t const &,QueryPipelineStatisticFlags const &> VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, queryType, queryCount, pipelineStatistics . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162870–162873

```
162872 Возвращает std::tie( sType, pNext, flags, queryType, queryCount, pipelineStatistics )
```

<a id="sym-1975558"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162877 · prototype

```
auto VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator <=>(QueryPoolCreateInfo const &) const
```

Явное объявление · строки 162877–162877

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975559"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162879 · function

```
bool VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator ==(QueryPoolCreateInfo const & rhs) const
```

AST · строки 162879–162887

```
162881 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
162882   Возвращает this->reflect() == rhs.reflect()
162883   Ветка препроцессора — # else
162884     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( queryType == rhs.queryType ) && ( queryCount == rhs.queryCount ) && ( pipelineStatistics == rhs.pipelineStatistics )
```

<a id="sym-1975560"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162889 · function

```
bool VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo::operator !=(QueryPoolCreateInfo const & rhs) const
```

AST · строки 162889–162892

```
162891 Возвращает !operator==( rhs )
```

<a id="sym-1975561"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::QueryPoolPerformanceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162928 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::QueryPoolPerformanceCreateInfoKHR(uint32_t queueFamilyIndex_={},uint32_t counterIndexCount_={},const uint32_t * pCounterIndices_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 162928–162937

```
162936 Пустое тело функции.
```

<a id="sym-1975562"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::QueryPoolPerformanceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162939 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::QueryPoolPerformanceCreateInfoKHR(QueryPoolPerformanceCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975563"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::QueryPoolPerformanceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162941 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::QueryPoolPerformanceCreateInfoKHR(VkQueryPoolPerformanceCreateInfoKHR const & rhs)
```

AST · строки 162941–162944

```
162942 Инициализирует — : QueryPoolPerformanceCreateInfoKHR( *reinterpret_cast<QueryPoolPerformanceCreateInfoKHR const *>( &rhs ) )
162943 Пустое тело функции.
```

<a id="sym-1975564"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::QueryPoolPerformanceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162947 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::QueryPoolPerformanceCreateInfoKHR(uint32_t queueFamilyIndex_,ArrayProxyNoTemporaries<const uint32_t> const & counterIndices_,const void * pNext_=nullptr)
```

AST · строки 162947–162955

```
162950 Инициализирует — : pNext( pNext_ ) , queueFamilyIndex( queueFamilyIndex_ ) , counterIndexCount( static_cast<uint32_t>( counterIndices_.size() ) ) , pCounterIndices( counterIndices_.data() )
162954 Пустое тело функции.
```

<a id="sym-1975565"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162958 · prototype

```
QueryPoolPerformanceCreateInfoKHR & VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator =(QueryPoolPerformanceCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975566"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162961 · function

```
QueryPoolPerformanceCreateInfoKHR & VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator =(VkQueryPoolPerformanceCreateInfoKHR const & rhs)
```

Границы Ctags · строки 162961–162965

```
162963 Записывает в *this значение *reinterpret_cast<QueryPoolPerformanceCreateInfoKHR const *>( &rhs )
162964 Возвращает *this
```

<a id="sym-1975567"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162968 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolPerformanceCreateInfoKHR & VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 162968–162972

```
162970 Записывает в pNext значение pNext_
162971 Возвращает *this
```

<a id="sym-1975568"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162974 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolPerformanceCreateInfoKHR && VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 162974–162978

```
162976 Записывает в pNext значение pNext_
162977 Возвращает std::move( *this )
```

<a id="sym-1975569"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setQueueFamilyIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162980 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolPerformanceCreateInfoKHR & VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setQueueFamilyIndex(uint32_t queueFamilyIndex_)
```

Границы Ctags · строки 162980–162984

```
162982 Записывает в queueFamilyIndex значение queueFamilyIndex_
162983 Возвращает *this
```

<a id="sym-1975570"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setQueueFamilyIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162986 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolPerformanceCreateInfoKHR && VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setQueueFamilyIndex(uint32_t queueFamilyIndex_)
```

Границы Ctags · строки 162986–162990

```
162988 Записывает в queueFamilyIndex значение queueFamilyIndex_
162989 Возвращает std::move( *this )
```

<a id="sym-1975571"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setCounterIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162992 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolPerformanceCreateInfoKHR & VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setCounterIndexCount(uint32_t counterIndexCount_)
```

Границы Ctags · строки 162992–162996

```
162994 Записывает в counterIndexCount значение counterIndexCount_
162995 Возвращает *this
```

<a id="sym-1975572"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setCounterIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 162998 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolPerformanceCreateInfoKHR && VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setCounterIndexCount(uint32_t counterIndexCount_)
```

Границы Ctags · строки 162998–163002

```
163000 Записывает в counterIndexCount значение counterIndexCount_
163001 Возвращает std::move( *this )
```

<a id="sym-1975573"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setPCounterIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163004 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolPerformanceCreateInfoKHR & VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setPCounterIndices(const uint32_t * pCounterIndices_)
```

Границы Ctags · строки 163004–163008

```
163006 Записывает в pCounterIndices значение pCounterIndices_
163007 Возвращает *this
```

<a id="sym-1975574"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setPCounterIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163010 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolPerformanceCreateInfoKHR && VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setPCounterIndices(const uint32_t * pCounterIndices_)
```

Границы Ctags · строки 163010–163014

```
163012 Записывает в pCounterIndices значение pCounterIndices_
163013 Возвращает std::move( *this )
```

<a id="sym-1975575"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setCounterIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163017 · function

```
QueryPoolPerformanceCreateInfoKHR & VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::setCounterIndices(ArrayProxyNoTemporaries<const uint32_t> const & counterIndices_)
```

Границы Ctags · строки 163017–163022

```
163019 Записывает в counterIndexCount значение static_cast<uint32_t>( counterIndices_.size() )
163020 Записывает в pCounterIndices значение counterIndices_.data()
163021 Возвращает *this
```

<a id="sym-1975576"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator VkQueryPoolPerformanceCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163026 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator VkQueryPoolPerformanceCreateInfoKHR const&() const
```

Границы Ctags · строки 163026–163029

```
163028 Возвращает *reinterpret_cast<const VkQueryPoolPerformanceCreateInfoKHR *>( this )
```

<a id="sym-1975577"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator VkQueryPoolPerformanceCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163031 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator VkQueryPoolPerformanceCreateInfoKHR&()
```

Границы Ctags · строки 163031–163034

```
163033 Возвращает *reinterpret_cast<VkQueryPoolPerformanceCreateInfoKHR *>( this )
```

<a id="sym-1975578"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator VkQueryPoolPerformanceCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163036 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator VkQueryPoolPerformanceCreateInfoKHR const*() const
```

Границы Ctags · строки 163036–163039

```
163038 Возвращает reinterpret_cast<const VkQueryPoolPerformanceCreateInfoKHR *>( this )
```

<a id="sym-1975579"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator VkQueryPoolPerformanceCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163041 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator VkQueryPoolPerformanceCreateInfoKHR*()
```

Границы Ctags · строки 163041–163044

```
163043 Возвращает reinterpret_cast<VkQueryPoolPerformanceCreateInfoKHR *>( this )
```

<a id="sym-1975580"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163047 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,uint32_t const &,const uint32_t * const &> VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, queueFamilyIndex, counterIndexCount, pCounterIndices . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 163047–163050

```
163049 Возвращает std::tie( sType, pNext, queueFamilyIndex, counterIndexCount, pCounterIndices )
```

<a id="sym-1975581"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163054 · prototype

```
auto VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator <=>(QueryPoolPerformanceCreateInfoKHR const &) const
```

Явное объявление · строки 163054–163054

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975582"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163056 · function

```
bool VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator ==(QueryPoolPerformanceCreateInfoKHR const & rhs) const
```

AST · строки 163056–163064

```
163058 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
163059   Возвращает this->reflect() == rhs.reflect()
163060   Ветка препроцессора — # else
163061     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( queueFamilyIndex == rhs.queueFamilyIndex ) && ( counterIndexCount == rhs.counterIndexCount ) && ( pCounterIndices == rhs.pCounterIndices )
```

<a id="sym-1975583"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163066 · function

```
bool VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR::operator !=(QueryPoolPerformanceCreateInfoKHR const & rhs) const
```

AST · строки 163066–163069

```
163068 Возвращает !operator==( rhs )
```

<a id="sym-1975584"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::QueryPoolPerformanceQueryCreateInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163105 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::QueryPoolPerformanceQueryCreateInfoINTEL(QueryPoolSamplingModeINTEL performanceCountersSampling_=QueryPoolSamplingModeINTEL::eManual,const void * pNext_=nullptr)
```

AST · строки 163105–163110

```
163107 Инициализирует — : pNext{ pNext_ } , performanceCountersSampling{ performanceCountersSampling_ }
163109 Пустое тело функции.
```

<a id="sym-1975585"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::QueryPoolPerformanceQueryCreateInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163112 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::QueryPoolPerformanceQueryCreateInfoINTEL(QueryPoolPerformanceQueryCreateInfoINTEL const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975586"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::QueryPoolPerformanceQueryCreateInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163114 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::QueryPoolPerformanceQueryCreateInfoINTEL(VkQueryPoolPerformanceQueryCreateInfoINTEL const & rhs)
```

AST · строки 163114–163117

```
163115 Инициализирует — : QueryPoolPerformanceQueryCreateInfoINTEL( *reinterpret_cast<QueryPoolPerformanceQueryCreateInfoINTEL const *>( &rhs ) )
163116 Пустое тело функции.
```

<a id="sym-1975587"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163119 · prototype

```
QueryPoolPerformanceQueryCreateInfoINTEL & VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator =(QueryPoolPerformanceQueryCreateInfoINTEL const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975588"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163122 · function

```
QueryPoolPerformanceQueryCreateInfoINTEL & VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator =(VkQueryPoolPerformanceQueryCreateInfoINTEL const & rhs)
```

Границы Ctags · строки 163122–163126

```
163124 Записывает в *this значение *reinterpret_cast<QueryPoolPerformanceQueryCreateInfoINTEL const *>( &rhs )
163125 Возвращает *this
```

<a id="sym-1975589"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163129 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolPerformanceQueryCreateInfoINTEL & VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::setPNext(const void * pNext_)
```

Границы Ctags · строки 163129–163133

```
163131 Записывает в pNext значение pNext_
163132 Возвращает *this
```

<a id="sym-1975590"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163135 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolPerformanceQueryCreateInfoINTEL && VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::setPNext(const void * pNext_)
```

Границы Ctags · строки 163135–163139

```
163137 Записывает в pNext значение pNext_
163138 Возвращает std::move( *this )
```

<a id="sym-1975591"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::setPerformanceCountersSampling

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163142 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolPerformanceQueryCreateInfoINTEL & VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::setPerformanceCountersSampling(QueryPoolSamplingModeINTEL performanceCountersSampling_)
```

AST · строки 163142–163147

```
163145 Записывает в performanceCountersSampling значение performanceCountersSampling_
163146 Возвращает *this
```

<a id="sym-1975592"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::setPerformanceCountersSampling

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163150 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolPerformanceQueryCreateInfoINTEL && VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::setPerformanceCountersSampling(QueryPoolSamplingModeINTEL performanceCountersSampling_)
```

AST · строки 163150–163155

```
163153 Записывает в performanceCountersSampling значение performanceCountersSampling_
163154 Возвращает std::move( *this )
```

<a id="sym-1975593"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator VkQueryPoolPerformanceQueryCreateInfoINTEL const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163158 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator VkQueryPoolPerformanceQueryCreateInfoINTEL const&() const
```

Границы Ctags · строки 163158–163161

```
163160 Возвращает *reinterpret_cast<const VkQueryPoolPerformanceQueryCreateInfoINTEL *>( this )
```

<a id="sym-1975594"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator VkQueryPoolPerformanceQueryCreateInfoINTEL&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163163 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator VkQueryPoolPerformanceQueryCreateInfoINTEL&()
```

Границы Ctags · строки 163163–163166

```
163165 Возвращает *reinterpret_cast<VkQueryPoolPerformanceQueryCreateInfoINTEL *>( this )
```

<a id="sym-1975595"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator VkQueryPoolPerformanceQueryCreateInfoINTEL const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163168 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator VkQueryPoolPerformanceQueryCreateInfoINTEL const*() const
```

Границы Ctags · строки 163168–163171

```
163170 Возвращает reinterpret_cast<const VkQueryPoolPerformanceQueryCreateInfoINTEL *>( this )
```

<a id="sym-1975596"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator VkQueryPoolPerformanceQueryCreateInfoINTEL*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163173 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator VkQueryPoolPerformanceQueryCreateInfoINTEL*()
```

Границы Ctags · строки 163173–163176

```
163175 Возвращает reinterpret_cast<VkQueryPoolPerformanceQueryCreateInfoINTEL *>( this )
```

<a id="sym-1975597"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163179 · function

```
std::tuple<StructureType const &,const void * const &,QueryPoolSamplingModeINTEL const &> VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, performanceCountersSampling . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 163179–163182

```
163181 Возвращает std::tie( sType, pNext, performanceCountersSampling )
```

<a id="sym-1975598"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163186 · prototype

```
auto VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator <=>(QueryPoolPerformanceQueryCreateInfoINTEL const &) const
```

Явное объявление · строки 163186–163186

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975599"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163188 · function

```
bool VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator ==(QueryPoolPerformanceQueryCreateInfoINTEL const & rhs) const
```

AST · строки 163188–163195

```
163190 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
163191   Возвращает this->reflect() == rhs.reflect()
163192   Ветка препроцессора — # else
163193     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( performanceCountersSampling == rhs.performanceCountersSampling )
```

<a id="sym-1975600"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163197 · function

```
bool VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL::operator !=(QueryPoolPerformanceQueryCreateInfoINTEL const & rhs) const
```

AST · строки 163197–163200

```
163199 Возвращает !operator==( rhs )
```

<a id="sym-1975601"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::QueryPoolVideoEncodeFeedbackCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163235 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::QueryPoolVideoEncodeFeedbackCreateInfoKHR(VideoEncodeFeedbackFlagsKHR encodeFeedbackFlags_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 163235–163240

```
163239 Пустое тело функции.
```

<a id="sym-1975602"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::QueryPoolVideoEncodeFeedbackCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163242 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::QueryPoolVideoEncodeFeedbackCreateInfoKHR(QueryPoolVideoEncodeFeedbackCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975603"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::QueryPoolVideoEncodeFeedbackCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163244 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::QueryPoolVideoEncodeFeedbackCreateInfoKHR(VkQueryPoolVideoEncodeFeedbackCreateInfoKHR const & rhs)
```

AST · строки 163244–163247

```
163245 Инициализирует — : QueryPoolVideoEncodeFeedbackCreateInfoKHR( *reinterpret_cast<QueryPoolVideoEncodeFeedbackCreateInfoKHR const *>( &rhs ) )
163246 Пустое тело функции.
```

<a id="sym-1975604"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163249 · prototype

```
QueryPoolVideoEncodeFeedbackCreateInfoKHR & VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator =(QueryPoolVideoEncodeFeedbackCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975605"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163252 · function

```
QueryPoolVideoEncodeFeedbackCreateInfoKHR & VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator =(VkQueryPoolVideoEncodeFeedbackCreateInfoKHR const & rhs)
```

Границы Ctags · строки 163252–163256

```
163254 Записывает в *this значение *reinterpret_cast<QueryPoolVideoEncodeFeedbackCreateInfoKHR const *>( &rhs )
163255 Возвращает *this
```

<a id="sym-1975606"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163259 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolVideoEncodeFeedbackCreateInfoKHR & VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 163259–163263

```
163261 Записывает в pNext значение pNext_
163262 Возвращает *this
```

<a id="sym-1975607"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163265 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolVideoEncodeFeedbackCreateInfoKHR && VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 163265–163269

```
163267 Записывает в pNext значение pNext_
163268 Возвращает std::move( *this )
```

<a id="sym-1975608"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::setEncodeFeedbackFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163271 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolVideoEncodeFeedbackCreateInfoKHR & VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::setEncodeFeedbackFlags(VideoEncodeFeedbackFlagsKHR encodeFeedbackFlags_)
```

Границы Ctags · строки 163271–163276

```
163274 Записывает в encodeFeedbackFlags значение encodeFeedbackFlags_
163275 Возвращает *this
```

<a id="sym-1975609"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::setEncodeFeedbackFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163278 · function

```
VULKAN_HPP_CONSTEXPR_14 QueryPoolVideoEncodeFeedbackCreateInfoKHR && VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::setEncodeFeedbackFlags(VideoEncodeFeedbackFlagsKHR encodeFeedbackFlags_)
```

Границы Ctags · строки 163278–163283

```
163281 Записывает в encodeFeedbackFlags значение encodeFeedbackFlags_
163282 Возвращает std::move( *this )
```

<a id="sym-1975610"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator VkQueryPoolVideoEncodeFeedbackCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163286 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator VkQueryPoolVideoEncodeFeedbackCreateInfoKHR const&() const
```

Границы Ctags · строки 163286–163289

```
163288 Возвращает *reinterpret_cast<const VkQueryPoolVideoEncodeFeedbackCreateInfoKHR *>( this )
```

<a id="sym-1975611"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator VkQueryPoolVideoEncodeFeedbackCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163291 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator VkQueryPoolVideoEncodeFeedbackCreateInfoKHR&()
```

Границы Ctags · строки 163291–163294

```
163293 Возвращает *reinterpret_cast<VkQueryPoolVideoEncodeFeedbackCreateInfoKHR *>( this )
```

<a id="sym-1975612"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator VkQueryPoolVideoEncodeFeedbackCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163296 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator VkQueryPoolVideoEncodeFeedbackCreateInfoKHR const*() const
```

Границы Ctags · строки 163296–163299

```
163298 Возвращает reinterpret_cast<const VkQueryPoolVideoEncodeFeedbackCreateInfoKHR *>( this )
```

<a id="sym-1975613"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator VkQueryPoolVideoEncodeFeedbackCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163301 · function

```
VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator VkQueryPoolVideoEncodeFeedbackCreateInfoKHR*()
```

Границы Ctags · строки 163301–163304

```
163303 Возвращает reinterpret_cast<VkQueryPoolVideoEncodeFeedbackCreateInfoKHR *>( this )
```

<a id="sym-1975614"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163307 · function

```
std::tuple<StructureType const &,const void * const &,VideoEncodeFeedbackFlagsKHR const &> VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, encodeFeedbackFlags . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 163307–163310

```
163309 Возвращает std::tie( sType, pNext, encodeFeedbackFlags )
```

<a id="sym-1975615"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163314 · prototype

```
auto VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator <=>(QueryPoolVideoEncodeFeedbackCreateInfoKHR const &) const
```

Явное объявление · строки 163314–163314

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975616"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163316 · function

```
bool VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator ==(QueryPoolVideoEncodeFeedbackCreateInfoKHR const & rhs) const
```

AST · строки 163316–163323

```
163318 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
163319   Возвращает this->reflect() == rhs.reflect()
163320   Ветка препроцессора — # else
163321     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( encodeFeedbackFlags == rhs.encodeFeedbackFlags )
```

<a id="sym-1975617"></a>

## VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163325 · function

```
bool VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR::operator !=(QueryPoolVideoEncodeFeedbackCreateInfoKHR const & rhs) const
```

AST · строки 163325–163328

```
163327 Возвращает !operator==( rhs )
```

<a id="sym-1975618"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::QueueFamilyCheckpointProperties2NV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163361 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::QueueFamilyCheckpointProperties2NV(PipelineStageFlags2 checkpointExecutionStageMask_={},void * pNext_=nullptr)
```

Границы Ctags · строки 163361–163366

```
163365 Пустое тело функции.
```

<a id="sym-1975619"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::QueueFamilyCheckpointProperties2NV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163368 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::QueueFamilyCheckpointProperties2NV(QueueFamilyCheckpointProperties2NV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975620"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::QueueFamilyCheckpointProperties2NV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163370 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::QueueFamilyCheckpointProperties2NV(VkQueueFamilyCheckpointProperties2NV const & rhs)
```

AST · строки 163370–163373

```
163371 Инициализирует — : QueueFamilyCheckpointProperties2NV( *reinterpret_cast<QueueFamilyCheckpointProperties2NV const *>( &rhs ) )
163372 Пустое тело функции.
```

<a id="sym-1975621"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163375 · prototype

```
QueueFamilyCheckpointProperties2NV & VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator =(QueueFamilyCheckpointProperties2NV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975622"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163378 · function

```
QueueFamilyCheckpointProperties2NV & VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator =(VkQueueFamilyCheckpointProperties2NV const & rhs)
```

Границы Ctags · строки 163378–163382

```
163380 Записывает в *this значение *reinterpret_cast<QueueFamilyCheckpointProperties2NV const *>( &rhs )
163381 Возвращает *this
```

<a id="sym-1975623"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator VkQueueFamilyCheckpointProperties2NV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163384 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator VkQueueFamilyCheckpointProperties2NV const&() const
```

Границы Ctags · строки 163384–163387

```
163386 Возвращает *reinterpret_cast<const VkQueueFamilyCheckpointProperties2NV *>( this )
```

<a id="sym-1975624"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator VkQueueFamilyCheckpointProperties2NV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163389 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator VkQueueFamilyCheckpointProperties2NV&()
```

Границы Ctags · строки 163389–163392

```
163391 Возвращает *reinterpret_cast<VkQueueFamilyCheckpointProperties2NV *>( this )
```

<a id="sym-1975625"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator VkQueueFamilyCheckpointProperties2NV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163394 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator VkQueueFamilyCheckpointProperties2NV const*() const
```

Границы Ctags · строки 163394–163397

```
163396 Возвращает reinterpret_cast<const VkQueueFamilyCheckpointProperties2NV *>( this )
```

<a id="sym-1975626"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator VkQueueFamilyCheckpointProperties2NV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163399 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator VkQueueFamilyCheckpointProperties2NV*()
```

Границы Ctags · строки 163399–163402

```
163401 Возвращает reinterpret_cast<VkQueueFamilyCheckpointProperties2NV *>( this )
```

<a id="sym-1975627"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163405 · function

```
std::tuple<StructureType const &,void * const &,PipelineStageFlags2 const &> VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, checkpointExecutionStageMask . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 163405–163408

```
163407 Возвращает std::tie( sType, pNext, checkpointExecutionStageMask )
```

<a id="sym-1975628"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163412 · prototype

```
auto VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator <=>(QueueFamilyCheckpointProperties2NV const &) const
```

Явное объявление · строки 163412–163412

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975629"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163414 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator ==(QueueFamilyCheckpointProperties2NV const & rhs) const
```

AST · строки 163414–163421

```
163416 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
163417   Возвращает this->reflect() == rhs.reflect()
163418   Ветка препроцессора — # else
163419     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( checkpointExecutionStageMask == rhs.checkpointExecutionStageMask )
```

<a id="sym-1975630"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163423 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV::operator !=(QueueFamilyCheckpointProperties2NV const & rhs) const
```

AST · строки 163423–163426

```
163425 Возвращает !operator==( rhs )
```

<a id="sym-1975631"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::QueueFamilyCheckpointPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163459 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::QueueFamilyCheckpointPropertiesNV(PipelineStageFlags checkpointExecutionStageMask_={},void * pNext_=nullptr)
```

Границы Ctags · строки 163459–163463

```
163462 Пустое тело функции.
```

<a id="sym-1975632"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::QueueFamilyCheckpointPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163465 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::QueueFamilyCheckpointPropertiesNV(QueueFamilyCheckpointPropertiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975633"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::QueueFamilyCheckpointPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163467 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::QueueFamilyCheckpointPropertiesNV(VkQueueFamilyCheckpointPropertiesNV const & rhs)
```

AST · строки 163467–163470

```
163468 Инициализирует — : QueueFamilyCheckpointPropertiesNV( *reinterpret_cast<QueueFamilyCheckpointPropertiesNV const *>( &rhs ) )
163469 Пустое тело функции.
```

<a id="sym-1975634"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163472 · prototype

```
QueueFamilyCheckpointPropertiesNV & VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator =(QueueFamilyCheckpointPropertiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975635"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163475 · function

```
QueueFamilyCheckpointPropertiesNV & VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator =(VkQueueFamilyCheckpointPropertiesNV const & rhs)
```

Границы Ctags · строки 163475–163479

```
163477 Записывает в *this значение *reinterpret_cast<QueueFamilyCheckpointPropertiesNV const *>( &rhs )
163478 Возвращает *this
```

<a id="sym-1975636"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator VkQueueFamilyCheckpointPropertiesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163481 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator VkQueueFamilyCheckpointPropertiesNV const&() const
```

Границы Ctags · строки 163481–163484

```
163483 Возвращает *reinterpret_cast<const VkQueueFamilyCheckpointPropertiesNV *>( this )
```

<a id="sym-1975637"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator VkQueueFamilyCheckpointPropertiesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163486 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator VkQueueFamilyCheckpointPropertiesNV&()
```

Границы Ctags · строки 163486–163489

```
163488 Возвращает *reinterpret_cast<VkQueueFamilyCheckpointPropertiesNV *>( this )
```

<a id="sym-1975638"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator VkQueueFamilyCheckpointPropertiesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163491 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator VkQueueFamilyCheckpointPropertiesNV const*() const
```

Границы Ctags · строки 163491–163494

```
163493 Возвращает reinterpret_cast<const VkQueueFamilyCheckpointPropertiesNV *>( this )
```

<a id="sym-1975639"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator VkQueueFamilyCheckpointPropertiesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163496 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator VkQueueFamilyCheckpointPropertiesNV*()
```

Границы Ctags · строки 163496–163499

```
163498 Возвращает reinterpret_cast<VkQueueFamilyCheckpointPropertiesNV *>( this )
```

<a id="sym-1975640"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163502 · function

```
std::tuple<StructureType const &,void * const &,PipelineStageFlags const &> VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, checkpointExecutionStageMask . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 163502–163505

```
163504 Возвращает std::tie( sType, pNext, checkpointExecutionStageMask )
```

<a id="sym-1975641"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163509 · prototype

```
auto VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator <=>(QueueFamilyCheckpointPropertiesNV const &) const
```

Явное объявление · строки 163509–163509

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975642"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163511 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator ==(QueueFamilyCheckpointPropertiesNV const & rhs) const
```

AST · строки 163511–163518

```
163513 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
163514   Возвращает this->reflect() == rhs.reflect()
163515   Ветка препроцессора — # else
163516     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( checkpointExecutionStageMask == rhs.checkpointExecutionStageMask )
```

<a id="sym-1975643"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163520 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV::operator !=(QueueFamilyCheckpointPropertiesNV const & rhs) const
```

AST · строки 163520–163523

```
163522 Возвращает !operator==( rhs )
```

<a id="sym-1975644"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::QueueFamilyDataGraphProcessingEnginePropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163556 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::QueueFamilyDataGraphProcessingEnginePropertiesARM(ExternalSemaphoreHandleTypeFlags foreignSemaphoreHandleTypes_={},ExternalMemoryHandleTypeFlags foreignMemoryHandleTypes_={},void * pNext_=nullptr)
```

Границы Ctags · строки 163556–163563

```
163562 Пустое тело функции.
```

<a id="sym-1975645"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::QueueFamilyDataGraphProcessingEnginePropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163566 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::QueueFamilyDataGraphProcessingEnginePropertiesARM(QueueFamilyDataGraphProcessingEnginePropertiesARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975646"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::QueueFamilyDataGraphProcessingEnginePropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163568 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::QueueFamilyDataGraphProcessingEnginePropertiesARM(VkQueueFamilyDataGraphProcessingEnginePropertiesARM const & rhs)
```

AST · строки 163568–163571

```
163569 Инициализирует — : QueueFamilyDataGraphProcessingEnginePropertiesARM( *reinterpret_cast<QueueFamilyDataGraphProcessingEnginePropertiesARM const *>( &rhs ) )
163570 Пустое тело функции.
```

<a id="sym-1975647"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163574 · prototype

```
QueueFamilyDataGraphProcessingEnginePropertiesARM & VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator =(QueueFamilyDataGraphProcessingEnginePropertiesARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975648"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163577 · function

```
QueueFamilyDataGraphProcessingEnginePropertiesARM & VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator =(VkQueueFamilyDataGraphProcessingEnginePropertiesARM const & rhs)
```

Границы Ctags · строки 163577–163581

```
163579 Записывает в *this значение *reinterpret_cast<QueueFamilyDataGraphProcessingEnginePropertiesARM const *>( &rhs )
163580 Возвращает *this
```

<a id="sym-1975649"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator VkQueueFamilyDataGraphProcessingEnginePropertiesARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163583 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator VkQueueFamilyDataGraphProcessingEnginePropertiesARM const&() const
```

Границы Ctags · строки 163583–163586

```
163585 Возвращает *reinterpret_cast<const VkQueueFamilyDataGraphProcessingEnginePropertiesARM *>( this )
```

<a id="sym-1975650"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator VkQueueFamilyDataGraphProcessingEnginePropertiesARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163588 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator VkQueueFamilyDataGraphProcessingEnginePropertiesARM&()
```

Границы Ctags · строки 163588–163591

```
163590 Возвращает *reinterpret_cast<VkQueueFamilyDataGraphProcessingEnginePropertiesARM *>( this )
```

<a id="sym-1975651"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator VkQueueFamilyDataGraphProcessingEnginePropertiesARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163593 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator VkQueueFamilyDataGraphProcessingEnginePropertiesARM const*() const
```

Границы Ctags · строки 163593–163596

```
163595 Возвращает reinterpret_cast<const VkQueueFamilyDataGraphProcessingEnginePropertiesARM *>( this )
```

<a id="sym-1975652"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator VkQueueFamilyDataGraphProcessingEnginePropertiesARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163598 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator VkQueueFamilyDataGraphProcessingEnginePropertiesARM*()
```

Границы Ctags · строки 163598–163601

```
163600 Возвращает reinterpret_cast<VkQueueFamilyDataGraphProcessingEnginePropertiesARM *>( this )
```

<a id="sym-1975653"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163605 · function

```
std::tuple<StructureType const &,void * const &,ExternalSemaphoreHandleTypeFlags const &,ExternalMemoryHandleTypeFlags const &> VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, foreignSemaphoreHandleTypes, foreignMemoryHandleTypes . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163605–163608

```
163607 Возвращает std::tie( sType, pNext, foreignSemaphoreHandleTypes, foreignMemoryHandleTypes )
```

<a id="sym-1975654"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163612 · prototype

```
auto VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator <=>(QueueFamilyDataGraphProcessingEnginePropertiesARM const &) const
```

Явное объявление · строки 163612–163612

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975655"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163614 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator ==(QueueFamilyDataGraphProcessingEnginePropertiesARM const & rhs) const
```

AST · строки 163614–163622

```
163616 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
163617   Возвращает this->reflect() == rhs.reflect()
163618   Ветка препроцессора — # else
163619     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( foreignSemaphoreHandleTypes == rhs.foreignSemaphoreHandleTypes ) && ( foreignMemoryHandleTypes == rhs.foreignMemoryHandleTypes )
```

<a id="sym-1975656"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163624 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM::operator !=(QueueFamilyDataGraphProcessingEnginePropertiesARM const & rhs) const
```

AST · строки 163624–163627

```
163626 Возвращает !operator==( rhs )
```

<a id="sym-1975657"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::QueueFamilyDataGraphPropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163661 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::QueueFamilyDataGraphPropertiesARM(PhysicalDeviceDataGraphProcessingEngineARM engine_={},PhysicalDeviceDataGraphOperationSupportARM operation_={},void * pNext_=nullptr)
```

Границы Ctags · строки 163661–163668

```
163667 Пустое тело функции.
```

<a id="sym-1975658"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::QueueFamilyDataGraphPropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163670 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::QueueFamilyDataGraphPropertiesARM(QueueFamilyDataGraphPropertiesARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975659"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::QueueFamilyDataGraphPropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163672 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::QueueFamilyDataGraphPropertiesARM(VkQueueFamilyDataGraphPropertiesARM const & rhs)
```

AST · строки 163672–163675

```
163673 Инициализирует — : QueueFamilyDataGraphPropertiesARM( *reinterpret_cast<QueueFamilyDataGraphPropertiesARM const *>( &rhs ) )
163674 Пустое тело функции.
```

<a id="sym-1975660"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163677 · prototype

```
QueueFamilyDataGraphPropertiesARM & VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator =(QueueFamilyDataGraphPropertiesARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975661"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163680 · function

```
QueueFamilyDataGraphPropertiesARM & VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator =(VkQueueFamilyDataGraphPropertiesARM const & rhs)
```

Границы Ctags · строки 163680–163684

```
163682 Записывает в *this значение *reinterpret_cast<QueueFamilyDataGraphPropertiesARM const *>( &rhs )
163683 Возвращает *this
```

<a id="sym-1975662"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator VkQueueFamilyDataGraphPropertiesARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163686 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator VkQueueFamilyDataGraphPropertiesARM const&() const
```

Границы Ctags · строки 163686–163689

```
163688 Возвращает *reinterpret_cast<const VkQueueFamilyDataGraphPropertiesARM *>( this )
```

<a id="sym-1975663"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator VkQueueFamilyDataGraphPropertiesARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163691 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator VkQueueFamilyDataGraphPropertiesARM&()
```

Границы Ctags · строки 163691–163694

```
163693 Возвращает *reinterpret_cast<VkQueueFamilyDataGraphPropertiesARM *>( this )
```

<a id="sym-1975664"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator VkQueueFamilyDataGraphPropertiesARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163696 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator VkQueueFamilyDataGraphPropertiesARM const*() const
```

Границы Ctags · строки 163696–163699

```
163698 Возвращает reinterpret_cast<const VkQueueFamilyDataGraphPropertiesARM *>( this )
```

<a id="sym-1975665"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator VkQueueFamilyDataGraphPropertiesARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163701 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator VkQueueFamilyDataGraphPropertiesARM*()
```

Границы Ctags · строки 163701–163704

```
163703 Возвращает reinterpret_cast<VkQueueFamilyDataGraphPropertiesARM *>( this )
```

<a id="sym-1975666"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163708 · function

```
std::tuple<StructureType const &,void * const &,PhysicalDeviceDataGraphProcessingEngineARM const &,PhysicalDeviceDataGraphOperationSupportARM const &> VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, engine, operation . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163708–163711

```
163710 Возвращает std::tie( sType, pNext, engine, operation )
```

<a id="sym-1975667"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163715 · prototype

```
auto VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator <=>(QueueFamilyDataGraphPropertiesARM const &) const
```

Явное объявление · строки 163715–163715

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975668"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163717 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator ==(QueueFamilyDataGraphPropertiesARM const & rhs) const
```

AST · строки 163717–163724

```
163719 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
163720   Возвращает this->reflect() == rhs.reflect()
163721   Ветка препроцессора — # else
163722     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( engine == rhs.engine ) && ( operation == rhs.operation )
```

<a id="sym-1975669"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163726 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM::operator !=(QueueFamilyDataGraphPropertiesARM const & rhs) const
```

AST · строки 163726–163729

```
163728 Возвращает !operator==( rhs )
```

<a id="sym-1975670"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::QueueFamilyGlobalPriorityProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163764 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::QueueFamilyGlobalPriorityProperties(uint32_t priorityCount_={},std::array<QueueGlobalPriority,VK_MAX_GLOBAL_PRIORITY_SIZE> const & priorities_={ { QueueGlobalPriority::eLow, QueueGlobalPriority::eLow, QueueGlobalPriority::eLow, QueueGlobalPriority::eLow, QueueGlobalPriority::eLow, QueueGlobalPriority::eLow, QueueGlobalPriority::eLow, QueueGlobalPriority::eLow, QueueGlobalPriority::eLow, QueueGlobalPriority::eLow, QueueGlobalPriority::eLow, QueueGlobalPriority::eLow, QueueGlobalPriority::eLow, QueueGlobalPriority::eLow, QueueGlobalPriority::eLow, QueueGlobalPriority::eLow } },void * pNext_=nullptr)
```

AST · строки 163764–163786

```
163782 Инициализирует — : pNext{ pNext_ } , priorityCount{ priorityCount_ } , priorities{ priorities_ }
163785 Пустое тело функции.
```

<a id="sym-1975671"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::QueueFamilyGlobalPriorityProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163788 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::QueueFamilyGlobalPriorityProperties(QueueFamilyGlobalPriorityProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975672"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::QueueFamilyGlobalPriorityProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163790 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::QueueFamilyGlobalPriorityProperties(VkQueueFamilyGlobalPriorityProperties const & rhs)
```

AST · строки 163790–163793

```
163791 Инициализирует — : QueueFamilyGlobalPriorityProperties( *reinterpret_cast<QueueFamilyGlobalPriorityProperties const *>( &rhs ) )
163792 Пустое тело функции.
```

<a id="sym-1975673"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163795 · prototype

```
QueueFamilyGlobalPriorityProperties & VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator =(QueueFamilyGlobalPriorityProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975674"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163798 · function

```
QueueFamilyGlobalPriorityProperties & VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator =(VkQueueFamilyGlobalPriorityProperties const & rhs)
```

Границы Ctags · строки 163798–163802

```
163800 Записывает в *this значение *reinterpret_cast<QueueFamilyGlobalPriorityProperties const *>( &rhs )
163801 Возвращает *this
```

<a id="sym-1975675"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator VkQueueFamilyGlobalPriorityProperties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163804 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator VkQueueFamilyGlobalPriorityProperties const&() const
```

Границы Ctags · строки 163804–163807

```
163806 Возвращает *reinterpret_cast<const VkQueueFamilyGlobalPriorityProperties *>( this )
```

<a id="sym-1975676"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator VkQueueFamilyGlobalPriorityProperties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163809 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator VkQueueFamilyGlobalPriorityProperties&()
```

Границы Ctags · строки 163809–163812

```
163811 Возвращает *reinterpret_cast<VkQueueFamilyGlobalPriorityProperties *>( this )
```

<a id="sym-1975677"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator VkQueueFamilyGlobalPriorityProperties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163814 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator VkQueueFamilyGlobalPriorityProperties const*() const
```

Границы Ctags · строки 163814–163817

```
163816 Возвращает reinterpret_cast<const VkQueueFamilyGlobalPriorityProperties *>( this )
```

<a id="sym-1975678"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator VkQueueFamilyGlobalPriorityProperties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163819 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator VkQueueFamilyGlobalPriorityProperties*()
```

Границы Ctags · строки 163819–163822

```
163821 Возвращает reinterpret_cast<VkQueueFamilyGlobalPriorityProperties *>( this )
```

<a id="sym-1975679"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163826 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,ArrayWrapper1D<QueueGlobalPriority,VK_MAX_GLOBAL_PRIORITY_SIZE> const &> VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, priorityCount, priorities . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163826–163829

```
163828 Возвращает std::tie( sType, pNext, priorityCount, priorities )
```

<a id="sym-1975680"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163833 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator <=>(QueueFamilyGlobalPriorityProperties const & rhs) const
```

AST · строки 163833–163848

```
163835 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
163836   Возвращает cmp
163837 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
163838   Возвращает cmp
163839 Если ( auto cmp = priorityCount <=> rhs.priorityCount; cmp != 0 )
163840   Возвращает cmp
163841 Цикл — for ( size_t i = 0; i < priorityCount; ++i )
163843   Если ( auto cmp = priorities[i] <=> rhs.priorities[i]; cmp != 0 )
163844     Возвращает cmp
163847 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1975681"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163851 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator ==(QueueFamilyGlobalPriorityProperties const & rhs) const
```

AST · строки 163851–163855

```
163853 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( priorityCount == rhs.priorityCount ) && ( memcmp( priorities, rhs.priorities, priorityCount * sizeof( QueueGlobalPriority ) ) == 0 )
```

<a id="sym-1975682"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163857 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties::operator !=(QueueFamilyGlobalPriorityProperties const & rhs) const
```

AST · строки 163857–163860

```
163859 Возвращает !operator==( rhs )
```

<a id="sym-1975683"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::QueueFamilyOwnershipTransferPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163896 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::QueueFamilyOwnershipTransferPropertiesKHR(uint32_t optimalImageTransferToQueueFamilies_={},void * pNext_=nullptr)
```

Границы Ctags · строки 163896–163901

```
163900 Пустое тело функции.
```

<a id="sym-1975684"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::QueueFamilyOwnershipTransferPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163903 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::QueueFamilyOwnershipTransferPropertiesKHR(QueueFamilyOwnershipTransferPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975685"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::QueueFamilyOwnershipTransferPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163905 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::QueueFamilyOwnershipTransferPropertiesKHR(VkQueueFamilyOwnershipTransferPropertiesKHR const & rhs)
```

AST · строки 163905–163908

```
163906 Инициализирует — : QueueFamilyOwnershipTransferPropertiesKHR( *reinterpret_cast<QueueFamilyOwnershipTransferPropertiesKHR const *>( &rhs ) )
163907 Пустое тело функции.
```

<a id="sym-1975686"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163910 · prototype

```
QueueFamilyOwnershipTransferPropertiesKHR & VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator =(QueueFamilyOwnershipTransferPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975687"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163913 · function

```
QueueFamilyOwnershipTransferPropertiesKHR & VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator =(VkQueueFamilyOwnershipTransferPropertiesKHR const & rhs)
```

Границы Ctags · строки 163913–163917

```
163915 Записывает в *this значение *reinterpret_cast<QueueFamilyOwnershipTransferPropertiesKHR const *>( &rhs )
163916 Возвращает *this
```

<a id="sym-1975688"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator VkQueueFamilyOwnershipTransferPropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163919 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator VkQueueFamilyOwnershipTransferPropertiesKHR const&() const
```

Границы Ctags · строки 163919–163922

```
163921 Возвращает *reinterpret_cast<const VkQueueFamilyOwnershipTransferPropertiesKHR *>( this )
```

<a id="sym-1975689"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator VkQueueFamilyOwnershipTransferPropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163924 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator VkQueueFamilyOwnershipTransferPropertiesKHR&()
```

Границы Ctags · строки 163924–163927

```
163926 Возвращает *reinterpret_cast<VkQueueFamilyOwnershipTransferPropertiesKHR *>( this )
```

<a id="sym-1975690"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator VkQueueFamilyOwnershipTransferPropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163929 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator VkQueueFamilyOwnershipTransferPropertiesKHR const*() const
```

Границы Ctags · строки 163929–163932

```
163931 Возвращает reinterpret_cast<const VkQueueFamilyOwnershipTransferPropertiesKHR *>( this )
```

<a id="sym-1975691"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator VkQueueFamilyOwnershipTransferPropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163934 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator VkQueueFamilyOwnershipTransferPropertiesKHR*()
```

Границы Ctags · строки 163934–163937

```
163936 Возвращает reinterpret_cast<VkQueueFamilyOwnershipTransferPropertiesKHR *>( this )
```

<a id="sym-1975692"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163940 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, optimalImageTransferToQueueFamilies . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 163940–163943

```
163942 Возвращает std::tie( sType, pNext, optimalImageTransferToQueueFamilies )
```

<a id="sym-1975693"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163947 · prototype

```
auto VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator <=>(QueueFamilyOwnershipTransferPropertiesKHR const &) const
```

Явное объявление · строки 163947–163947

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975694"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163949 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator ==(QueueFamilyOwnershipTransferPropertiesKHR const & rhs) const
```

AST · строки 163949–163956

```
163951 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
163952   Возвращает this->reflect() == rhs.reflect()
163953   Ветка препроцессора — # else
163954     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( optimalImageTransferToQueueFamilies == rhs.optimalImageTransferToQueueFamilies )
```

<a id="sym-1975695"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163958 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR::operator !=(QueueFamilyOwnershipTransferPropertiesKHR const & rhs) const
```

AST · строки 163958–163961

```
163960 Возвращает !operator==( rhs )
```

<a id="sym-1975696"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties::QueueFamilyProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 163990 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueueFamilyProperties::QueueFamilyProperties(QueueFlags queueFlags_={},uint32_t queueCount_={},uint32_t timestampValidBits_={},Extent3D minImageTransferGranularity_={} )
```

Границы Ctags · строки 163990–163999

```
163998 Пустое тело функции.
```

<a id="sym-1975697"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties::QueueFamilyProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164001 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueueFamilyProperties::QueueFamilyProperties(QueueFamilyProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975698"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties::QueueFamilyProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164003 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyProperties::QueueFamilyProperties(VkQueueFamilyProperties const & rhs)
```

AST · строки 164003–164006

```
164004 Инициализирует — : QueueFamilyProperties( *reinterpret_cast<QueueFamilyProperties const *>( &rhs ) )
164005 Пустое тело функции.
```

<a id="sym-1975699"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164008 · prototype

```
QueueFamilyProperties & VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator =(QueueFamilyProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975700"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164011 · function

```
QueueFamilyProperties & VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator =(VkQueueFamilyProperties const & rhs)
```

Границы Ctags · строки 164011–164015

```
164013 Записывает в *this значение *reinterpret_cast<QueueFamilyProperties const *>( &rhs )
164014 Возвращает *this
```

<a id="sym-1975701"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator VkQueueFamilyProperties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164017 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator VkQueueFamilyProperties const&() const
```

Границы Ctags · строки 164017–164020

```
164019 Возвращает *reinterpret_cast<const VkQueueFamilyProperties *>( this )
```

<a id="sym-1975702"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator VkQueueFamilyProperties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164022 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator VkQueueFamilyProperties&()
```

Границы Ctags · строки 164022–164025

```
164024 Возвращает *reinterpret_cast<VkQueueFamilyProperties *>( this )
```

<a id="sym-1975703"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator VkQueueFamilyProperties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164027 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator VkQueueFamilyProperties const*() const
```

Границы Ctags · строки 164027–164030

```
164029 Возвращает reinterpret_cast<const VkQueueFamilyProperties *>( this )
```

<a id="sym-1975704"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator VkQueueFamilyProperties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164032 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator VkQueueFamilyProperties*()
```

Границы Ctags · строки 164032–164035

```
164034 Возвращает reinterpret_cast<VkQueueFamilyProperties *>( this )
```

<a id="sym-1975705"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164038 · function

```
std::tuple<QueueFlags const &,uint32_t const &,uint32_t const &,Extent3D const &> VULKAN_HPP_NAMESPACE::QueueFamilyProperties::reflect() const
```

Возвращает результат std::tie с аргументами  queueFlags, queueCount, timestampValidBits, minImageTransferGranularity . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164038–164041

```
164040 Возвращает std::tie( queueFlags, queueCount, timestampValidBits, minImageTransferGranularity )
```

<a id="sym-1975706"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164045 · prototype

```
auto VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator <=>(QueueFamilyProperties const &) const
```

Явное объявление · строки 164045–164045

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975707"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164047 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator ==(QueueFamilyProperties const & rhs) const
```

AST · строки 164047–164055

```
164049 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
164050   Возвращает this->reflect() == rhs.reflect()
164051   Ветка препроцессора — # else
164052     Возвращает ( queueFlags == rhs.queueFlags ) && ( queueCount == rhs.queueCount ) && ( timestampValidBits == rhs.timestampValidBits ) && ( minImageTransferGranularity == rhs.minImageTransferGranularity )
```

<a id="sym-1975708"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164057 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyProperties::operator !=(QueueFamilyProperties const & rhs) const
```

AST · строки 164057–164060

```
164059 Возвращает !operator==( rhs )
```

<a id="sym-1975709"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::QueueFamilyProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164087 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::QueueFamilyProperties2(QueueFamilyProperties queueFamilyProperties_={},void * pNext_=nullptr)
```

Границы Ctags · строки 164087–164091

```
164090 Пустое тело функции.
```

<a id="sym-1975710"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::QueueFamilyProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164093 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::QueueFamilyProperties2(QueueFamilyProperties2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975711"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::QueueFamilyProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164095 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::QueueFamilyProperties2(VkQueueFamilyProperties2 const & rhs)
```

AST · строки 164095–164098

```
164096 Инициализирует — : QueueFamilyProperties2( *reinterpret_cast<QueueFamilyProperties2 const *>( &rhs ) )
164097 Пустое тело функции.
```

<a id="sym-1975712"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164100 · prototype

```
QueueFamilyProperties2 & VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator =(QueueFamilyProperties2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975713"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164103 · function

```
QueueFamilyProperties2 & VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator =(VkQueueFamilyProperties2 const & rhs)
```

Границы Ctags · строки 164103–164107

```
164105 Записывает в *this значение *reinterpret_cast<QueueFamilyProperties2 const *>( &rhs )
164106 Возвращает *this
```

<a id="sym-1975714"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator VkQueueFamilyProperties2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164109 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator VkQueueFamilyProperties2 const&() const
```

Границы Ctags · строки 164109–164112

```
164111 Возвращает *reinterpret_cast<const VkQueueFamilyProperties2 *>( this )
```

<a id="sym-1975715"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator VkQueueFamilyProperties2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164114 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator VkQueueFamilyProperties2&()
```

Границы Ctags · строки 164114–164117

```
164116 Возвращает *reinterpret_cast<VkQueueFamilyProperties2 *>( this )
```

<a id="sym-1975716"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator VkQueueFamilyProperties2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164119 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator VkQueueFamilyProperties2 const*() const
```

Границы Ctags · строки 164119–164122

```
164121 Возвращает reinterpret_cast<const VkQueueFamilyProperties2 *>( this )
```

<a id="sym-1975717"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator VkQueueFamilyProperties2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164124 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator VkQueueFamilyProperties2*()
```

Границы Ctags · строки 164124–164127

```
164126 Возвращает reinterpret_cast<VkQueueFamilyProperties2 *>( this )
```

<a id="sym-1975718"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164130 · function

```
std::tuple<StructureType const &,void * const &,QueueFamilyProperties const &> VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, queueFamilyProperties . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164130–164133

```
164132 Возвращает std::tie( sType, pNext, queueFamilyProperties )
```

<a id="sym-1975719"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164137 · prototype

```
auto VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator <=>(QueueFamilyProperties2 const &) const
```

Явное объявление · строки 164137–164137

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975720"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164139 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator ==(QueueFamilyProperties2 const & rhs) const
```

AST · строки 164139–164146

```
164141 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
164142   Возвращает this->reflect() == rhs.reflect()
164143   Ветка препроцессора — # else
164144     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( queueFamilyProperties == rhs.queueFamilyProperties )
```

<a id="sym-1975721"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164148 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyProperties2::operator !=(QueueFamilyProperties2 const & rhs) const
```

AST · строки 164148–164151

```
164150 Возвращает !operator==( rhs )
```

<a id="sym-1975722"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::QueueFamilyQueryResultStatusPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164186 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::QueueFamilyQueryResultStatusPropertiesKHR(Bool32 queryResultStatusSupport_={},void * pNext_=nullptr)
```

Границы Ctags · строки 164186–164190

```
164189 Пустое тело функции.
```

<a id="sym-1975723"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::QueueFamilyQueryResultStatusPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164192 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::QueueFamilyQueryResultStatusPropertiesKHR(QueueFamilyQueryResultStatusPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975724"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::QueueFamilyQueryResultStatusPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164194 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::QueueFamilyQueryResultStatusPropertiesKHR(VkQueueFamilyQueryResultStatusPropertiesKHR const & rhs)
```

AST · строки 164194–164197

```
164195 Инициализирует — : QueueFamilyQueryResultStatusPropertiesKHR( *reinterpret_cast<QueueFamilyQueryResultStatusPropertiesKHR const *>( &rhs ) )
164196 Пустое тело функции.
```

<a id="sym-1975725"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164199 · prototype

```
QueueFamilyQueryResultStatusPropertiesKHR & VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator =(QueueFamilyQueryResultStatusPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975726"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164202 · function

```
QueueFamilyQueryResultStatusPropertiesKHR & VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator =(VkQueueFamilyQueryResultStatusPropertiesKHR const & rhs)
```

Границы Ctags · строки 164202–164206

```
164204 Записывает в *this значение *reinterpret_cast<QueueFamilyQueryResultStatusPropertiesKHR const *>( &rhs )
164205 Возвращает *this
```

<a id="sym-1975727"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator VkQueueFamilyQueryResultStatusPropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164208 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator VkQueueFamilyQueryResultStatusPropertiesKHR const&() const
```

Границы Ctags · строки 164208–164211

```
164210 Возвращает *reinterpret_cast<const VkQueueFamilyQueryResultStatusPropertiesKHR *>( this )
```

<a id="sym-1975728"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator VkQueueFamilyQueryResultStatusPropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164213 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator VkQueueFamilyQueryResultStatusPropertiesKHR&()
```

Границы Ctags · строки 164213–164216

```
164215 Возвращает *reinterpret_cast<VkQueueFamilyQueryResultStatusPropertiesKHR *>( this )
```

<a id="sym-1975729"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator VkQueueFamilyQueryResultStatusPropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164218 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator VkQueueFamilyQueryResultStatusPropertiesKHR const*() const
```

Границы Ctags · строки 164218–164221

```
164220 Возвращает reinterpret_cast<const VkQueueFamilyQueryResultStatusPropertiesKHR *>( this )
```

<a id="sym-1975730"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator VkQueueFamilyQueryResultStatusPropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164223 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator VkQueueFamilyQueryResultStatusPropertiesKHR*()
```

Границы Ctags · строки 164223–164226

```
164225 Возвращает reinterpret_cast<VkQueueFamilyQueryResultStatusPropertiesKHR *>( this )
```

<a id="sym-1975731"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164229 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, queryResultStatusSupport . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164229–164232

```
164231 Возвращает std::tie( sType, pNext, queryResultStatusSupport )
```

<a id="sym-1975732"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164236 · prototype

```
auto VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator <=>(QueueFamilyQueryResultStatusPropertiesKHR const &) const
```

Явное объявление · строки 164236–164236

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975733"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164238 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator ==(QueueFamilyQueryResultStatusPropertiesKHR const & rhs) const
```

AST · строки 164238–164245

```
164240 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
164241   Возвращает this->reflect() == rhs.reflect()
164242   Ветка препроцессора — # else
164243     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( queryResultStatusSupport == rhs.queryResultStatusSupport )
```

<a id="sym-1975734"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164247 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR::operator !=(QueueFamilyQueryResultStatusPropertiesKHR const & rhs) const
```

AST · строки 164247–164250

```
164249 Возвращает !operator==( rhs )
```

<a id="sym-1975735"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::QueueFamilyVideoPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164283 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::QueueFamilyVideoPropertiesKHR(VideoCodecOperationFlagsKHR videoCodecOperations_={},void * pNext_=nullptr)
```

Границы Ctags · строки 164283–164287

```
164286 Пустое тело функции.
```

<a id="sym-1975736"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::QueueFamilyVideoPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164289 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::QueueFamilyVideoPropertiesKHR(QueueFamilyVideoPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975737"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::QueueFamilyVideoPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164291 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::QueueFamilyVideoPropertiesKHR(VkQueueFamilyVideoPropertiesKHR const & rhs)
```

AST · строки 164291–164294

```
164292 Инициализирует — : QueueFamilyVideoPropertiesKHR( *reinterpret_cast<QueueFamilyVideoPropertiesKHR const *>( &rhs ) )
164293 Пустое тело функции.
```

<a id="sym-1975738"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164296 · prototype

```
QueueFamilyVideoPropertiesKHR & VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator =(QueueFamilyVideoPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975739"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164299 · function

```
QueueFamilyVideoPropertiesKHR & VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator =(VkQueueFamilyVideoPropertiesKHR const & rhs)
```

Границы Ctags · строки 164299–164303

```
164301 Записывает в *this значение *reinterpret_cast<QueueFamilyVideoPropertiesKHR const *>( &rhs )
164302 Возвращает *this
```

<a id="sym-1975740"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator VkQueueFamilyVideoPropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164305 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator VkQueueFamilyVideoPropertiesKHR const&() const
```

Границы Ctags · строки 164305–164308

```
164307 Возвращает *reinterpret_cast<const VkQueueFamilyVideoPropertiesKHR *>( this )
```

<a id="sym-1975741"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator VkQueueFamilyVideoPropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164310 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator VkQueueFamilyVideoPropertiesKHR&()
```

Границы Ctags · строки 164310–164313

```
164312 Возвращает *reinterpret_cast<VkQueueFamilyVideoPropertiesKHR *>( this )
```

<a id="sym-1975742"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator VkQueueFamilyVideoPropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164315 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator VkQueueFamilyVideoPropertiesKHR const*() const
```

Границы Ctags · строки 164315–164318

```
164317 Возвращает reinterpret_cast<const VkQueueFamilyVideoPropertiesKHR *>( this )
```

<a id="sym-1975743"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator VkQueueFamilyVideoPropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164320 · function

```
VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator VkQueueFamilyVideoPropertiesKHR*()
```

Границы Ctags · строки 164320–164323

```
164322 Возвращает reinterpret_cast<VkQueueFamilyVideoPropertiesKHR *>( this )
```

<a id="sym-1975744"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164326 · function

```
std::tuple<StructureType const &,void * const &,VideoCodecOperationFlagsKHR const &> VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, videoCodecOperations . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164326–164329

```
164328 Возвращает std::tie( sType, pNext, videoCodecOperations )
```

<a id="sym-1975745"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164333 · prototype

```
auto VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator <=>(QueueFamilyVideoPropertiesKHR const &) const
```

Явное объявление · строки 164333–164333

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975746"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164335 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator ==(QueueFamilyVideoPropertiesKHR const & rhs) const
```

AST · строки 164335–164342

```
164337 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
164338   Возвращает this->reflect() == rhs.reflect()
164339   Ветка препроцессора — # else
164340     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( videoCodecOperations == rhs.videoCodecOperations )
```

<a id="sym-1975747"></a>

## VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164344 · function

```
bool VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR::operator !=(QueueFamilyVideoPropertiesKHR const & rhs) const
```

AST · строки 164344–164347

```
164346 Возвращает !operator==( rhs )
```

<a id="sym-1975748"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::RayTracingPipelineClusterAccelerationStructureCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164380 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::RayTracingPipelineClusterAccelerationStructureCreateInfoNV(Bool32 allowClusterAccelerationStructure_={},void * pNext_=nullptr)
```

Границы Ctags · строки 164380–164385

```
164384 Пустое тело функции.
```

<a id="sym-1975749"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::RayTracingPipelineClusterAccelerationStructureCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164387 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::RayTracingPipelineClusterAccelerationStructureCreateInfoNV(RayTracingPipelineClusterAccelerationStructureCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975750"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::RayTracingPipelineClusterAccelerationStructureCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164390 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::RayTracingPipelineClusterAccelerationStructureCreateInfoNV(VkRayTracingPipelineClusterAccelerationStructureCreateInfoNV const & rhs)
```

AST · строки 164390–164394

```
164391 Инициализирует — : RayTracingPipelineClusterAccelerationStructureCreateInfoNV( *reinterpret_cast<RayTracingPipelineClusterAccelerationStructureCreateInfoNV const *>( &rhs ) )
164393 Пустое тело функции.
```

<a id="sym-1975751"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164397 · prototype

```
RayTracingPipelineClusterAccelerationStructureCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator =(RayTracingPipelineClusterAccelerationStructureCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975752"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164401 · function

```
RayTracingPipelineClusterAccelerationStructureCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator =(VkRayTracingPipelineClusterAccelerationStructureCreateInfoNV const & rhs)
```

AST · строки 164401–164405

```
164403 Записывает в *this значение *reinterpret_cast<RayTracingPipelineClusterAccelerationStructureCreateInfoNV const *>( &rhs )
164404 Возвращает *this
```

<a id="sym-1975753"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164408 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineClusterAccelerationStructureCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::setPNext(void * pNext_)
```

Границы Ctags · строки 164408–164412

```
164410 Записывает в pNext значение pNext_
164411 Возвращает *this
```

<a id="sym-1975754"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164414 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineClusterAccelerationStructureCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::setPNext(void * pNext_)
```

Границы Ctags · строки 164414–164418

```
164416 Записывает в pNext значение pNext_
164417 Возвращает std::move( *this )
```

<a id="sym-1975755"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::setAllowClusterAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164421 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineClusterAccelerationStructureCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::setAllowClusterAccelerationStructure(Bool32 allowClusterAccelerationStructure_)
```

AST · строки 164421–164426

```
164424 Записывает в allowClusterAccelerationStructure значение allowClusterAccelerationStructure_
164425 Возвращает *this
```

<a id="sym-1975756"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::setAllowClusterAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164429 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineClusterAccelerationStructureCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::setAllowClusterAccelerationStructure(Bool32 allowClusterAccelerationStructure_)
```

AST · строки 164429–164434

```
164432 Записывает в allowClusterAccelerationStructure значение allowClusterAccelerationStructure_
164433 Возвращает std::move( *this )
```

<a id="sym-1975757"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator VkRayTracingPipelineClusterAccelerationStructureCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164437 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator VkRayTracingPipelineClusterAccelerationStructureCreateInfoNV const&() const
```

Границы Ctags · строки 164437–164440

```
164439 Возвращает *reinterpret_cast<const VkRayTracingPipelineClusterAccelerationStructureCreateInfoNV *>( this )
```

<a id="sym-1975758"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator VkRayTracingPipelineClusterAccelerationStructureCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164442 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator VkRayTracingPipelineClusterAccelerationStructureCreateInfoNV&()
```

Границы Ctags · строки 164442–164445

```
164444 Возвращает *reinterpret_cast<VkRayTracingPipelineClusterAccelerationStructureCreateInfoNV *>( this )
```

<a id="sym-1975759"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator VkRayTracingPipelineClusterAccelerationStructureCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164447 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator VkRayTracingPipelineClusterAccelerationStructureCreateInfoNV const*() const
```

Границы Ctags · строки 164447–164450

```
164449 Возвращает reinterpret_cast<const VkRayTracingPipelineClusterAccelerationStructureCreateInfoNV *>( this )
```

<a id="sym-1975760"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator VkRayTracingPipelineClusterAccelerationStructureCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164452 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator VkRayTracingPipelineClusterAccelerationStructureCreateInfoNV*()
```

Границы Ctags · строки 164452–164455

```
164454 Возвращает reinterpret_cast<VkRayTracingPipelineClusterAccelerationStructureCreateInfoNV *>( this )
```

<a id="sym-1975761"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164458 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, allowClusterAccelerationStructure . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164458–164461

```
164460 Возвращает std::tie( sType, pNext, allowClusterAccelerationStructure )
```

<a id="sym-1975762"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164465 · prototype

```
auto VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator <=>(RayTracingPipelineClusterAccelerationStructureCreateInfoNV const &) const
```

Явное объявление · строки 164465–164465

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975763"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164467 · function

```
bool VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator ==(RayTracingPipelineClusterAccelerationStructureCreateInfoNV const & rhs) const
```

AST · строки 164467–164474

```
164469 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
164470   Возвращает this->reflect() == rhs.reflect()
164471   Ветка препроцессора — # else
164472     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( allowClusterAccelerationStructure == rhs.allowClusterAccelerationStructure )
```

<a id="sym-1975764"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164476 · function

```
bool VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV::operator !=(RayTracingPipelineClusterAccelerationStructureCreateInfoNV const & rhs) const
```

AST · строки 164476–164479

```
164478 Возвращает !operator==( rhs )
```

<a id="sym-1975765"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::RayTracingShaderGroupCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164512 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::RayTracingShaderGroupCreateInfoKHR(RayTracingShaderGroupTypeKHR type_=RayTracingShaderGroupTypeKHR::eGeneral,uint32_t generalShader_=ShaderUnusedKHR,uint32_t closestHitShader_=ShaderUnusedKHR,uint32_t anyHitShader_=ShaderUnusedKHR,uint32_t intersectionShader_=ShaderUnusedKHR,const void * pShaderGroupCaptureReplayHandle_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 164512–164527

```
164526 Пустое тело функции.
```

<a id="sym-1975766"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::RayTracingShaderGroupCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164529 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::RayTracingShaderGroupCreateInfoKHR(RayTracingShaderGroupCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975767"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::RayTracingShaderGroupCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164531 · function

```
VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::RayTracingShaderGroupCreateInfoKHR(VkRayTracingShaderGroupCreateInfoKHR const & rhs)
```

AST · строки 164531–164534

```
164532 Инициализирует — : RayTracingShaderGroupCreateInfoKHR( *reinterpret_cast<RayTracingShaderGroupCreateInfoKHR const *>( &rhs ) )
164533 Пустое тело функции.
```

<a id="sym-1975768"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164536 · prototype

```
RayTracingShaderGroupCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator =(RayTracingShaderGroupCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975769"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164539 · function

```
RayTracingShaderGroupCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator =(VkRayTracingShaderGroupCreateInfoKHR const & rhs)
```

Границы Ctags · строки 164539–164543

```
164541 Записывает в *this значение *reinterpret_cast<RayTracingShaderGroupCreateInfoKHR const *>( &rhs )
164542 Возвращает *this
```

<a id="sym-1975770"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164546 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 164546–164550

```
164548 Записывает в pNext значение pNext_
164549 Возвращает *this
```

<a id="sym-1975771"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164552 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 164552–164556

```
164554 Записывает в pNext значение pNext_
164555 Возвращает std::move( *this )
```

<a id="sym-1975772"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164558 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setType(RayTracingShaderGroupTypeKHR type_)
```

Границы Ctags · строки 164558–164562

```
164560 Записывает в type значение type_
164561 Возвращает *this
```

<a id="sym-1975773"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164564 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setType(RayTracingShaderGroupTypeKHR type_)
```

Границы Ctags · строки 164564–164568

```
164566 Записывает в type значение type_
164567 Возвращает std::move( *this )
```

<a id="sym-1975774"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setGeneralShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164570 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setGeneralShader(uint32_t generalShader_)
```

Границы Ctags · строки 164570–164574

```
164572 Записывает в generalShader значение generalShader_
164573 Возвращает *this
```

<a id="sym-1975775"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setGeneralShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164576 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setGeneralShader(uint32_t generalShader_)
```

Границы Ctags · строки 164576–164580

```
164578 Записывает в generalShader значение generalShader_
164579 Возвращает std::move( *this )
```

<a id="sym-1975776"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setClosestHitShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164582 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setClosestHitShader(uint32_t closestHitShader_)
```

Границы Ctags · строки 164582–164586

```
164584 Записывает в closestHitShader значение closestHitShader_
164585 Возвращает *this
```

<a id="sym-1975777"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setClosestHitShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164588 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setClosestHitShader(uint32_t closestHitShader_)
```

Границы Ctags · строки 164588–164592

```
164590 Записывает в closestHitShader значение closestHitShader_
164591 Возвращает std::move( *this )
```

<a id="sym-1975778"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setAnyHitShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164594 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setAnyHitShader(uint32_t anyHitShader_)
```

Границы Ctags · строки 164594–164598

```
164596 Записывает в anyHitShader значение anyHitShader_
164597 Возвращает *this
```

<a id="sym-1975779"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setAnyHitShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164600 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setAnyHitShader(uint32_t anyHitShader_)
```

Границы Ctags · строки 164600–164604

```
164602 Записывает в anyHitShader значение anyHitShader_
164603 Возвращает std::move( *this )
```

<a id="sym-1975780"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setIntersectionShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164606 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setIntersectionShader(uint32_t intersectionShader_)
```

Границы Ctags · строки 164606–164610

```
164608 Записывает в intersectionShader значение intersectionShader_
164609 Возвращает *this
```

<a id="sym-1975781"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setIntersectionShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164612 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setIntersectionShader(uint32_t intersectionShader_)
```

Границы Ctags · строки 164612–164616

```
164614 Записывает в intersectionShader значение intersectionShader_
164615 Возвращает std::move( *this )
```

<a id="sym-1975782"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setPShaderGroupCaptureReplayHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164618 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setPShaderGroupCaptureReplayHandle(const void * pShaderGroupCaptureReplayHandle_)
```

Границы Ctags · строки 164618–164623

```
164621 Записывает в pShaderGroupCaptureReplayHandle значение pShaderGroupCaptureReplayHandle_
164622 Возвращает *this
```

<a id="sym-1975783"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setPShaderGroupCaptureReplayHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164625 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::setPShaderGroupCaptureReplayHandle(const void * pShaderGroupCaptureReplayHandle_)
```

Границы Ctags · строки 164625–164630

```
164628 Записывает в pShaderGroupCaptureReplayHandle значение pShaderGroupCaptureReplayHandle_
164629 Возвращает std::move( *this )
```

<a id="sym-1975784"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator VkRayTracingShaderGroupCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164633 · function

```
VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator VkRayTracingShaderGroupCreateInfoKHR const&() const
```

Границы Ctags · строки 164633–164636

```
164635 Возвращает *reinterpret_cast<const VkRayTracingShaderGroupCreateInfoKHR *>( this )
```

<a id="sym-1975785"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator VkRayTracingShaderGroupCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164638 · function

```
VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator VkRayTracingShaderGroupCreateInfoKHR&()
```

Границы Ctags · строки 164638–164641

```
164640 Возвращает *reinterpret_cast<VkRayTracingShaderGroupCreateInfoKHR *>( this )
```

<a id="sym-1975786"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator VkRayTracingShaderGroupCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164643 · function

```
VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator VkRayTracingShaderGroupCreateInfoKHR const*() const
```

Границы Ctags · строки 164643–164646

```
164645 Возвращает reinterpret_cast<const VkRayTracingShaderGroupCreateInfoKHR *>( this )
```

<a id="sym-1975787"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator VkRayTracingShaderGroupCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164648 · function

```
VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator VkRayTracingShaderGroupCreateInfoKHR*()
```

Границы Ctags · строки 164648–164651

```
164650 Возвращает reinterpret_cast<VkRayTracingShaderGroupCreateInfoKHR *>( this )
```

<a id="sym-1975788"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164662 · function

```
VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, type, generalShader, closestHitShader, anyHitShader, intersectionShader, pShaderGroupCaptureReplayHandle . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164662–164665

```
164664 Возвращает std::tie( sType, pNext, type, generalShader, closestHitShader, anyHitShader, intersectionShader, pShaderGroupCaptureReplayHandle )
```

<a id="sym-1975789"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164669 · prototype

```
auto VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator <=>(RayTracingShaderGroupCreateInfoKHR const &) const
```

Явное объявление · строки 164669–164669

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975790"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164671 · function

```
bool VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator ==(RayTracingShaderGroupCreateInfoKHR const & rhs) const
```

AST · строки 164671–164680

```
164673 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
164674   Возвращает this->reflect() == rhs.reflect()
164675   Ветка препроцессора — # else
164676     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( type == rhs.type ) && ( generalShader == rhs.generalShader ) && ( closestHitShader == rhs.closestHitShader ) && ( anyHitShader == rhs.anyHitShader ) && ( intersectionShader == rhs.intersectionShader ) && ( pShaderGroupCaptureReplayHandle == rhs.pShaderGroupCaptureReplayHandle )
```

<a id="sym-1975791"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164682 · function

```
bool VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR::operator !=(RayTracingShaderGroupCreateInfoKHR const & rhs) const
```

AST · строки 164682–164685

```
164684 Возвращает !operator==( rhs )
```

<a id="sym-1975792"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::RayTracingPipelineInterfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164723 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::RayTracingPipelineInterfaceCreateInfoKHR(uint32_t maxPipelineRayPayloadSize_={},uint32_t maxPipelineRayHitAttributeSize_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 164723–164730

```
164729 Пустое тело функции.
```

<a id="sym-1975793"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::RayTracingPipelineInterfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164732 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::RayTracingPipelineInterfaceCreateInfoKHR(RayTracingPipelineInterfaceCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975794"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::RayTracingPipelineInterfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164734 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::RayTracingPipelineInterfaceCreateInfoKHR(VkRayTracingPipelineInterfaceCreateInfoKHR const & rhs)
```

AST · строки 164734–164737

```
164735 Инициализирует — : RayTracingPipelineInterfaceCreateInfoKHR( *reinterpret_cast<RayTracingPipelineInterfaceCreateInfoKHR const *>( &rhs ) )
164736 Пустое тело функции.
```

<a id="sym-1975795"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164739 · prototype

```
RayTracingPipelineInterfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator =(RayTracingPipelineInterfaceCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975796"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164742 · function

```
RayTracingPipelineInterfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator =(VkRayTracingPipelineInterfaceCreateInfoKHR const & rhs)
```

Границы Ctags · строки 164742–164746

```
164744 Записывает в *this значение *reinterpret_cast<RayTracingPipelineInterfaceCreateInfoKHR const *>( &rhs )
164745 Возвращает *this
```

<a id="sym-1975797"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164749 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineInterfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 164749–164753

```
164751 Записывает в pNext значение pNext_
164752 Возвращает *this
```

<a id="sym-1975798"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164755 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineInterfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 164755–164759

```
164757 Записывает в pNext значение pNext_
164758 Возвращает std::move( *this )
```

<a id="sym-1975799"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::setMaxPipelineRayPayloadSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164761 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineInterfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::setMaxPipelineRayPayloadSize(uint32_t maxPipelineRayPayloadSize_)
```

Границы Ctags · строки 164761–164765

```
164763 Записывает в maxPipelineRayPayloadSize значение maxPipelineRayPayloadSize_
164764 Возвращает *this
```

<a id="sym-1975800"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::setMaxPipelineRayPayloadSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164767 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineInterfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::setMaxPipelineRayPayloadSize(uint32_t maxPipelineRayPayloadSize_)
```

Границы Ctags · строки 164767–164772

```
164770 Записывает в maxPipelineRayPayloadSize значение maxPipelineRayPayloadSize_
164771 Возвращает std::move( *this )
```

<a id="sym-1975801"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::setMaxPipelineRayHitAttributeSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164774 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineInterfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::setMaxPipelineRayHitAttributeSize(uint32_t maxPipelineRayHitAttributeSize_)
```

Границы Ctags · строки 164774–164779

```
164777 Записывает в maxPipelineRayHitAttributeSize значение maxPipelineRayHitAttributeSize_
164778 Возвращает *this
```

<a id="sym-1975802"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::setMaxPipelineRayHitAttributeSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164781 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineInterfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::setMaxPipelineRayHitAttributeSize(uint32_t maxPipelineRayHitAttributeSize_)
```

Границы Ctags · строки 164781–164786

```
164784 Записывает в maxPipelineRayHitAttributeSize значение maxPipelineRayHitAttributeSize_
164785 Возвращает std::move( *this )
```

<a id="sym-1975803"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator VkRayTracingPipelineInterfaceCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164789 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator VkRayTracingPipelineInterfaceCreateInfoKHR const&() const
```

Границы Ctags · строки 164789–164792

```
164791 Возвращает *reinterpret_cast<const VkRayTracingPipelineInterfaceCreateInfoKHR *>( this )
```

<a id="sym-1975804"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator VkRayTracingPipelineInterfaceCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164794 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator VkRayTracingPipelineInterfaceCreateInfoKHR&()
```

Границы Ctags · строки 164794–164797

```
164796 Возвращает *reinterpret_cast<VkRayTracingPipelineInterfaceCreateInfoKHR *>( this )
```

<a id="sym-1975805"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator VkRayTracingPipelineInterfaceCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164799 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator VkRayTracingPipelineInterfaceCreateInfoKHR const*() const
```

Границы Ctags · строки 164799–164802

```
164801 Возвращает reinterpret_cast<const VkRayTracingPipelineInterfaceCreateInfoKHR *>( this )
```

<a id="sym-1975806"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator VkRayTracingPipelineInterfaceCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164804 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator VkRayTracingPipelineInterfaceCreateInfoKHR*()
```

Границы Ctags · строки 164804–164807

```
164806 Возвращает reinterpret_cast<VkRayTracingPipelineInterfaceCreateInfoKHR *>( this )
```

<a id="sym-1975807"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164810 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxPipelineRayPayloadSize, maxPipelineRayHitAttributeSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164810–164813

```
164812 Возвращает std::tie( sType, pNext, maxPipelineRayPayloadSize, maxPipelineRayHitAttributeSize )
```

<a id="sym-1975808"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164817 · prototype

```
auto VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator <=>(RayTracingPipelineInterfaceCreateInfoKHR const &) const
```

Явное объявление · строки 164817–164817

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975809"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164819 · function

```
bool VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator ==(RayTracingPipelineInterfaceCreateInfoKHR const & rhs) const
```

AST · строки 164819–164827

```
164821 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
164822   Возвращает this->reflect() == rhs.reflect()
164823   Ветка препроцессора — # else
164824     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( maxPipelineRayPayloadSize == rhs.maxPipelineRayPayloadSize ) && ( maxPipelineRayHitAttributeSize == rhs.maxPipelineRayHitAttributeSize )
```

<a id="sym-1975810"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164829 · function

```
bool VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR::operator !=(RayTracingPipelineInterfaceCreateInfoKHR const & rhs) const
```

AST · строки 164829–164832

```
164831 Возвращает !operator==( rhs )
```

<a id="sym-1975811"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::RayTracingPipelineCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164866 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::RayTracingPipelineCreateInfoKHR(PipelineCreateFlags flags_={},uint32_t stageCount_={},const PipelineShaderStageCreateInfo * pStages_={},uint32_t groupCount_={},const RayTracingShaderGroupCreateInfoKHR * pGroups_={},uint32_t maxPipelineRayRecursionDepth_={},const PipelineLibraryCreateInfoKHR * pLibraryInfo_={},const RayTracingPipelineInterfaceCreateInfoKHR * pLibraryInterface_={},const PipelineDynamicStateCreateInfo * pDynamicState_={},PipelineLayout layout_={},Pipeline basePipelineHandle_={},int32_t basePipelineIndex_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 164866–164893

```
164892 Пустое тело функции.
```

<a id="sym-1975812"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::RayTracingPipelineCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164895 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::RayTracingPipelineCreateInfoKHR(RayTracingPipelineCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975813"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::RayTracingPipelineCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164897 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::RayTracingPipelineCreateInfoKHR(VkRayTracingPipelineCreateInfoKHR const & rhs)
```

AST · строки 164897–164900

```
164898 Инициализирует — : RayTracingPipelineCreateInfoKHR( *reinterpret_cast<RayTracingPipelineCreateInfoKHR const *>( &rhs ) )
164899 Пустое тело функции.
```

<a id="sym-1975814"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::RayTracingPipelineCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164903 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::RayTracingPipelineCreateInfoKHR(PipelineCreateFlags flags_,ArrayProxyNoTemporaries<const PipelineShaderStageCreateInfo> const & stages_,ArrayProxyNoTemporaries<const RayTracingShaderGroupCreateInfoKHR> const & groups_={},uint32_t maxPipelineRayRecursionDepth_={},const PipelineLibraryCreateInfoKHR * pLibraryInfo_={},const RayTracingPipelineInterfaceCreateInfoKHR * pLibraryInterface_={},const PipelineDynamicStateCreateInfo * pDynamicState_={},PipelineLayout layout_={},Pipeline basePipelineHandle_={},int32_t basePipelineIndex_={},const void * pNext_=nullptr)
```

AST · строки 164903–164928

```
164914 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , stageCount( static_cast<uint32_t>( stages_.size() ) ) , pStages( stages_.data() ) , groupCount( static_cast<uint32_t>( groups_.size() ) ) , pGroups( groups_.data() ) , maxPipelineRayRecursionDepth( maxPipelineRayRecursionDepth_ ) , pLibraryInfo( pLibraryInfo_ ) , pLibraryInterface( pLibraryInterface_ ) , pDynamicState( pDynamicState_ ) , layout( layout_ ) , basePipelineHandle( basePipelineHandle_ ) , basePipelineIndex( basePipelineIndex_ )
164927 Пустое тело функции.
```

<a id="sym-1975815"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164931 · prototype

```
RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator =(RayTracingPipelineCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975816"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164934 · function

```
RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator =(VkRayTracingPipelineCreateInfoKHR const & rhs)
```

Границы Ctags · строки 164934–164938

```
164936 Записывает в *this значение *reinterpret_cast<RayTracingPipelineCreateInfoKHR const *>( &rhs )
164937 Возвращает *this
```

<a id="sym-1975817"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164941 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 164941–164945

```
164943 Записывает в pNext значение pNext_
164944 Возвращает *this
```

<a id="sym-1975818"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164947 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 164947–164951

```
164949 Записывает в pNext значение pNext_
164950 Возвращает std::move( *this )
```

<a id="sym-1975819"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164953 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setFlags(PipelineCreateFlags flags_)
```

Границы Ctags · строки 164953–164957

```
164955 Записывает в flags значение flags_
164956 Возвращает *this
```

<a id="sym-1975820"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164959 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setFlags(PipelineCreateFlags flags_)
```

Границы Ctags · строки 164959–164963

```
164961 Записывает в flags значение flags_
164962 Возвращает std::move( *this )
```

<a id="sym-1975821"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setStageCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164965 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setStageCount(uint32_t stageCount_)
```

Границы Ctags · строки 164965–164969

```
164967 Записывает в stageCount значение stageCount_
164968 Возвращает *this
```

<a id="sym-1975822"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setStageCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164971 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setStageCount(uint32_t stageCount_)
```

Границы Ctags · строки 164971–164975

```
164973 Записывает в stageCount значение stageCount_
164974 Возвращает std::move( *this )
```

<a id="sym-1975823"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164977 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPStages(const PipelineShaderStageCreateInfo * pStages_)
```

Границы Ctags · строки 164977–164981

```
164979 Записывает в pStages значение pStages_
164980 Возвращает *this
```

<a id="sym-1975824"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164983 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPStages(const PipelineShaderStageCreateInfo * pStages_)
```

Границы Ctags · строки 164983–164987

```
164985 Записывает в pStages значение pStages_
164986 Возвращает std::move( *this )
```

<a id="sym-1975825"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164990 · function

```
RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setStages(ArrayProxyNoTemporaries<const PipelineShaderStageCreateInfo> const & stages_)
```

Границы Ctags · строки 164990–164995

```
164992 Записывает в stageCount значение static_cast<uint32_t>( stages_.size() )
164993 Записывает в pStages значение stages_.data()
164994 Возвращает *this
```

<a id="sym-1975826"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setGroupCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 164998 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setGroupCount(uint32_t groupCount_)
```

Границы Ctags · строки 164998–165002

```
165000 Записывает в groupCount значение groupCount_
165001 Возвращает *this
```

<a id="sym-1975827"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setGroupCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165004 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setGroupCount(uint32_t groupCount_)
```

Границы Ctags · строки 165004–165008

```
165006 Записывает в groupCount значение groupCount_
165007 Возвращает std::move( *this )
```

<a id="sym-1975828"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPGroups

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165010 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPGroups(const RayTracingShaderGroupCreateInfoKHR * pGroups_)
```

Границы Ctags · строки 165010–165014

```
165012 Записывает в pGroups значение pGroups_
165013 Возвращает *this
```

<a id="sym-1975829"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPGroups

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165016 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPGroups(const RayTracingShaderGroupCreateInfoKHR * pGroups_)
```

Границы Ctags · строки 165016–165020

```
165018 Записывает в pGroups значение pGroups_
165019 Возвращает std::move( *this )
```

<a id="sym-1975830"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setGroups

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165023 · function

```
RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setGroups(ArrayProxyNoTemporaries<const RayTracingShaderGroupCreateInfoKHR> const & groups_)
```

Границы Ctags · строки 165023–165028

```
165025 Записывает в groupCount значение static_cast<uint32_t>( groups_.size() )
165026 Записывает в pGroups значение groups_.data()
165027 Возвращает *this
```

<a id="sym-1975831"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setMaxPipelineRayRecursionDepth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165031 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setMaxPipelineRayRecursionDepth(uint32_t maxPipelineRayRecursionDepth_)
```

Границы Ctags · строки 165031–165035

```
165033 Записывает в maxPipelineRayRecursionDepth значение maxPipelineRayRecursionDepth_
165034 Возвращает *this
```

<a id="sym-1975832"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setMaxPipelineRayRecursionDepth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165037 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setMaxPipelineRayRecursionDepth(uint32_t maxPipelineRayRecursionDepth_)
```

Границы Ctags · строки 165037–165041

```
165039 Записывает в maxPipelineRayRecursionDepth значение maxPipelineRayRecursionDepth_
165040 Возвращает std::move( *this )
```

<a id="sym-1975833"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPLibraryInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165043 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPLibraryInfo(const PipelineLibraryCreateInfoKHR * pLibraryInfo_)
```

Границы Ctags · строки 165043–165047

```
165045 Записывает в pLibraryInfo значение pLibraryInfo_
165046 Возвращает *this
```

<a id="sym-1975834"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPLibraryInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165049 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPLibraryInfo(const PipelineLibraryCreateInfoKHR * pLibraryInfo_)
```

Границы Ctags · строки 165049–165053

```
165051 Записывает в pLibraryInfo значение pLibraryInfo_
165052 Возвращает std::move( *this )
```

<a id="sym-1975835"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPLibraryInterface

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165055 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPLibraryInterface(const RayTracingPipelineInterfaceCreateInfoKHR * pLibraryInterface_)
```

Границы Ctags · строки 165055–165060

```
165058 Записывает в pLibraryInterface значение pLibraryInterface_
165059 Возвращает *this
```

<a id="sym-1975836"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPLibraryInterface

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165062 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPLibraryInterface(const RayTracingPipelineInterfaceCreateInfoKHR * pLibraryInterface_)
```

Границы Ctags · строки 165062–165067

```
165065 Записывает в pLibraryInterface значение pLibraryInterface_
165066 Возвращает std::move( *this )
```

<a id="sym-1975837"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPDynamicState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165069 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPDynamicState(const PipelineDynamicStateCreateInfo * pDynamicState_)
```

Границы Ctags · строки 165069–165073

```
165071 Записывает в pDynamicState значение pDynamicState_
165072 Возвращает *this
```

<a id="sym-1975838"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPDynamicState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165075 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setPDynamicState(const PipelineDynamicStateCreateInfo * pDynamicState_)
```

Границы Ctags · строки 165075–165079

```
165077 Записывает в pDynamicState значение pDynamicState_
165078 Возвращает std::move( *this )
```

<a id="sym-1975839"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165081 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 165081–165085

```
165083 Записывает в layout значение layout_
165084 Возвращает *this
```

<a id="sym-1975840"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165087 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 165087–165091

```
165089 Записывает в layout значение layout_
165090 Возвращает std::move( *this )
```

<a id="sym-1975841"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setBasePipelineHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165093 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setBasePipelineHandle(Pipeline basePipelineHandle_)
```

Границы Ctags · строки 165093–165097

```
165095 Записывает в basePipelineHandle значение basePipelineHandle_
165096 Возвращает *this
```

<a id="sym-1975842"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setBasePipelineHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165099 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setBasePipelineHandle(Pipeline basePipelineHandle_)
```

Границы Ctags · строки 165099–165103

```
165101 Записывает в basePipelineHandle значение basePipelineHandle_
165102 Возвращает std::move( *this )
```

<a id="sym-1975843"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setBasePipelineIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165105 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setBasePipelineIndex(int32_t basePipelineIndex_)
```

Границы Ctags · строки 165105–165109

```
165107 Записывает в basePipelineIndex значение basePipelineIndex_
165108 Возвращает *this
```

<a id="sym-1975844"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setBasePipelineIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165111 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoKHR && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::setBasePipelineIndex(int32_t basePipelineIndex_)
```

Границы Ctags · строки 165111–165115

```
165113 Записывает в basePipelineIndex значение basePipelineIndex_
165114 Возвращает std::move( *this )
```

<a id="sym-1975845"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator VkRayTracingPipelineCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165118 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator VkRayTracingPipelineCreateInfoKHR const&() const
```

Границы Ctags · строки 165118–165121

```
165120 Возвращает *reinterpret_cast<const VkRayTracingPipelineCreateInfoKHR *>( this )
```

<a id="sym-1975846"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator VkRayTracingPipelineCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165123 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator VkRayTracingPipelineCreateInfoKHR&()
```

Границы Ctags · строки 165123–165126

```
165125 Возвращает *reinterpret_cast<VkRayTracingPipelineCreateInfoKHR *>( this )
```

<a id="sym-1975847"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator VkRayTracingPipelineCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165128 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator VkRayTracingPipelineCreateInfoKHR const*() const
```

Границы Ctags · строки 165128–165131

```
165130 Возвращает reinterpret_cast<const VkRayTracingPipelineCreateInfoKHR *>( this )
```

<a id="sym-1975848"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator VkRayTracingPipelineCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165133 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator VkRayTracingPipelineCreateInfoKHR*()
```

Границы Ctags · строки 165133–165136

```
165135 Возвращает reinterpret_cast<VkRayTracingPipelineCreateInfoKHR *>( this )
```

<a id="sym-1975849"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165153 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, stageCount, pStages, groupCount, pGroups, maxPipelineRayRecursionDepth, pLibraryInfo, pLibraryInterface, pDynamicState, layout, basePipelineHandle, basePipelineIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165153–165169

```
165155 Возвращает std::tie( sType, pNext, flags, stageCount, pStages, groupCount, pGroups, maxPipelineRayRecursionDepth, pLibraryInfo, pLibraryInterface, pDynamicState, layout, basePipelineHandle, basePipelineIndex )
```

<a id="sym-1975850"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165173 · prototype

```
auto VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator <=>(RayTracingPipelineCreateInfoKHR const &) const
```

Явное объявление · строки 165173–165173

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975851"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165175 · function

```
bool VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator ==(RayTracingPipelineCreateInfoKHR const & rhs) const
```

AST · строки 165175–165185

```
165177 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
165178   Возвращает this->reflect() == rhs.reflect()
165179   Ветка препроцессора — # else
165180     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( stageCount == rhs.stageCount ) && ( pStages == rhs.pStages ) && ( groupCount == rhs.groupCount ) && ( pGroups == rhs.pGroups ) && ( maxPipelineRayRecursionDepth == rhs.maxPipelineRayRecursionDepth ) && ( pLibraryInfo == rhs.pLibraryInfo ) && ( pLibraryInterface == rhs.pLibraryInterface ) && ( pDynamicState == rhs.pDynamicState ) && ( layout == rhs.layout ) && ( basePipelineHandle == rhs.basePipelineHandle ) && ( basePipelineIndex == rhs.basePipelineIndex )
```

<a id="sym-1975852"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165187 · function

```
bool VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR::operator !=(RayTracingPipelineCreateInfoKHR const & rhs) const
```

AST · строки 165187–165190

```
165189 Возвращает !operator==( rhs )
```

<a id="sym-1975853"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::RayTracingShaderGroupCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165234 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::RayTracingShaderGroupCreateInfoNV(RayTracingShaderGroupTypeKHR type_=RayTracingShaderGroupTypeKHR::eGeneral,uint32_t generalShader_=ShaderUnusedNV,uint32_t closestHitShader_=ShaderUnusedNV,uint32_t anyHitShader_=ShaderUnusedNV,uint32_t intersectionShader_=ShaderUnusedNV,const void * pNext_=nullptr)
```

Границы Ctags · строки 165234–165247

```
165246 Пустое тело функции.
```

<a id="sym-1975854"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::RayTracingShaderGroupCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165249 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::RayTracingShaderGroupCreateInfoNV(RayTracingShaderGroupCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975855"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::RayTracingShaderGroupCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165251 · function

```
VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::RayTracingShaderGroupCreateInfoNV(VkRayTracingShaderGroupCreateInfoNV const & rhs)
```

AST · строки 165251–165254

```
165252 Инициализирует — : RayTracingShaderGroupCreateInfoNV( *reinterpret_cast<RayTracingShaderGroupCreateInfoNV const *>( &rhs ) )
165253 Пустое тело функции.
```

<a id="sym-1975856"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165256 · prototype

```
RayTracingShaderGroupCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator =(RayTracingShaderGroupCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975857"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165259 · function

```
RayTracingShaderGroupCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator =(VkRayTracingShaderGroupCreateInfoNV const & rhs)
```

Границы Ctags · строки 165259–165263

```
165261 Записывает в *this значение *reinterpret_cast<RayTracingShaderGroupCreateInfoNV const *>( &rhs )
165262 Возвращает *this
```

<a id="sym-1975858"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165266 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 165266–165270

```
165268 Записывает в pNext значение pNext_
165269 Возвращает *this
```

<a id="sym-1975859"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165272 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 165272–165276

```
165274 Записывает в pNext значение pNext_
165275 Возвращает std::move( *this )
```

<a id="sym-1975860"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165278 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setType(RayTracingShaderGroupTypeKHR type_)
```

Границы Ctags · строки 165278–165282

```
165280 Записывает в type значение type_
165281 Возвращает *this
```

<a id="sym-1975861"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165284 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setType(RayTracingShaderGroupTypeKHR type_)
```

Границы Ctags · строки 165284–165288

```
165286 Записывает в type значение type_
165287 Возвращает std::move( *this )
```

<a id="sym-1975862"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setGeneralShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165290 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setGeneralShader(uint32_t generalShader_)
```

Границы Ctags · строки 165290–165294

```
165292 Записывает в generalShader значение generalShader_
165293 Возвращает *this
```

<a id="sym-1975863"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setGeneralShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165296 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setGeneralShader(uint32_t generalShader_)
```

Границы Ctags · строки 165296–165300

```
165298 Записывает в generalShader значение generalShader_
165299 Возвращает std::move( *this )
```

<a id="sym-1975864"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setClosestHitShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165302 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setClosestHitShader(uint32_t closestHitShader_)
```

Границы Ctags · строки 165302–165306

```
165304 Записывает в closestHitShader значение closestHitShader_
165305 Возвращает *this
```

<a id="sym-1975865"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setClosestHitShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165308 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setClosestHitShader(uint32_t closestHitShader_)
```

Границы Ctags · строки 165308–165312

```
165310 Записывает в closestHitShader значение closestHitShader_
165311 Возвращает std::move( *this )
```

<a id="sym-1975866"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setAnyHitShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165314 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setAnyHitShader(uint32_t anyHitShader_)
```

Границы Ctags · строки 165314–165318

```
165316 Записывает в anyHitShader значение anyHitShader_
165317 Возвращает *this
```

<a id="sym-1975867"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setAnyHitShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165320 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setAnyHitShader(uint32_t anyHitShader_)
```

Границы Ctags · строки 165320–165324

```
165322 Записывает в anyHitShader значение anyHitShader_
165323 Возвращает std::move( *this )
```

<a id="sym-1975868"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setIntersectionShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165326 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setIntersectionShader(uint32_t intersectionShader_)
```

Границы Ctags · строки 165326–165330

```
165328 Записывает в intersectionShader значение intersectionShader_
165329 Возвращает *this
```

<a id="sym-1975869"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setIntersectionShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165332 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingShaderGroupCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::setIntersectionShader(uint32_t intersectionShader_)
```

Границы Ctags · строки 165332–165336

```
165334 Записывает в intersectionShader значение intersectionShader_
165335 Возвращает std::move( *this )
```

<a id="sym-1975870"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator VkRayTracingShaderGroupCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165339 · function

```
VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator VkRayTracingShaderGroupCreateInfoNV const&() const
```

Границы Ctags · строки 165339–165342

```
165341 Возвращает *reinterpret_cast<const VkRayTracingShaderGroupCreateInfoNV *>( this )
```

<a id="sym-1975871"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator VkRayTracingShaderGroupCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165344 · function

```
VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator VkRayTracingShaderGroupCreateInfoNV&()
```

Границы Ctags · строки 165344–165347

```
165346 Возвращает *reinterpret_cast<VkRayTracingShaderGroupCreateInfoNV *>( this )
```

<a id="sym-1975872"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator VkRayTracingShaderGroupCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165349 · function

```
VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator VkRayTracingShaderGroupCreateInfoNV const*() const
```

Границы Ctags · строки 165349–165352

```
165351 Возвращает reinterpret_cast<const VkRayTracingShaderGroupCreateInfoNV *>( this )
```

<a id="sym-1975873"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator VkRayTracingShaderGroupCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165354 · function

```
VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator VkRayTracingShaderGroupCreateInfoNV*()
```

Границы Ctags · строки 165354–165357

```
165356 Возвращает reinterpret_cast<VkRayTracingShaderGroupCreateInfoNV *>( this )
```

<a id="sym-1975874"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165367 · function

```
VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, type, generalShader, closestHitShader, anyHitShader, intersectionShader . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165367–165370

```
165369 Возвращает std::tie( sType, pNext, type, generalShader, closestHitShader, anyHitShader, intersectionShader )
```

<a id="sym-1975875"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165374 · prototype

```
auto VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator <=>(RayTracingShaderGroupCreateInfoNV const &) const
```

Явное объявление · строки 165374–165374

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975876"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165376 · function

```
bool VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator ==(RayTracingShaderGroupCreateInfoNV const & rhs) const
```

AST · строки 165376–165384

```
165378 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
165379   Возвращает this->reflect() == rhs.reflect()
165380   Ветка препроцессора — # else
165381     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( type == rhs.type ) && ( generalShader == rhs.generalShader ) && ( closestHitShader == rhs.closestHitShader ) && ( anyHitShader == rhs.anyHitShader ) && ( intersectionShader == rhs.intersectionShader )
```

<a id="sym-1975877"></a>

## VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165386 · function

```
bool VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV::operator !=(RayTracingShaderGroupCreateInfoNV const & rhs) const
```

AST · строки 165386–165389

```
165388 Возвращает !operator==( rhs )
```

<a id="sym-1975878"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::RayTracingPipelineCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165426 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::RayTracingPipelineCreateInfoNV(PipelineCreateFlags flags_={},uint32_t stageCount_={},const PipelineShaderStageCreateInfo * pStages_={},uint32_t groupCount_={},const RayTracingShaderGroupCreateInfoNV * pGroups_={},uint32_t maxRecursionDepth_={},PipelineLayout layout_={},Pipeline basePipelineHandle_={},int32_t basePipelineIndex_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 165426–165447

```
165446 Пустое тело функции.
```

<a id="sym-1975879"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::RayTracingPipelineCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165449 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::RayTracingPipelineCreateInfoNV(RayTracingPipelineCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975880"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::RayTracingPipelineCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165451 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::RayTracingPipelineCreateInfoNV(VkRayTracingPipelineCreateInfoNV const & rhs)
```

AST · строки 165451–165454

```
165452 Инициализирует — : RayTracingPipelineCreateInfoNV( *reinterpret_cast<RayTracingPipelineCreateInfoNV const *>( &rhs ) )
165453 Пустое тело функции.
```

<a id="sym-1975881"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::RayTracingPipelineCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165457 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::RayTracingPipelineCreateInfoNV(PipelineCreateFlags flags_,ArrayProxyNoTemporaries<const PipelineShaderStageCreateInfo> const & stages_,ArrayProxyNoTemporaries<const RayTracingShaderGroupCreateInfoNV> const & groups_={},uint32_t maxRecursionDepth_={},PipelineLayout layout_={},Pipeline basePipelineHandle_={},int32_t basePipelineIndex_={},const void * pNext_=nullptr)
```

AST · строки 165457–165476

```
165465 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , stageCount( static_cast<uint32_t>( stages_.size() ) ) , pStages( stages_.data() ) , groupCount( static_cast<uint32_t>( groups_.size() ) ) , pGroups( groups_.data() ) , maxRecursionDepth( maxRecursionDepth_ ) , layout( layout_ ) , basePipelineHandle( basePipelineHandle_ ) , basePipelineIndex( basePipelineIndex_ )
165475 Пустое тело функции.
```

<a id="sym-1975882"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165479 · prototype

```
RayTracingPipelineCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator =(RayTracingPipelineCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975883"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165482 · function

```
RayTracingPipelineCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator =(VkRayTracingPipelineCreateInfoNV const & rhs)
```

Границы Ctags · строки 165482–165486

```
165484 Записывает в *this значение *reinterpret_cast<RayTracingPipelineCreateInfoNV const *>( &rhs )
165485 Возвращает *this
```

<a id="sym-1975884"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165489 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 165489–165493

```
165491 Записывает в pNext значение pNext_
165492 Возвращает *this
```

<a id="sym-1975885"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165495 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 165495–165499

```
165497 Записывает в pNext значение pNext_
165498 Возвращает std::move( *this )
```

<a id="sym-1975886"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165501 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setFlags(PipelineCreateFlags flags_)
```

Границы Ctags · строки 165501–165505

```
165503 Записывает в flags значение flags_
165504 Возвращает *this
```

<a id="sym-1975887"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165507 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setFlags(PipelineCreateFlags flags_)
```

Границы Ctags · строки 165507–165511

```
165509 Записывает в flags значение flags_
165510 Возвращает std::move( *this )
```

<a id="sym-1975888"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setStageCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165513 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setStageCount(uint32_t stageCount_)
```

Границы Ctags · строки 165513–165517

```
165515 Записывает в stageCount значение stageCount_
165516 Возвращает *this
```

<a id="sym-1975889"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setStageCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165519 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setStageCount(uint32_t stageCount_)
```

Границы Ctags · строки 165519–165523

```
165521 Записывает в stageCount значение stageCount_
165522 Возвращает std::move( *this )
```

<a id="sym-1975890"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setPStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165525 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setPStages(const PipelineShaderStageCreateInfo * pStages_)
```

Границы Ctags · строки 165525–165529

```
165527 Записывает в pStages значение pStages_
165528 Возвращает *this
```

<a id="sym-1975891"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setPStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165531 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setPStages(const PipelineShaderStageCreateInfo * pStages_)
```

Границы Ctags · строки 165531–165535

```
165533 Записывает в pStages значение pStages_
165534 Возвращает std::move( *this )
```

<a id="sym-1975892"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165538 · function

```
RayTracingPipelineCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setStages(ArrayProxyNoTemporaries<const PipelineShaderStageCreateInfo> const & stages_)
```

Границы Ctags · строки 165538–165543

```
165540 Записывает в stageCount значение static_cast<uint32_t>( stages_.size() )
165541 Записывает в pStages значение stages_.data()
165542 Возвращает *this
```

<a id="sym-1975893"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setGroupCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165546 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setGroupCount(uint32_t groupCount_)
```

Границы Ctags · строки 165546–165550

```
165548 Записывает в groupCount значение groupCount_
165549 Возвращает *this
```

<a id="sym-1975894"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setGroupCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165552 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setGroupCount(uint32_t groupCount_)
```

Границы Ctags · строки 165552–165556

```
165554 Записывает в groupCount значение groupCount_
165555 Возвращает std::move( *this )
```

<a id="sym-1975895"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setPGroups

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165558 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setPGroups(const RayTracingShaderGroupCreateInfoNV * pGroups_)
```

Границы Ctags · строки 165558–165562

```
165560 Записывает в pGroups значение pGroups_
165561 Возвращает *this
```

<a id="sym-1975896"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setPGroups

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165564 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setPGroups(const RayTracingShaderGroupCreateInfoNV * pGroups_)
```

Границы Ctags · строки 165564–165568

```
165566 Записывает в pGroups значение pGroups_
165567 Возвращает std::move( *this )
```

<a id="sym-1975897"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setGroups

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165571 · function

```
RayTracingPipelineCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setGroups(ArrayProxyNoTemporaries<const RayTracingShaderGroupCreateInfoNV> const & groups_)
```

Границы Ctags · строки 165571–165576

```
165573 Записывает в groupCount значение static_cast<uint32_t>( groups_.size() )
165574 Записывает в pGroups значение groups_.data()
165575 Возвращает *this
```

<a id="sym-1975898"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setMaxRecursionDepth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165579 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setMaxRecursionDepth(uint32_t maxRecursionDepth_)
```

Границы Ctags · строки 165579–165583

```
165581 Записывает в maxRecursionDepth значение maxRecursionDepth_
165582 Возвращает *this
```

<a id="sym-1975899"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setMaxRecursionDepth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165585 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setMaxRecursionDepth(uint32_t maxRecursionDepth_)
```

Границы Ctags · строки 165585–165589

```
165587 Записывает в maxRecursionDepth значение maxRecursionDepth_
165588 Возвращает std::move( *this )
```

<a id="sym-1975900"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165591 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 165591–165595

```
165593 Записывает в layout значение layout_
165594 Возвращает *this
```

<a id="sym-1975901"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165597 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 165597–165601

```
165599 Записывает в layout значение layout_
165600 Возвращает std::move( *this )
```

<a id="sym-1975902"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setBasePipelineHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165603 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setBasePipelineHandle(Pipeline basePipelineHandle_)
```

Границы Ctags · строки 165603–165607

```
165605 Записывает в basePipelineHandle значение basePipelineHandle_
165606 Возвращает *this
```

<a id="sym-1975903"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setBasePipelineHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165609 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setBasePipelineHandle(Pipeline basePipelineHandle_)
```

Границы Ctags · строки 165609–165613

```
165611 Записывает в basePipelineHandle значение basePipelineHandle_
165612 Возвращает std::move( *this )
```

<a id="sym-1975904"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setBasePipelineIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165615 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV & VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setBasePipelineIndex(int32_t basePipelineIndex_)
```

Границы Ctags · строки 165615–165619

```
165617 Записывает в basePipelineIndex значение basePipelineIndex_
165618 Возвращает *this
```

<a id="sym-1975905"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setBasePipelineIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165621 · function

```
VULKAN_HPP_CONSTEXPR_14 RayTracingPipelineCreateInfoNV && VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::setBasePipelineIndex(int32_t basePipelineIndex_)
```

Границы Ctags · строки 165621–165625

```
165623 Записывает в basePipelineIndex значение basePipelineIndex_
165624 Возвращает std::move( *this )
```

<a id="sym-1975906"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator VkRayTracingPipelineCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165628 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator VkRayTracingPipelineCreateInfoNV const&() const
```

Границы Ctags · строки 165628–165631

```
165630 Возвращает *reinterpret_cast<const VkRayTracingPipelineCreateInfoNV *>( this )
```

<a id="sym-1975907"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator VkRayTracingPipelineCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165633 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator VkRayTracingPipelineCreateInfoNV&()
```

Границы Ctags · строки 165633–165636

```
165635 Возвращает *reinterpret_cast<VkRayTracingPipelineCreateInfoNV *>( this )
```

<a id="sym-1975908"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator VkRayTracingPipelineCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165638 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator VkRayTracingPipelineCreateInfoNV const*() const
```

Границы Ctags · строки 165638–165641

```
165640 Возвращает reinterpret_cast<const VkRayTracingPipelineCreateInfoNV *>( this )
```

<a id="sym-1975909"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator VkRayTracingPipelineCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165643 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator VkRayTracingPipelineCreateInfoNV*()
```

Границы Ctags · строки 165643–165646

```
165645 Возвращает reinterpret_cast<VkRayTracingPipelineCreateInfoNV *>( this )
```

<a id="sym-1975910"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165660 · function

```
VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, stageCount, pStages, groupCount, pGroups, maxRecursionDepth, layout, basePipelineHandle, basePipelineIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165660–165663

```
165662 Возвращает std::tie( sType, pNext, flags, stageCount, pStages, groupCount, pGroups, maxRecursionDepth, layout, basePipelineHandle, basePipelineIndex )
```

<a id="sym-1975911"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165667 · prototype

```
auto VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator <=>(RayTracingPipelineCreateInfoNV const &) const
```

Явное объявление · строки 165667–165667

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975912"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165669 · function

```
bool VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator ==(RayTracingPipelineCreateInfoNV const & rhs) const
```

AST · строки 165669–165678

```
165671 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
165672   Возвращает this->reflect() == rhs.reflect()
165673   Ветка препроцессора — # else
165674     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( stageCount == rhs.stageCount ) && ( pStages == rhs.pStages ) && ( groupCount == rhs.groupCount ) && ( pGroups == rhs.pGroups ) && ( maxRecursionDepth == rhs.maxRecursionDepth ) && ( layout == rhs.layout ) && ( basePipelineHandle == rhs.basePipelineHandle ) && ( basePipelineIndex == rhs.basePipelineIndex )
```

<a id="sym-1975913"></a>

## VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165680 · function

```
bool VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV::operator !=(RayTracingPipelineCreateInfoNV const & rhs) const
```

AST · строки 165680–165683

```
165682 Возвращает !operator==( rhs )
```

<a id="sym-1975914"></a>

## VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::RefreshCycleDurationGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165720 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::RefreshCycleDurationGOOGLE(uint64_t refreshDuration_={} )
```

Границы Ctags · строки 165720–165720

```
165720 Пустое тело функции.
```

<a id="sym-1975915"></a>

## VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::RefreshCycleDurationGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165722 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::RefreshCycleDurationGOOGLE(RefreshCycleDurationGOOGLE const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975916"></a>

## VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::RefreshCycleDurationGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165724 · function

```
VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::RefreshCycleDurationGOOGLE(VkRefreshCycleDurationGOOGLE const & rhs)
```

AST · строки 165724–165727

```
165725 Инициализирует — : RefreshCycleDurationGOOGLE( *reinterpret_cast<RefreshCycleDurationGOOGLE const *>( &rhs ) )
165726 Пустое тело функции.
```

<a id="sym-1975917"></a>

## VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165729 · prototype

```
RefreshCycleDurationGOOGLE & VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator =(RefreshCycleDurationGOOGLE const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975918"></a>

## VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165732 · function

```
RefreshCycleDurationGOOGLE & VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator =(VkRefreshCycleDurationGOOGLE const & rhs)
```

Границы Ctags · строки 165732–165736

```
165734 Записывает в *this значение *reinterpret_cast<RefreshCycleDurationGOOGLE const *>( &rhs )
165735 Возвращает *this
```

<a id="sym-1975919"></a>

## VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator VkRefreshCycleDurationGOOGLE const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165738 · function

```
VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator VkRefreshCycleDurationGOOGLE const&() const
```

Границы Ctags · строки 165738–165741

```
165740 Возвращает *reinterpret_cast<const VkRefreshCycleDurationGOOGLE *>( this )
```

<a id="sym-1975920"></a>

## VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator VkRefreshCycleDurationGOOGLE&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165743 · function

```
VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator VkRefreshCycleDurationGOOGLE&()
```

Границы Ctags · строки 165743–165746

```
165745 Возвращает *reinterpret_cast<VkRefreshCycleDurationGOOGLE *>( this )
```

<a id="sym-1975921"></a>

## VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator VkRefreshCycleDurationGOOGLE const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165748 · function

```
VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator VkRefreshCycleDurationGOOGLE const*() const
```

Границы Ctags · строки 165748–165751

```
165750 Возвращает reinterpret_cast<const VkRefreshCycleDurationGOOGLE *>( this )
```

<a id="sym-1975922"></a>

## VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator VkRefreshCycleDurationGOOGLE*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165753 · function

```
VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator VkRefreshCycleDurationGOOGLE*()
```

Границы Ctags · строки 165753–165756

```
165755 Возвращает reinterpret_cast<VkRefreshCycleDurationGOOGLE *>( this )
```

<a id="sym-1975923"></a>

## VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165759 · function

```
std::tuple<uint64_t const &> VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::reflect() const
```

Возвращает результат std::tie с аргументами  refreshDuration . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 165759–165762

```
165761 Возвращает std::tie( refreshDuration )
```

<a id="sym-1975924"></a>

## VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165766 · prototype

```
auto VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator <=>(RefreshCycleDurationGOOGLE const &) const
```

Явное объявление · строки 165766–165766

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975925"></a>

## VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165768 · function

```
bool VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator ==(RefreshCycleDurationGOOGLE const & rhs) const
```

AST · строки 165768–165775

```
165770 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
165771   Возвращает this->reflect() == rhs.reflect()
165772   Ветка препроцессора — # else
165773     Возвращает ( refreshDuration == rhs.refreshDuration )
```

<a id="sym-1975926"></a>

## VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165777 · function

```
bool VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE::operator !=(RefreshCycleDurationGOOGLE const & rhs) const
```

AST · строки 165777–165780

```
165779 Возвращает !operator==( rhs )
```

<a id="sym-1975927"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::ReleaseCapturedPipelineDataInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165805 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::ReleaseCapturedPipelineDataInfoKHR(Pipeline pipeline_={},void * pNext_=nullptr)
```

Границы Ctags · строки 165805–165809

```
165808 Пустое тело функции.
```

<a id="sym-1975928"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::ReleaseCapturedPipelineDataInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165811 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::ReleaseCapturedPipelineDataInfoKHR(ReleaseCapturedPipelineDataInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975929"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::ReleaseCapturedPipelineDataInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165813 · function

```
VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::ReleaseCapturedPipelineDataInfoKHR(VkReleaseCapturedPipelineDataInfoKHR const & rhs)
```

AST · строки 165813–165816

```
165814 Инициализирует — : ReleaseCapturedPipelineDataInfoKHR( *reinterpret_cast<ReleaseCapturedPipelineDataInfoKHR const *>( &rhs ) )
165815 Пустое тело функции.
```

<a id="sym-1975930"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165818 · prototype

```
ReleaseCapturedPipelineDataInfoKHR & VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator =(ReleaseCapturedPipelineDataInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975931"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165821 · function

```
ReleaseCapturedPipelineDataInfoKHR & VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator =(VkReleaseCapturedPipelineDataInfoKHR const & rhs)
```

Границы Ctags · строки 165821–165825

```
165823 Записывает в *this значение *reinterpret_cast<ReleaseCapturedPipelineDataInfoKHR const *>( &rhs )
165824 Возвращает *this
```

<a id="sym-1975932"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165828 · function

```
VULKAN_HPP_CONSTEXPR_14 ReleaseCapturedPipelineDataInfoKHR & VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 165828–165832

```
165830 Записывает в pNext значение pNext_
165831 Возвращает *this
```

<a id="sym-1975933"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165834 · function

```
VULKAN_HPP_CONSTEXPR_14 ReleaseCapturedPipelineDataInfoKHR && VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 165834–165838

```
165836 Записывает в pNext значение pNext_
165837 Возвращает std::move( *this )
```

<a id="sym-1975934"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::setPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165840 · function

```
VULKAN_HPP_CONSTEXPR_14 ReleaseCapturedPipelineDataInfoKHR & VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::setPipeline(Pipeline pipeline_)
```

Границы Ctags · строки 165840–165844

```
165842 Записывает в pipeline значение pipeline_
165843 Возвращает *this
```

<a id="sym-1975935"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::setPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165846 · function

```
VULKAN_HPP_CONSTEXPR_14 ReleaseCapturedPipelineDataInfoKHR && VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::setPipeline(Pipeline pipeline_)
```

Границы Ctags · строки 165846–165850

```
165848 Записывает в pipeline значение pipeline_
165849 Возвращает std::move( *this )
```

<a id="sym-1975936"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator VkReleaseCapturedPipelineDataInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165853 · function

```
VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator VkReleaseCapturedPipelineDataInfoKHR const&() const
```

Границы Ctags · строки 165853–165856

```
165855 Возвращает *reinterpret_cast<const VkReleaseCapturedPipelineDataInfoKHR *>( this )
```

<a id="sym-1975937"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator VkReleaseCapturedPipelineDataInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165858 · function

```
VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator VkReleaseCapturedPipelineDataInfoKHR&()
```

Границы Ctags · строки 165858–165861

```
165860 Возвращает *reinterpret_cast<VkReleaseCapturedPipelineDataInfoKHR *>( this )
```

<a id="sym-1975938"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator VkReleaseCapturedPipelineDataInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165863 · function

```
VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator VkReleaseCapturedPipelineDataInfoKHR const*() const
```

Границы Ctags · строки 165863–165866

```
165865 Возвращает reinterpret_cast<const VkReleaseCapturedPipelineDataInfoKHR *>( this )
```

<a id="sym-1975939"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator VkReleaseCapturedPipelineDataInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165868 · function

```
VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator VkReleaseCapturedPipelineDataInfoKHR*()
```

Границы Ctags · строки 165868–165871

```
165870 Возвращает reinterpret_cast<VkReleaseCapturedPipelineDataInfoKHR *>( this )
```

<a id="sym-1975940"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165874 · function

```
std::tuple<StructureType const &,void * const &,Pipeline const &> VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pipeline . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 165874–165877

```
165876 Возвращает std::tie( sType, pNext, pipeline )
```

<a id="sym-1975941"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165881 · prototype

```
auto VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator <=>(ReleaseCapturedPipelineDataInfoKHR const &) const
```

Явное объявление · строки 165881–165881

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975942"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165883 · function

```
bool VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator ==(ReleaseCapturedPipelineDataInfoKHR const & rhs) const
```

AST · строки 165883–165890

```
165885 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
165886   Возвращает this->reflect() == rhs.reflect()
165887   Ветка препроцессора — # else
165888     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pipeline == rhs.pipeline )
```

<a id="sym-1975943"></a>

## VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165892 · function

```
bool VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR::operator !=(ReleaseCapturedPipelineDataInfoKHR const & rhs) const
```

AST · строки 165892–165895

```
165894 Возвращает !operator==( rhs )
```

<a id="sym-1975944"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::ReleaseSwapchainImagesInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165928 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::ReleaseSwapchainImagesInfoKHR(SwapchainKHR swapchain_={},uint32_t imageIndexCount_={},const uint32_t * pImageIndices_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 165928–165937

```
165936 Пустое тело функции.
```

<a id="sym-1975945"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::ReleaseSwapchainImagesInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165939 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::ReleaseSwapchainImagesInfoKHR(ReleaseSwapchainImagesInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975946"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::ReleaseSwapchainImagesInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165941 · function

```
VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::ReleaseSwapchainImagesInfoKHR(VkReleaseSwapchainImagesInfoKHR const & rhs)
```

AST · строки 165941–165944

```
165942 Инициализирует — : ReleaseSwapchainImagesInfoKHR( *reinterpret_cast<ReleaseSwapchainImagesInfoKHR const *>( &rhs ) )
165943 Пустое тело функции.
```

<a id="sym-1975947"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::ReleaseSwapchainImagesInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165947 · function

```
VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::ReleaseSwapchainImagesInfoKHR(SwapchainKHR swapchain_,ArrayProxyNoTemporaries<const uint32_t> const & imageIndices_,const void * pNext_=nullptr)
```

AST · строки 165947–165950

```
165948 Инициализирует — : pNext( pNext_ ), swapchain( swapchain_ ), imageIndexCount( static_cast<uint32_t>( imageIndices_.size() ) ), pImageIndices( imageIndices_.data() )
165949 Пустое тело функции.
```

<a id="sym-1975948"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165953 · prototype

```
ReleaseSwapchainImagesInfoKHR & VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator =(ReleaseSwapchainImagesInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975949"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165956 · function

```
ReleaseSwapchainImagesInfoKHR & VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator =(VkReleaseSwapchainImagesInfoKHR const & rhs)
```

Границы Ctags · строки 165956–165960

```
165958 Записывает в *this значение *reinterpret_cast<ReleaseSwapchainImagesInfoKHR const *>( &rhs )
165959 Возвращает *this
```

<a id="sym-1975950"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165963 · function

```
VULKAN_HPP_CONSTEXPR_14 ReleaseSwapchainImagesInfoKHR & VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 165963–165967

```
165965 Записывает в pNext значение pNext_
165966 Возвращает *this
```

<a id="sym-1975951"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165969 · function

```
VULKAN_HPP_CONSTEXPR_14 ReleaseSwapchainImagesInfoKHR && VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 165969–165973

```
165971 Записывает в pNext значение pNext_
165972 Возвращает std::move( *this )
```

<a id="sym-1975952"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setSwapchain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165975 · function

```
VULKAN_HPP_CONSTEXPR_14 ReleaseSwapchainImagesInfoKHR & VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setSwapchain(SwapchainKHR swapchain_)
```

Границы Ctags · строки 165975–165979

```
165977 Записывает в swapchain значение swapchain_
165978 Возвращает *this
```

<a id="sym-1975953"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setSwapchain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165981 · function

```
VULKAN_HPP_CONSTEXPR_14 ReleaseSwapchainImagesInfoKHR && VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setSwapchain(SwapchainKHR swapchain_)
```

Границы Ctags · строки 165981–165985

```
165983 Записывает в swapchain значение swapchain_
165984 Возвращает std::move( *this )
```

<a id="sym-1975954"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setImageIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165987 · function

```
VULKAN_HPP_CONSTEXPR_14 ReleaseSwapchainImagesInfoKHR & VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setImageIndexCount(uint32_t imageIndexCount_)
```

Границы Ctags · строки 165987–165991

```
165989 Записывает в imageIndexCount значение imageIndexCount_
165990 Возвращает *this
```

<a id="sym-1975955"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setImageIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165993 · function

```
VULKAN_HPP_CONSTEXPR_14 ReleaseSwapchainImagesInfoKHR && VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setImageIndexCount(uint32_t imageIndexCount_)
```

Границы Ctags · строки 165993–165997

```
165995 Записывает в imageIndexCount значение imageIndexCount_
165996 Возвращает std::move( *this )
```

<a id="sym-1975956"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setPImageIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 165999 · function

```
VULKAN_HPP_CONSTEXPR_14 ReleaseSwapchainImagesInfoKHR & VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setPImageIndices(const uint32_t * pImageIndices_)
```

Границы Ctags · строки 165999–166003

```
166001 Записывает в pImageIndices значение pImageIndices_
166002 Возвращает *this
```

<a id="sym-1975957"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setPImageIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166005 · function

```
VULKAN_HPP_CONSTEXPR_14 ReleaseSwapchainImagesInfoKHR && VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setPImageIndices(const uint32_t * pImageIndices_)
```

Границы Ctags · строки 166005–166009

```
166007 Записывает в pImageIndices значение pImageIndices_
166008 Возвращает std::move( *this )
```

<a id="sym-1975958"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setImageIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166012 · function

```
ReleaseSwapchainImagesInfoKHR & VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::setImageIndices(ArrayProxyNoTemporaries<const uint32_t> const & imageIndices_)
```

Границы Ctags · строки 166012–166017

```
166014 Записывает в imageIndexCount значение static_cast<uint32_t>( imageIndices_.size() )
166015 Записывает в pImageIndices значение imageIndices_.data()
166016 Возвращает *this
```

<a id="sym-1975959"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator VkReleaseSwapchainImagesInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166021 · function

```
VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator VkReleaseSwapchainImagesInfoKHR const&() const
```

Границы Ctags · строки 166021–166024

```
166023 Возвращает *reinterpret_cast<const VkReleaseSwapchainImagesInfoKHR *>( this )
```

<a id="sym-1975960"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator VkReleaseSwapchainImagesInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166026 · function

```
VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator VkReleaseSwapchainImagesInfoKHR&()
```

Границы Ctags · строки 166026–166029

```
166028 Возвращает *reinterpret_cast<VkReleaseSwapchainImagesInfoKHR *>( this )
```

<a id="sym-1975961"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator VkReleaseSwapchainImagesInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166031 · function

```
VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator VkReleaseSwapchainImagesInfoKHR const*() const
```

Границы Ctags · строки 166031–166034

```
166033 Возвращает reinterpret_cast<const VkReleaseSwapchainImagesInfoKHR *>( this )
```

<a id="sym-1975962"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator VkReleaseSwapchainImagesInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166036 · function

```
VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator VkReleaseSwapchainImagesInfoKHR*()
```

Границы Ctags · строки 166036–166039

```
166038 Возвращает reinterpret_cast<VkReleaseSwapchainImagesInfoKHR *>( this )
```

<a id="sym-1975963"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166043 · function

```
std::tuple<StructureType const &,const void * const &,SwapchainKHR const &,uint32_t const &,const uint32_t * const &> VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, swapchain, imageIndexCount, pImageIndices . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166043–166046

```
166045 Возвращает std::tie( sType, pNext, swapchain, imageIndexCount, pImageIndices )
```

<a id="sym-1975964"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166050 · prototype

```
auto VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator <=>(ReleaseSwapchainImagesInfoKHR const &) const
```

Явное объявление · строки 166050–166050

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975965"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166052 · function

```
bool VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator ==(ReleaseSwapchainImagesInfoKHR const & rhs) const
```

AST · строки 166052–166060

```
166054 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
166055   Возвращает this->reflect() == rhs.reflect()
166056   Ветка препроцессора — # else
166057     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( swapchain == rhs.swapchain ) && ( imageIndexCount == rhs.imageIndexCount ) && ( pImageIndices == rhs.pImageIndices )
```

<a id="sym-1975966"></a>

## VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166062 · function

```
bool VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR::operator !=(ReleaseSwapchainImagesInfoKHR const & rhs) const
```

AST · строки 166062–166065

```
166064 Возвращает !operator==( rhs )
```

<a id="sym-1975967"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::RenderPassAttachmentBeginInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166103 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::RenderPassAttachmentBeginInfo(uint32_t attachmentCount_={},const ImageView * pAttachments_={},const void * pNext_=nullptr)
```

AST · строки 166103–166108

```
166104 Инициализирует — : pNext{ pNext_ } , attachmentCount{ attachmentCount_ } , pAttachments{ pAttachments_ }
166107 Пустое тело функции.
```

<a id="sym-1975968"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::RenderPassAttachmentBeginInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166110 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::RenderPassAttachmentBeginInfo(RenderPassAttachmentBeginInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975969"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::RenderPassAttachmentBeginInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166112 · function

```
VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::RenderPassAttachmentBeginInfo(VkRenderPassAttachmentBeginInfo const & rhs)
```

AST · строки 166112–166115

```
166113 Инициализирует — : RenderPassAttachmentBeginInfo( *reinterpret_cast<RenderPassAttachmentBeginInfo const *>( &rhs ) )
166114 Пустое тело функции.
```

<a id="sym-1975970"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::RenderPassAttachmentBeginInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166118 · function

```
VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::RenderPassAttachmentBeginInfo(ArrayProxyNoTemporaries<const ImageView> const & attachments_,const void * pNext_=nullptr)
```

AST · строки 166118–166121

```
166119 Инициализирует — : pNext( pNext_ ), attachmentCount( static_cast<uint32_t>( attachments_.size() ) ), pAttachments( attachments_.data() )
166120 Пустое тело функции.
```

<a id="sym-1975971"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166124 · prototype

```
RenderPassAttachmentBeginInfo & VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator =(RenderPassAttachmentBeginInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975972"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166127 · function

```
RenderPassAttachmentBeginInfo & VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator =(VkRenderPassAttachmentBeginInfo const & rhs)
```

Границы Ctags · строки 166127–166131

```
166129 Записывает в *this значение *reinterpret_cast<RenderPassAttachmentBeginInfo const *>( &rhs )
166130 Возвращает *this
```

<a id="sym-1975973"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166134 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassAttachmentBeginInfo & VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 166134–166138

```
166136 Записывает в pNext значение pNext_
166137 Возвращает *this
```

<a id="sym-1975974"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166140 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassAttachmentBeginInfo && VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 166140–166144

```
166142 Записывает в pNext значение pNext_
166143 Возвращает std::move( *this )
```

<a id="sym-1975975"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::setAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166146 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassAttachmentBeginInfo & VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::setAttachmentCount(uint32_t attachmentCount_)
```

Границы Ctags · строки 166146–166150

```
166148 Записывает в attachmentCount значение attachmentCount_
166149 Возвращает *this
```

<a id="sym-1975976"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::setAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166152 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassAttachmentBeginInfo && VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::setAttachmentCount(uint32_t attachmentCount_)
```

Границы Ctags · строки 166152–166156

```
166154 Записывает в attachmentCount значение attachmentCount_
166155 Возвращает std::move( *this )
```

<a id="sym-1975977"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::setPAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166158 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassAttachmentBeginInfo & VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::setPAttachments(const ImageView * pAttachments_)
```

Границы Ctags · строки 166158–166162

```
166160 Записывает в pAttachments значение pAttachments_
166161 Возвращает *this
```

<a id="sym-1975978"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::setPAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166164 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassAttachmentBeginInfo && VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::setPAttachments(const ImageView * pAttachments_)
```

Границы Ctags · строки 166164–166168

```
166166 Записывает в pAttachments значение pAttachments_
166167 Возвращает std::move( *this )
```

<a id="sym-1975979"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::setAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166171 · function

```
RenderPassAttachmentBeginInfo & VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::setAttachments(ArrayProxyNoTemporaries<const ImageView> const & attachments_)
```

Границы Ctags · строки 166171–166176

```
166173 Записывает в attachmentCount значение static_cast<uint32_t>( attachments_.size() )
166174 Записывает в pAttachments значение attachments_.data()
166175 Возвращает *this
```

<a id="sym-1975980"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator VkRenderPassAttachmentBeginInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166180 · function

```
VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator VkRenderPassAttachmentBeginInfo const&() const
```

Границы Ctags · строки 166180–166183

```
166182 Возвращает *reinterpret_cast<const VkRenderPassAttachmentBeginInfo *>( this )
```

<a id="sym-1975981"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator VkRenderPassAttachmentBeginInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166185 · function

```
VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator VkRenderPassAttachmentBeginInfo&()
```

Границы Ctags · строки 166185–166188

```
166187 Возвращает *reinterpret_cast<VkRenderPassAttachmentBeginInfo *>( this )
```

<a id="sym-1975982"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator VkRenderPassAttachmentBeginInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166190 · function

```
VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator VkRenderPassAttachmentBeginInfo const*() const
```

Границы Ctags · строки 166190–166193

```
166192 Возвращает reinterpret_cast<const VkRenderPassAttachmentBeginInfo *>( this )
```

<a id="sym-1975983"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator VkRenderPassAttachmentBeginInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166195 · function

```
VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator VkRenderPassAttachmentBeginInfo*()
```

Границы Ctags · строки 166195–166198

```
166197 Возвращает reinterpret_cast<VkRenderPassAttachmentBeginInfo *>( this )
```

<a id="sym-1975984"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166201 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const ImageView * const &> VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, attachmentCount, pAttachments . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 166201–166204

```
166203 Возвращает std::tie( sType, pNext, attachmentCount, pAttachments )
```

<a id="sym-1975985"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166208 · prototype

```
auto VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator <=>(RenderPassAttachmentBeginInfo const &) const
```

Явное объявление · строки 166208–166208

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1975986"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166210 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator ==(RenderPassAttachmentBeginInfo const & rhs) const
```

AST · строки 166210–166217

```
166212 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
166213   Возвращает this->reflect() == rhs.reflect()
166214   Ветка препроцессора — # else
166215     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( attachmentCount == rhs.attachmentCount ) && ( pAttachments == rhs.pAttachments )
```

<a id="sym-1975987"></a>

## VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166219 · function

```
bool VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo::operator !=(RenderPassAttachmentBeginInfo const & rhs) const
```

AST · строки 166219–166222

```
166221 Возвращает !operator==( rhs )
```

<a id="sym-1975988"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::RenderPassBeginInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166257 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::RenderPassBeginInfo(RenderPass renderPass_={},Framebuffer framebuffer_={},Rect2D renderArea_={},uint32_t clearValueCount_={},const ClearValue * pClearValues_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 166257–166270

```
166269 Пустое тело функции.
```

<a id="sym-1975989"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::RenderPassBeginInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166272 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::RenderPassBeginInfo(RenderPassBeginInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975990"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::RenderPassBeginInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166274 · function

```
VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::RenderPassBeginInfo(VkRenderPassBeginInfo const & rhs)
```

AST · строки 166274–166276

```
166274 Инициализирует — : RenderPassBeginInfo( *reinterpret_cast<RenderPassBeginInfo const *>( &rhs ) )
166275 Пустое тело функции.
```

<a id="sym-1975991"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::RenderPassBeginInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166279 · function

```
VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::RenderPassBeginInfo(RenderPass renderPass_,Framebuffer framebuffer_,Rect2D renderArea_,ArrayProxyNoTemporaries<const ClearValue> const & clearValues_,const void * pNext_=nullptr)
```

AST · строки 166279–166291

```
166284 Инициализирует — : pNext( pNext_ ) , renderPass( renderPass_ ) , framebuffer( framebuffer_ ) , renderArea( renderArea_ ) , clearValueCount( static_cast<uint32_t>( clearValues_.size() ) ) , pClearValues( clearValues_.data() )
166290 Пустое тело функции.
```

<a id="sym-1975992"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166294 · prototype

```
RenderPassBeginInfo & VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator =(RenderPassBeginInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1975993"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166297 · function

```
RenderPassBeginInfo & VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::operator =(VkRenderPassBeginInfo const & rhs)
```

Границы Ctags · строки 166297–166301

```
166299 Записывает в *this значение *reinterpret_cast<RenderPassBeginInfo const *>( &rhs )
166300 Возвращает *this
```

<a id="sym-1975994"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166304 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassBeginInfo & VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 166304–166308

```
166306 Записывает в pNext значение pNext_
166307 Возвращает *this
```

<a id="sym-1975995"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166310 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassBeginInfo && VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 166310–166314

```
166312 Записывает в pNext значение pNext_
166313 Возвращает std::move( *this )
```

<a id="sym-1975996"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166316 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassBeginInfo & VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setRenderPass(RenderPass renderPass_)
```

Границы Ctags · строки 166316–166320

```
166318 Записывает в renderPass значение renderPass_
166319 Возвращает *this
```

<a id="sym-1975997"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166322 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassBeginInfo && VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setRenderPass(RenderPass renderPass_)
```

Границы Ctags · строки 166322–166326

```
166324 Записывает в renderPass значение renderPass_
166325 Возвращает std::move( *this )
```

<a id="sym-1975998"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setFramebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166328 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassBeginInfo & VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setFramebuffer(Framebuffer framebuffer_)
```

Границы Ctags · строки 166328–166332

```
166330 Записывает в framebuffer значение framebuffer_
166331 Возвращает *this
```

<a id="sym-1975999"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setFramebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166334 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassBeginInfo && VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setFramebuffer(Framebuffer framebuffer_)
```

Границы Ctags · строки 166334–166338

```
166336 Записывает в framebuffer значение framebuffer_
166337 Возвращает std::move( *this )
```

<a id="sym-1976000"></a>

## VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setRenderArea

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 166340 · function

```
VULKAN_HPP_CONSTEXPR_14 RenderPassBeginInfo & VULKAN_HPP_NAMESPACE::RenderPassBeginInfo::setRenderArea(Rect2D const & renderArea_)
```

Границы Ctags · строки 166340–166344

```
166342 Записывает в renderArea значение renderArea_
166343 Возвращает *this
```

