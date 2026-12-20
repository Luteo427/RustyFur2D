# Записи 1967001–1968000

[По модулям](README.md) · [Предыдущий том](symbols-1967.md) · [Следующий том](symbols-1969.md)

<a id="sym-1967001"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93733 · prototype

```
PerformanceQuerySubmitInfoKHR & VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator =(PerformanceQuerySubmitInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967002"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93736 · function

```
PerformanceQuerySubmitInfoKHR & VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator =(VkPerformanceQuerySubmitInfoKHR const & rhs)
```

Границы Ctags · строки 93736–93740

```
93738 Записывает в *this значение *reinterpret_cast<PerformanceQuerySubmitInfoKHR const *>( &rhs )
93739 Возвращает *this
```

<a id="sym-1967003"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93743 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceQuerySubmitInfoKHR & VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 93743–93747

```
93745 Записывает в pNext значение pNext_
93746 Возвращает *this
```

<a id="sym-1967004"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93749 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceQuerySubmitInfoKHR && VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 93749–93753

```
93751 Записывает в pNext значение pNext_
93752 Возвращает std::move( *this )
```

<a id="sym-1967005"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::setCounterPassIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93755 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceQuerySubmitInfoKHR & VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::setCounterPassIndex(uint32_t counterPassIndex_)
```

Границы Ctags · строки 93755–93759

```
93757 Записывает в counterPassIndex значение counterPassIndex_
93758 Возвращает *this
```

<a id="sym-1967006"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::setCounterPassIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93761 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceQuerySubmitInfoKHR && VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::setCounterPassIndex(uint32_t counterPassIndex_)
```

Границы Ctags · строки 93761–93765

```
93763 Записывает в counterPassIndex значение counterPassIndex_
93764 Возвращает std::move( *this )
```

<a id="sym-1967007"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator VkPerformanceQuerySubmitInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93768 · function

```
VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator VkPerformanceQuerySubmitInfoKHR const&() const
```

Границы Ctags · строки 93768–93771

```
93770 Возвращает *reinterpret_cast<const VkPerformanceQuerySubmitInfoKHR *>( this )
```

<a id="sym-1967008"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator VkPerformanceQuerySubmitInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93773 · function

```
VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator VkPerformanceQuerySubmitInfoKHR&()
```

Границы Ctags · строки 93773–93776

```
93775 Возвращает *reinterpret_cast<VkPerformanceQuerySubmitInfoKHR *>( this )
```

<a id="sym-1967009"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator VkPerformanceQuerySubmitInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93778 · function

```
VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator VkPerformanceQuerySubmitInfoKHR const*() const
```

Границы Ctags · строки 93778–93781

```
93780 Возвращает reinterpret_cast<const VkPerformanceQuerySubmitInfoKHR *>( this )
```

<a id="sym-1967010"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator VkPerformanceQuerySubmitInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93783 · function

```
VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator VkPerformanceQuerySubmitInfoKHR*()
```

Границы Ctags · строки 93783–93786

```
93785 Возвращает reinterpret_cast<VkPerformanceQuerySubmitInfoKHR *>( this )
```

<a id="sym-1967011"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93789 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, counterPassIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93789–93792

```
93791 Возвращает std::tie( sType, pNext, counterPassIndex )
```

<a id="sym-1967012"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93796 · prototype

```
auto VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator <=>(PerformanceQuerySubmitInfoKHR const &) const
```

Явное объявление · строки 93796–93796

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967013"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93798 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator ==(PerformanceQuerySubmitInfoKHR const & rhs) const
```

AST · строки 93798–93805

```
93800 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
93801   Возвращает this->reflect() == rhs.reflect()
93802   Ветка препроцессора — # else
93803     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( counterPassIndex == rhs.counterPassIndex )
```

<a id="sym-1967014"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93807 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::operator !=(PerformanceQuerySubmitInfoKHR const & rhs) const
```

AST · строки 93807–93810

```
93809 Возвращает !operator==( rhs )
```

<a id="sym-1967015"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::PerformanceStreamMarkerInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93843 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::PerformanceStreamMarkerInfoINTEL(uint32_t marker_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 93843–93847

```
93846 Пустое тело функции.
```

<a id="sym-1967016"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::PerformanceStreamMarkerInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93849 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::PerformanceStreamMarkerInfoINTEL(PerformanceStreamMarkerInfoINTEL const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967017"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::PerformanceStreamMarkerInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93851 · function

```
VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::PerformanceStreamMarkerInfoINTEL(VkPerformanceStreamMarkerInfoINTEL const & rhs)
```

AST · строки 93851–93854

```
93852 Инициализирует — : PerformanceStreamMarkerInfoINTEL( *reinterpret_cast<PerformanceStreamMarkerInfoINTEL const *>( &rhs ) )
93853 Пустое тело функции.
```

<a id="sym-1967018"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93856 · prototype

```
PerformanceStreamMarkerInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator =(PerformanceStreamMarkerInfoINTEL const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967019"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93859 · function

```
PerformanceStreamMarkerInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator =(VkPerformanceStreamMarkerInfoINTEL const & rhs)
```

Границы Ctags · строки 93859–93863

```
93861 Записывает в *this значение *reinterpret_cast<PerformanceStreamMarkerInfoINTEL const *>( &rhs )
93862 Возвращает *this
```

<a id="sym-1967020"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93866 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceStreamMarkerInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::setPNext(const void * pNext_)
```

Границы Ctags · строки 93866–93870

```
93868 Записывает в pNext значение pNext_
93869 Возвращает *this
```

<a id="sym-1967021"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93872 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceStreamMarkerInfoINTEL && VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::setPNext(const void * pNext_)
```

Границы Ctags · строки 93872–93876

```
93874 Записывает в pNext значение pNext_
93875 Возвращает std::move( *this )
```

<a id="sym-1967022"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::setMarker

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93878 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceStreamMarkerInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::setMarker(uint32_t marker_)
```

Границы Ctags · строки 93878–93882

```
93880 Записывает в marker значение marker_
93881 Возвращает *this
```

<a id="sym-1967023"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::setMarker

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93884 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceStreamMarkerInfoINTEL && VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::setMarker(uint32_t marker_)
```

Границы Ctags · строки 93884–93888

```
93886 Записывает в marker значение marker_
93887 Возвращает std::move( *this )
```

<a id="sym-1967024"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator VkPerformanceStreamMarkerInfoINTEL const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93891 · function

```
VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator VkPerformanceStreamMarkerInfoINTEL const&() const
```

Границы Ctags · строки 93891–93894

```
93893 Возвращает *reinterpret_cast<const VkPerformanceStreamMarkerInfoINTEL *>( this )
```

<a id="sym-1967025"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator VkPerformanceStreamMarkerInfoINTEL&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93896 · function

```
VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator VkPerformanceStreamMarkerInfoINTEL&()
```

Границы Ctags · строки 93896–93899

```
93898 Возвращает *reinterpret_cast<VkPerformanceStreamMarkerInfoINTEL *>( this )
```

<a id="sym-1967026"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator VkPerformanceStreamMarkerInfoINTEL const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93901 · function

```
VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator VkPerformanceStreamMarkerInfoINTEL const*() const
```

Границы Ctags · строки 93901–93904

```
93903 Возвращает reinterpret_cast<const VkPerformanceStreamMarkerInfoINTEL *>( this )
```

<a id="sym-1967027"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator VkPerformanceStreamMarkerInfoINTEL*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93906 · function

```
VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator VkPerformanceStreamMarkerInfoINTEL*()
```

Границы Ctags · строки 93906–93909

```
93908 Возвращает reinterpret_cast<VkPerformanceStreamMarkerInfoINTEL *>( this )
```

<a id="sym-1967028"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93912 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, marker . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93912–93915

```
93914 Возвращает std::tie( sType, pNext, marker )
```

<a id="sym-1967029"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93919 · prototype

```
auto VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator <=>(PerformanceStreamMarkerInfoINTEL const &) const
```

Явное объявление · строки 93919–93919

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967030"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93921 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator ==(PerformanceStreamMarkerInfoINTEL const & rhs) const
```

AST · строки 93921–93928

```
93923 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
93924   Возвращает this->reflect() == rhs.reflect()
93925   Ветка препроцессора — # else
93926     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( marker == rhs.marker )
```

<a id="sym-1967031"></a>

## VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93930 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL::operator !=(PerformanceStreamMarkerInfoINTEL const & rhs) const
```

AST · строки 93930–93933

```
93932 Возвращает !operator==( rhs )
```

<a id="sym-1967032"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::PerformanceValueDataINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93961 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::PerformanceValueDataINTEL(uint32_t value32_={} )
```

Границы Ctags · строки 93961–93961

```
93961 Пустое тело функции.
```

<a id="sym-1967033"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::PerformanceValueDataINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93963 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::PerformanceValueDataINTEL(uint64_t value64_)
```

Границы Ctags · строки 93963–93963

```
93963 Пустое тело функции.
```

<a id="sym-1967034"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::PerformanceValueDataINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93965 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::PerformanceValueDataINTEL(float valueFloat_)
```

Границы Ctags · строки 93965–93965

```
93965 Пустое тело функции.
```

<a id="sym-1967035"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::PerformanceValueDataINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93967 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::PerformanceValueDataINTEL(const char * valueString_)
```

Границы Ctags · строки 93967–93967

```
93967 Пустое тело функции.
```

<a id="sym-1967036"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValue32

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93971 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceValueDataINTEL & VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValue32(uint32_t value32_)
```

Границы Ctags · строки 93971–93975

```
93973 Записывает в value32 значение value32_
93974 Возвращает *this
```

<a id="sym-1967037"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValue32

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93977 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceValueDataINTEL && VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValue32(uint32_t value32_)
```

Границы Ctags · строки 93977–93981

```
93979 Записывает в value32 значение value32_
93980 Возвращает std::move( *this )
```

<a id="sym-1967038"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValue64

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93983 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceValueDataINTEL & VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValue64(uint64_t value64_)
```

Границы Ctags · строки 93983–93987

```
93985 Записывает в value64 значение value64_
93986 Возвращает *this
```

<a id="sym-1967039"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValue64

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93989 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceValueDataINTEL && VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValue64(uint64_t value64_)
```

Границы Ctags · строки 93989–93993

```
93991 Записывает в value64 значение value64_
93992 Возвращает std::move( *this )
```

<a id="sym-1967040"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValueFloat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93995 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceValueDataINTEL & VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValueFloat(float valueFloat_)
```

Границы Ctags · строки 93995–93999

```
93997 Записывает в valueFloat значение valueFloat_
93998 Возвращает *this
```

<a id="sym-1967041"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValueFloat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94001 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceValueDataINTEL && VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValueFloat(float valueFloat_)
```

Границы Ctags · строки 94001–94005

```
94003 Записывает в valueFloat значение valueFloat_
94004 Возвращает std::move( *this )
```

<a id="sym-1967042"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValueBool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94007 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceValueDataINTEL & VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValueBool(Bool32 valueBool_)
```

Границы Ctags · строки 94007–94011

```
94009 Записывает в valueBool значение valueBool_
94010 Возвращает *this
```

<a id="sym-1967043"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValueBool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94013 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceValueDataINTEL && VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValueBool(Bool32 valueBool_)
```

Границы Ctags · строки 94013–94017

```
94015 Записывает в valueBool значение valueBool_
94016 Возвращает std::move( *this )
```

<a id="sym-1967044"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValueString

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94019 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceValueDataINTEL & VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValueString(const char * valueString_)
```

Границы Ctags · строки 94019–94023

```
94021 Записывает в valueString значение valueString_
94022 Возвращает *this
```

<a id="sym-1967045"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValueString

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94025 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceValueDataINTEL && VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::setValueString(const char * valueString_)
```

Границы Ctags · строки 94025–94029

```
94027 Записывает в valueString значение valueString_
94028 Возвращает std::move( *this )
```

<a id="sym-1967046"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::operator VkPerformanceValueDataINTEL const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94032 · function

```
VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::operator VkPerformanceValueDataINTEL const&() const
```

Границы Ctags · строки 94032–94035

```
94034 Возвращает *reinterpret_cast<const VkPerformanceValueDataINTEL *>( this )
```

<a id="sym-1967047"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::operator VkPerformanceValueDataINTEL&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94037 · function

```
VULKAN_HPP_NAMESPACE::PerformanceValueDataINTEL::operator VkPerformanceValueDataINTEL&()
```

Границы Ctags · строки 94037–94040

```
94039 Возвращает *reinterpret_cast<VkPerformanceValueDataINTEL *>( this )
```

<a id="sym-1967048"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::PerformanceValueINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94071 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::PerformanceValueINTEL(PerformanceValueTypeINTEL type_=PerformanceValueTypeINTEL::eUint32,PerformanceValueDataINTEL data_={} )
```

Границы Ctags · строки 94071–94076

```
94075 Пустое тело функции.
```

<a id="sym-1967049"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::PerformanceValueINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94078 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::PerformanceValueINTEL(PerformanceValueINTEL const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967050"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::PerformanceValueINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94080 · function

```
VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::PerformanceValueINTEL(VkPerformanceValueINTEL const & rhs)
```

AST · строки 94080–94083

```
94081 Инициализирует — : PerformanceValueINTEL( *reinterpret_cast<PerformanceValueINTEL const *>( &rhs ) )
94082 Пустое тело функции.
```

<a id="sym-1967051"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94085 · prototype

```
PerformanceValueINTEL & VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::operator =(PerformanceValueINTEL const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967052"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94088 · function

```
PerformanceValueINTEL & VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::operator =(VkPerformanceValueINTEL const & rhs)
```

Границы Ctags · строки 94088–94092

```
94090 Записывает в *this значение *reinterpret_cast<PerformanceValueINTEL const *>( &rhs )
94091 Возвращает *this
```

<a id="sym-1967053"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::operator VkPerformanceValueINTEL const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94094 · function

```
VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::operator VkPerformanceValueINTEL const&() const
```

Границы Ctags · строки 94094–94097

```
94096 Возвращает *reinterpret_cast<const VkPerformanceValueINTEL *>( this )
```

<a id="sym-1967054"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::operator VkPerformanceValueINTEL&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94099 · function

```
VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::operator VkPerformanceValueINTEL&()
```

Границы Ctags · строки 94099–94102

```
94101 Возвращает *reinterpret_cast<VkPerformanceValueINTEL *>( this )
```

<a id="sym-1967055"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::operator VkPerformanceValueINTEL const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94104 · function

```
VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::operator VkPerformanceValueINTEL const*() const
```

Границы Ctags · строки 94104–94107

```
94106 Возвращает reinterpret_cast<const VkPerformanceValueINTEL *>( this )
```

<a id="sym-1967056"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::operator VkPerformanceValueINTEL*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94109 · function

```
VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::operator VkPerformanceValueINTEL*()
```

Границы Ctags · строки 94109–94112

```
94111 Возвращает reinterpret_cast<VkPerformanceValueINTEL *>( this )
```

<a id="sym-1967057"></a>

## VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94115 · function

```
std::tuple<PerformanceValueTypeINTEL const &,PerformanceValueDataINTEL const &> VULKAN_HPP_NAMESPACE::PerformanceValueINTEL::reflect() const
```

Возвращает результат std::tie с аргументами  type, data . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94115–94118

```
94117 Возвращает std::tie( type, data )
```

<a id="sym-1967058"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::PhysicalDevice16BitStorageFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94144 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::PhysicalDevice16BitStorageFeatures(Bool32 storageBuffer16BitAccess_={},Bool32 uniformAndStorageBuffer16BitAccess_={},Bool32 storagePushConstant16_={},Bool32 storageInputOutput16_={},void * pNext_=nullptr)
```

Границы Ctags · строки 94144–94155

```
94154 Пустое тело функции.
```

<a id="sym-1967059"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::PhysicalDevice16BitStorageFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94157 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::PhysicalDevice16BitStorageFeatures(PhysicalDevice16BitStorageFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967060"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::PhysicalDevice16BitStorageFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94159 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::PhysicalDevice16BitStorageFeatures(VkPhysicalDevice16BitStorageFeatures const & rhs)
```

AST · строки 94159–94162

```
94160 Инициализирует — : PhysicalDevice16BitStorageFeatures( *reinterpret_cast<PhysicalDevice16BitStorageFeatures const *>( &rhs ) )
94161 Пустое тело функции.
```

<a id="sym-1967061"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94164 · prototype

```
PhysicalDevice16BitStorageFeatures & VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator =(PhysicalDevice16BitStorageFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967062"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94167 · function

```
PhysicalDevice16BitStorageFeatures & VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator =(VkPhysicalDevice16BitStorageFeatures const & rhs)
```

Границы Ctags · строки 94167–94171

```
94169 Записывает в *this значение *reinterpret_cast<PhysicalDevice16BitStorageFeatures const *>( &rhs )
94170 Возвращает *this
```

<a id="sym-1967063"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94174 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice16BitStorageFeatures & VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 94174–94178

```
94176 Записывает в pNext значение pNext_
94177 Возвращает *this
```

<a id="sym-1967064"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94180 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice16BitStorageFeatures && VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 94180–94184

```
94182 Записывает в pNext значение pNext_
94183 Возвращает std::move( *this )
```

<a id="sym-1967065"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setStorageBuffer16BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94186 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice16BitStorageFeatures & VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setStorageBuffer16BitAccess(Bool32 storageBuffer16BitAccess_)
```

Границы Ctags · строки 94186–94190

```
94188 Записывает в storageBuffer16BitAccess значение storageBuffer16BitAccess_
94189 Возвращает *this
```

<a id="sym-1967066"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setStorageBuffer16BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94192 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice16BitStorageFeatures && VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setStorageBuffer16BitAccess(Bool32 storageBuffer16BitAccess_)
```

Границы Ctags · строки 94192–94196

```
94194 Записывает в storageBuffer16BitAccess значение storageBuffer16BitAccess_
94195 Возвращает std::move( *this )
```

<a id="sym-1967067"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setUniformAndStorageBuffer16BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94198 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice16BitStorageFeatures & VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setUniformAndStorageBuffer16BitAccess(Bool32 uniformAndStorageBuffer16BitAccess_)
```

Границы Ctags · строки 94198–94203

```
94201 Записывает в uniformAndStorageBuffer16BitAccess значение uniformAndStorageBuffer16BitAccess_
94202 Возвращает *this
```

<a id="sym-1967068"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setUniformAndStorageBuffer16BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94205 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice16BitStorageFeatures && VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setUniformAndStorageBuffer16BitAccess(Bool32 uniformAndStorageBuffer16BitAccess_)
```

Границы Ctags · строки 94205–94210

```
94208 Записывает в uniformAndStorageBuffer16BitAccess значение uniformAndStorageBuffer16BitAccess_
94209 Возвращает std::move( *this )
```

<a id="sym-1967069"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setStoragePushConstant16

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94212 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice16BitStorageFeatures & VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setStoragePushConstant16(Bool32 storagePushConstant16_)
```

Границы Ctags · строки 94212–94216

```
94214 Записывает в storagePushConstant16 значение storagePushConstant16_
94215 Возвращает *this
```

<a id="sym-1967070"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setStoragePushConstant16

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94218 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice16BitStorageFeatures && VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setStoragePushConstant16(Bool32 storagePushConstant16_)
```

Границы Ctags · строки 94218–94222

```
94220 Записывает в storagePushConstant16 значение storagePushConstant16_
94221 Возвращает std::move( *this )
```

<a id="sym-1967071"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setStorageInputOutput16

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94224 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice16BitStorageFeatures & VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setStorageInputOutput16(Bool32 storageInputOutput16_)
```

Границы Ctags · строки 94224–94228

```
94226 Записывает в storageInputOutput16 значение storageInputOutput16_
94227 Возвращает *this
```

<a id="sym-1967072"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setStorageInputOutput16

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94230 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice16BitStorageFeatures && VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::setStorageInputOutput16(Bool32 storageInputOutput16_)
```

Границы Ctags · строки 94230–94234

```
94232 Записывает в storageInputOutput16 значение storageInputOutput16_
94233 Возвращает std::move( *this )
```

<a id="sym-1967073"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator VkPhysicalDevice16BitStorageFeatures const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94237 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator VkPhysicalDevice16BitStorageFeatures const&() const
```

Границы Ctags · строки 94237–94240

```
94239 Возвращает *reinterpret_cast<const VkPhysicalDevice16BitStorageFeatures *>( this )
```

<a id="sym-1967074"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator VkPhysicalDevice16BitStorageFeatures&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94242 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator VkPhysicalDevice16BitStorageFeatures&()
```

Границы Ctags · строки 94242–94245

```
94244 Возвращает *reinterpret_cast<VkPhysicalDevice16BitStorageFeatures *>( this )
```

<a id="sym-1967075"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator VkPhysicalDevice16BitStorageFeatures const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94247 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator VkPhysicalDevice16BitStorageFeatures const*() const
```

Границы Ctags · строки 94247–94250

```
94249 Возвращает reinterpret_cast<const VkPhysicalDevice16BitStorageFeatures *>( this )
```

<a id="sym-1967076"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator VkPhysicalDevice16BitStorageFeatures*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94252 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator VkPhysicalDevice16BitStorageFeatures*()
```

Границы Ctags · строки 94252–94255

```
94254 Возвращает reinterpret_cast<VkPhysicalDevice16BitStorageFeatures *>( this )
```

<a id="sym-1967077"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94258 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, storageBuffer16BitAccess, uniformAndStorageBuffer16BitAccess, storagePushConstant16, storageInputOutput16 . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94258–94261

```
94260 Возвращает std::tie( sType, pNext, storageBuffer16BitAccess, uniformAndStorageBuffer16BitAccess, storagePushConstant16, storageInputOutput16 )
```

<a id="sym-1967078"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94265 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator <=>(PhysicalDevice16BitStorageFeatures const &) const
```

Явное объявление · строки 94265–94265

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967079"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94267 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator ==(PhysicalDevice16BitStorageFeatures const & rhs) const
```

AST · строки 94267–94276

```
94269 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
94270   Возвращает this->reflect() == rhs.reflect()
94271   Ветка препроцессора — # else
94272     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( storageBuffer16BitAccess == rhs.storageBuffer16BitAccess ) && ( uniformAndStorageBuffer16BitAccess == rhs.uniformAndStorageBuffer16BitAccess ) && ( storagePushConstant16 == rhs.storagePushConstant16 ) && ( storageInputOutput16 == rhs.storageInputOutput16 )
```

<a id="sym-1967080"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94278 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures::operator !=(PhysicalDevice16BitStorageFeatures const & rhs) const
```

AST · строки 94278–94281

```
94280 Возвращает !operator==( rhs )
```

<a id="sym-1967081"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::PhysicalDevice4444FormatsFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94320 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::PhysicalDevice4444FormatsFeaturesEXT(Bool32 formatA4R4G4B4_={},Bool32 formatA4B4G4R4_={},void * pNext_=nullptr)
```

AST · строки 94320–94325

```
94321 Инициализирует — : pNext{ pNext_ } , formatA4R4G4B4{ formatA4R4G4B4_ } , formatA4B4G4R4{ formatA4B4G4R4_ }
94324 Пустое тело функции.
```

<a id="sym-1967082"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::PhysicalDevice4444FormatsFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94327 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::PhysicalDevice4444FormatsFeaturesEXT(PhysicalDevice4444FormatsFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967083"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::PhysicalDevice4444FormatsFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94329 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::PhysicalDevice4444FormatsFeaturesEXT(VkPhysicalDevice4444FormatsFeaturesEXT const & rhs)
```

AST · строки 94329–94332

```
94330 Инициализирует — : PhysicalDevice4444FormatsFeaturesEXT( *reinterpret_cast<PhysicalDevice4444FormatsFeaturesEXT const *>( &rhs ) )
94331 Пустое тело функции.
```

<a id="sym-1967084"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94334 · prototype

```
PhysicalDevice4444FormatsFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator =(PhysicalDevice4444FormatsFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967085"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94337 · function

```
PhysicalDevice4444FormatsFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator =(VkPhysicalDevice4444FormatsFeaturesEXT const & rhs)
```

Границы Ctags · строки 94337–94341

```
94339 Записывает в *this значение *reinterpret_cast<PhysicalDevice4444FormatsFeaturesEXT const *>( &rhs )
94340 Возвращает *this
```

<a id="sym-1967086"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94344 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice4444FormatsFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 94344–94348

```
94346 Записывает в pNext значение pNext_
94347 Возвращает *this
```

<a id="sym-1967087"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94350 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice4444FormatsFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 94350–94354

```
94352 Записывает в pNext значение pNext_
94353 Возвращает std::move( *this )
```

<a id="sym-1967088"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::setFormatA4R4G4B4

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94356 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice4444FormatsFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::setFormatA4R4G4B4(Bool32 formatA4R4G4B4_)
```

Границы Ctags · строки 94356–94360

```
94358 Записывает в formatA4R4G4B4 значение formatA4R4G4B4_
94359 Возвращает *this
```

<a id="sym-1967089"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::setFormatA4R4G4B4

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94362 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice4444FormatsFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::setFormatA4R4G4B4(Bool32 formatA4R4G4B4_)
```

Границы Ctags · строки 94362–94366

```
94364 Записывает в formatA4R4G4B4 значение formatA4R4G4B4_
94365 Возвращает std::move( *this )
```

<a id="sym-1967090"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::setFormatA4B4G4R4

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94368 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice4444FormatsFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::setFormatA4B4G4R4(Bool32 formatA4B4G4R4_)
```

Границы Ctags · строки 94368–94372

```
94370 Записывает в formatA4B4G4R4 значение formatA4B4G4R4_
94371 Возвращает *this
```

<a id="sym-1967091"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::setFormatA4B4G4R4

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94374 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice4444FormatsFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::setFormatA4B4G4R4(Bool32 formatA4B4G4R4_)
```

Границы Ctags · строки 94374–94378

```
94376 Записывает в formatA4B4G4R4 значение formatA4B4G4R4_
94377 Возвращает std::move( *this )
```

<a id="sym-1967092"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator VkPhysicalDevice4444FormatsFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94381 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator VkPhysicalDevice4444FormatsFeaturesEXT const&() const
```

Границы Ctags · строки 94381–94384

```
94383 Возвращает *reinterpret_cast<const VkPhysicalDevice4444FormatsFeaturesEXT *>( this )
```

<a id="sym-1967093"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator VkPhysicalDevice4444FormatsFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94386 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator VkPhysicalDevice4444FormatsFeaturesEXT&()
```

Границы Ctags · строки 94386–94389

```
94388 Возвращает *reinterpret_cast<VkPhysicalDevice4444FormatsFeaturesEXT *>( this )
```

<a id="sym-1967094"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator VkPhysicalDevice4444FormatsFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94391 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator VkPhysicalDevice4444FormatsFeaturesEXT const*() const
```

Границы Ctags · строки 94391–94394

```
94393 Возвращает reinterpret_cast<const VkPhysicalDevice4444FormatsFeaturesEXT *>( this )
```

<a id="sym-1967095"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator VkPhysicalDevice4444FormatsFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94396 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator VkPhysicalDevice4444FormatsFeaturesEXT*()
```

Границы Ctags · строки 94396–94399

```
94398 Возвращает reinterpret_cast<VkPhysicalDevice4444FormatsFeaturesEXT *>( this )
```

<a id="sym-1967096"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94402 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, formatA4R4G4B4, formatA4B4G4R4 . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94402–94405

```
94404 Возвращает std::tie( sType, pNext, formatA4R4G4B4, formatA4B4G4R4 )
```

<a id="sym-1967097"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94409 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator <=>(PhysicalDevice4444FormatsFeaturesEXT const &) const
```

Явное объявление · строки 94409–94409

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967098"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94411 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator ==(PhysicalDevice4444FormatsFeaturesEXT const & rhs) const
```

AST · строки 94411–94418

```
94413 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
94414   Возвращает this->reflect() == rhs.reflect()
94415   Ветка препроцессора — # else
94416     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( formatA4R4G4B4 == rhs.formatA4R4G4B4 ) && ( formatA4B4G4R4 == rhs.formatA4B4G4R4 )
```

<a id="sym-1967099"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94420 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT::operator !=(PhysicalDevice4444FormatsFeaturesEXT const & rhs) const
```

AST · строки 94420–94423

```
94422 Возвращает !operator==( rhs )
```

<a id="sym-1967100"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::PhysicalDevice8BitStorageFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94457 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::PhysicalDevice8BitStorageFeatures(Bool32 storageBuffer8BitAccess_={},Bool32 uniformAndStorageBuffer8BitAccess_={},Bool32 storagePushConstant8_={},void * pNext_=nullptr)
```

Границы Ctags · строки 94457–94466

```
94465 Пустое тело функции.
```

<a id="sym-1967101"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::PhysicalDevice8BitStorageFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94468 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::PhysicalDevice8BitStorageFeatures(PhysicalDevice8BitStorageFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967102"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::PhysicalDevice8BitStorageFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94470 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::PhysicalDevice8BitStorageFeatures(VkPhysicalDevice8BitStorageFeatures const & rhs)
```

AST · строки 94470–94473

```
94471 Инициализирует — : PhysicalDevice8BitStorageFeatures( *reinterpret_cast<PhysicalDevice8BitStorageFeatures const *>( &rhs ) )
94472 Пустое тело функции.
```

<a id="sym-1967103"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94475 · prototype

```
PhysicalDevice8BitStorageFeatures & VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator =(PhysicalDevice8BitStorageFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967104"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94478 · function

```
PhysicalDevice8BitStorageFeatures & VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator =(VkPhysicalDevice8BitStorageFeatures const & rhs)
```

Границы Ctags · строки 94478–94482

```
94480 Записывает в *this значение *reinterpret_cast<PhysicalDevice8BitStorageFeatures const *>( &rhs )
94481 Возвращает *this
```

<a id="sym-1967105"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94485 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice8BitStorageFeatures & VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 94485–94489

```
94487 Записывает в pNext значение pNext_
94488 Возвращает *this
```

<a id="sym-1967106"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94491 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice8BitStorageFeatures && VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 94491–94495

```
94493 Записывает в pNext значение pNext_
94494 Возвращает std::move( *this )
```

<a id="sym-1967107"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::setStorageBuffer8BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94497 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice8BitStorageFeatures & VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::setStorageBuffer8BitAccess(Bool32 storageBuffer8BitAccess_)
```

Границы Ctags · строки 94497–94501

```
94499 Записывает в storageBuffer8BitAccess значение storageBuffer8BitAccess_
94500 Возвращает *this
```

<a id="sym-1967108"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::setStorageBuffer8BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94503 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice8BitStorageFeatures && VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::setStorageBuffer8BitAccess(Bool32 storageBuffer8BitAccess_)
```

Границы Ctags · строки 94503–94507

```
94505 Записывает в storageBuffer8BitAccess значение storageBuffer8BitAccess_
94506 Возвращает std::move( *this )
```

<a id="sym-1967109"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::setUniformAndStorageBuffer8BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94509 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice8BitStorageFeatures & VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::setUniformAndStorageBuffer8BitAccess(Bool32 uniformAndStorageBuffer8BitAccess_)
```

Границы Ctags · строки 94509–94514

```
94512 Записывает в uniformAndStorageBuffer8BitAccess значение uniformAndStorageBuffer8BitAccess_
94513 Возвращает *this
```

<a id="sym-1967110"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::setUniformAndStorageBuffer8BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94516 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice8BitStorageFeatures && VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::setUniformAndStorageBuffer8BitAccess(Bool32 uniformAndStorageBuffer8BitAccess_)
```

Границы Ctags · строки 94516–94521

```
94519 Записывает в uniformAndStorageBuffer8BitAccess значение uniformAndStorageBuffer8BitAccess_
94520 Возвращает std::move( *this )
```

<a id="sym-1967111"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::setStoragePushConstant8

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94523 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice8BitStorageFeatures & VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::setStoragePushConstant8(Bool32 storagePushConstant8_)
```

Границы Ctags · строки 94523–94527

```
94525 Записывает в storagePushConstant8 значение storagePushConstant8_
94526 Возвращает *this
```

<a id="sym-1967112"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::setStoragePushConstant8

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94529 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDevice8BitStorageFeatures && VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::setStoragePushConstant8(Bool32 storagePushConstant8_)
```

Границы Ctags · строки 94529–94533

```
94531 Записывает в storagePushConstant8 значение storagePushConstant8_
94532 Возвращает std::move( *this )
```

<a id="sym-1967113"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator VkPhysicalDevice8BitStorageFeatures const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94536 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator VkPhysicalDevice8BitStorageFeatures const&() const
```

Границы Ctags · строки 94536–94539

```
94538 Возвращает *reinterpret_cast<const VkPhysicalDevice8BitStorageFeatures *>( this )
```

<a id="sym-1967114"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator VkPhysicalDevice8BitStorageFeatures&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94541 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator VkPhysicalDevice8BitStorageFeatures&()
```

Границы Ctags · строки 94541–94544

```
94543 Возвращает *reinterpret_cast<VkPhysicalDevice8BitStorageFeatures *>( this )
```

<a id="sym-1967115"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator VkPhysicalDevice8BitStorageFeatures const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94546 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator VkPhysicalDevice8BitStorageFeatures const*() const
```

Границы Ctags · строки 94546–94549

```
94548 Возвращает reinterpret_cast<const VkPhysicalDevice8BitStorageFeatures *>( this )
```

<a id="sym-1967116"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator VkPhysicalDevice8BitStorageFeatures*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94551 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator VkPhysicalDevice8BitStorageFeatures*()
```

Границы Ctags · строки 94551–94554

```
94553 Возвращает reinterpret_cast<VkPhysicalDevice8BitStorageFeatures *>( this )
```

<a id="sym-1967117"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94557 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, storageBuffer8BitAccess, uniformAndStorageBuffer8BitAccess, storagePushConstant8 . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94557–94560

```
94559 Возвращает std::tie( sType, pNext, storageBuffer8BitAccess, uniformAndStorageBuffer8BitAccess, storagePushConstant8 )
```

<a id="sym-1967118"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94564 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator <=>(PhysicalDevice8BitStorageFeatures const &) const
```

Явное объявление · строки 94564–94564

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967119"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94566 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator ==(PhysicalDevice8BitStorageFeatures const & rhs) const
```

AST · строки 94566–94574

```
94568 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
94569   Возвращает this->reflect() == rhs.reflect()
94570   Ветка препроцессора — # else
94571     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( storageBuffer8BitAccess == rhs.storageBuffer8BitAccess ) && ( uniformAndStorageBuffer8BitAccess == rhs.uniformAndStorageBuffer8BitAccess ) && ( storagePushConstant8 == rhs.storagePushConstant8 )
```

<a id="sym-1967120"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94576 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures::operator !=(PhysicalDevice8BitStorageFeatures const & rhs) const
```

AST · строки 94576–94579

```
94578 Возвращает !operator==( rhs )
```

<a id="sym-1967121"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::PhysicalDeviceASTCDecodeFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94616 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::PhysicalDeviceASTCDecodeFeaturesEXT(Bool32 decodeModeSharedExponent_={},void * pNext_=nullptr)
```

Границы Ctags · строки 94616–94620

```
94619 Пустое тело функции.
```

<a id="sym-1967122"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::PhysicalDeviceASTCDecodeFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94622 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::PhysicalDeviceASTCDecodeFeaturesEXT(PhysicalDeviceASTCDecodeFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967123"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::PhysicalDeviceASTCDecodeFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94624 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::PhysicalDeviceASTCDecodeFeaturesEXT(VkPhysicalDeviceASTCDecodeFeaturesEXT const & rhs)
```

AST · строки 94624–94627

```
94625 Инициализирует — : PhysicalDeviceASTCDecodeFeaturesEXT( *reinterpret_cast<PhysicalDeviceASTCDecodeFeaturesEXT const *>( &rhs ) )
94626 Пустое тело функции.
```

<a id="sym-1967124"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94629 · prototype

```
PhysicalDeviceASTCDecodeFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator =(PhysicalDeviceASTCDecodeFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967125"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94632 · function

```
PhysicalDeviceASTCDecodeFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator =(VkPhysicalDeviceASTCDecodeFeaturesEXT const & rhs)
```

Границы Ctags · строки 94632–94636

```
94634 Записывает в *this значение *reinterpret_cast<PhysicalDeviceASTCDecodeFeaturesEXT const *>( &rhs )
94635 Возвращает *this
```

<a id="sym-1967126"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94639 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceASTCDecodeFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 94639–94643

```
94641 Записывает в pNext значение pNext_
94642 Возвращает *this
```

<a id="sym-1967127"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94645 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceASTCDecodeFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 94645–94649

```
94647 Записывает в pNext значение pNext_
94648 Возвращает std::move( *this )
```

<a id="sym-1967128"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::setDecodeModeSharedExponent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94651 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceASTCDecodeFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::setDecodeModeSharedExponent(Bool32 decodeModeSharedExponent_)
```

Границы Ctags · строки 94651–94655

```
94653 Записывает в decodeModeSharedExponent значение decodeModeSharedExponent_
94654 Возвращает *this
```

<a id="sym-1967129"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::setDecodeModeSharedExponent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94657 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceASTCDecodeFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::setDecodeModeSharedExponent(Bool32 decodeModeSharedExponent_)
```

Границы Ctags · строки 94657–94661

```
94659 Записывает в decodeModeSharedExponent значение decodeModeSharedExponent_
94660 Возвращает std::move( *this )
```

<a id="sym-1967130"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator VkPhysicalDeviceASTCDecodeFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94664 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator VkPhysicalDeviceASTCDecodeFeaturesEXT const&() const
```

Границы Ctags · строки 94664–94667

```
94666 Возвращает *reinterpret_cast<const VkPhysicalDeviceASTCDecodeFeaturesEXT *>( this )
```

<a id="sym-1967131"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator VkPhysicalDeviceASTCDecodeFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94669 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator VkPhysicalDeviceASTCDecodeFeaturesEXT&()
```

Границы Ctags · строки 94669–94672

```
94671 Возвращает *reinterpret_cast<VkPhysicalDeviceASTCDecodeFeaturesEXT *>( this )
```

<a id="sym-1967132"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator VkPhysicalDeviceASTCDecodeFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94674 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator VkPhysicalDeviceASTCDecodeFeaturesEXT const*() const
```

Границы Ctags · строки 94674–94677

```
94676 Возвращает reinterpret_cast<const VkPhysicalDeviceASTCDecodeFeaturesEXT *>( this )
```

<a id="sym-1967133"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator VkPhysicalDeviceASTCDecodeFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94679 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator VkPhysicalDeviceASTCDecodeFeaturesEXT*()
```

Границы Ctags · строки 94679–94682

```
94681 Возвращает reinterpret_cast<VkPhysicalDeviceASTCDecodeFeaturesEXT *>( this )
```

<a id="sym-1967134"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94685 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, decodeModeSharedExponent . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94685–94688

```
94687 Возвращает std::tie( sType, pNext, decodeModeSharedExponent )
```

<a id="sym-1967135"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94692 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator <=>(PhysicalDeviceASTCDecodeFeaturesEXT const &) const
```

Явное объявление · строки 94692–94692

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967136"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94694 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator ==(PhysicalDeviceASTCDecodeFeaturesEXT const & rhs) const
```

AST · строки 94694–94701

```
94696 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
94697   Возвращает this->reflect() == rhs.reflect()
94698   Ветка препроцессора — # else
94699     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( decodeModeSharedExponent == rhs.decodeModeSharedExponent )
```

<a id="sym-1967137"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94703 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT::operator !=(PhysicalDeviceASTCDecodeFeaturesEXT const & rhs) const
```

AST · строки 94703–94706

```
94705 Возвращает !operator==( rhs )
```

<a id="sym-1967138"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::PhysicalDeviceAccelerationStructureFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94739 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::PhysicalDeviceAccelerationStructureFeaturesKHR(Bool32 accelerationStructure_={},Bool32 accelerationStructureCaptureReplay_={},Bool32 accelerationStructureIndirectBuild_={},Bool32 accelerationStructureHostCommands_={},Bool32 descriptorBindingAccelerationStructureUpdateAfterBind_={},void * pNext_=nullptr)
```

Границы Ctags · строки 94739–94752

```
94751 Пустое тело функции.
```

<a id="sym-1967139"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::PhysicalDeviceAccelerationStructureFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94755 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::PhysicalDeviceAccelerationStructureFeaturesKHR(PhysicalDeviceAccelerationStructureFeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967140"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::PhysicalDeviceAccelerationStructureFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94757 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::PhysicalDeviceAccelerationStructureFeaturesKHR(VkPhysicalDeviceAccelerationStructureFeaturesKHR const & rhs)
```

AST · строки 94757–94760

```
94758 Инициализирует — : PhysicalDeviceAccelerationStructureFeaturesKHR( *reinterpret_cast<PhysicalDeviceAccelerationStructureFeaturesKHR const *>( &rhs ) )
94759 Пустое тело функции.
```

<a id="sym-1967141"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94762 · prototype

```
PhysicalDeviceAccelerationStructureFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator =(PhysicalDeviceAccelerationStructureFeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967142"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94765 · function

```
PhysicalDeviceAccelerationStructureFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator =(VkPhysicalDeviceAccelerationStructureFeaturesKHR const & rhs)
```

Границы Ctags · строки 94765–94769

```
94767 Записывает в *this значение *reinterpret_cast<PhysicalDeviceAccelerationStructureFeaturesKHR const *>( &rhs )
94768 Возвращает *this
```

<a id="sym-1967143"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94772 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAccelerationStructureFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 94772–94776

```
94774 Записывает в pNext значение pNext_
94775 Возвращает *this
```

<a id="sym-1967144"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94778 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAccelerationStructureFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 94778–94782

```
94780 Записывает в pNext значение pNext_
94781 Возвращает std::move( *this )
```

<a id="sym-1967145"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94784 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAccelerationStructureFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setAccelerationStructure(Bool32 accelerationStructure_)
```

Границы Ctags · строки 94784–94788

```
94786 Записывает в accelerationStructure значение accelerationStructure_
94787 Возвращает *this
```

<a id="sym-1967146"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94790 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAccelerationStructureFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setAccelerationStructure(Bool32 accelerationStructure_)
```

Границы Ctags · строки 94790–94794

```
94792 Записывает в accelerationStructure значение accelerationStructure_
94793 Возвращает std::move( *this )
```

<a id="sym-1967147"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setAccelerationStructureCaptureReplay

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94797 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAccelerationStructureFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setAccelerationStructureCaptureReplay(Bool32 accelerationStructureCaptureReplay_)
```

AST · строки 94797–94802

```
94800 Записывает в accelerationStructureCaptureReplay значение accelerationStructureCaptureReplay_
94801 Возвращает *this
```

<a id="sym-1967148"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setAccelerationStructureCaptureReplay

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94805 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAccelerationStructureFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setAccelerationStructureCaptureReplay(Bool32 accelerationStructureCaptureReplay_)
```

AST · строки 94805–94810

```
94808 Записывает в accelerationStructureCaptureReplay значение accelerationStructureCaptureReplay_
94809 Возвращает std::move( *this )
```

<a id="sym-1967149"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setAccelerationStructureIndirectBuild

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94813 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAccelerationStructureFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setAccelerationStructureIndirectBuild(Bool32 accelerationStructureIndirectBuild_)
```

AST · строки 94813–94818

```
94816 Записывает в accelerationStructureIndirectBuild значение accelerationStructureIndirectBuild_
94817 Возвращает *this
```

<a id="sym-1967150"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setAccelerationStructureIndirectBuild

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94821 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAccelerationStructureFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setAccelerationStructureIndirectBuild(Bool32 accelerationStructureIndirectBuild_)
```

AST · строки 94821–94826

```
94824 Записывает в accelerationStructureIndirectBuild значение accelerationStructureIndirectBuild_
94825 Возвращает std::move( *this )
```

<a id="sym-1967151"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setAccelerationStructureHostCommands

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94828 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAccelerationStructureFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setAccelerationStructureHostCommands(Bool32 accelerationStructureHostCommands_)
```

Границы Ctags · строки 94828–94833

```
94831 Записывает в accelerationStructureHostCommands значение accelerationStructureHostCommands_
94832 Возвращает *this
```

<a id="sym-1967152"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setAccelerationStructureHostCommands

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94836 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAccelerationStructureFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setAccelerationStructureHostCommands(Bool32 accelerationStructureHostCommands_)
```

AST · строки 94836–94841

```
94839 Записывает в accelerationStructureHostCommands значение accelerationStructureHostCommands_
94840 Возвращает std::move( *this )
```

<a id="sym-1967153"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setDescriptorBindingAccelerationStructureUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94844 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAccelerationStructureFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setDescriptorBindingAccelerationStructureUpdateAfterBind(Bool32 descriptorBindingAccelerationStructureUpdateAfterBind_)
```

AST · строки 94844–94849

```
94847 Записывает в descriptorBindingAccelerationStructureUpdateAfterBind значение descriptorBindingAccelerationStructureUpdateAfterBind_
94848 Возвращает *this
```

<a id="sym-1967154"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setDescriptorBindingAccelerationStructureUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94852 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAccelerationStructureFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::setDescriptorBindingAccelerationStructureUpdateAfterBind(Bool32 descriptorBindingAccelerationStructureUpdateAfterBind_)
```

AST · строки 94852–94857

```
94855 Записывает в descriptorBindingAccelerationStructureUpdateAfterBind значение descriptorBindingAccelerationStructureUpdateAfterBind_
94856 Возвращает std::move( *this )
```

<a id="sym-1967155"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator VkPhysicalDeviceAccelerationStructureFeaturesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94860 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator VkPhysicalDeviceAccelerationStructureFeaturesKHR const&() const
```

Границы Ctags · строки 94860–94863

```
94862 Возвращает *reinterpret_cast<const VkPhysicalDeviceAccelerationStructureFeaturesKHR *>( this )
```

<a id="sym-1967156"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator VkPhysicalDeviceAccelerationStructureFeaturesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94865 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator VkPhysicalDeviceAccelerationStructureFeaturesKHR&()
```

Границы Ctags · строки 94865–94868

```
94867 Возвращает *reinterpret_cast<VkPhysicalDeviceAccelerationStructureFeaturesKHR *>( this )
```

<a id="sym-1967157"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator VkPhysicalDeviceAccelerationStructureFeaturesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94870 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator VkPhysicalDeviceAccelerationStructureFeaturesKHR const*() const
```

Границы Ctags · строки 94870–94873

```
94872 Возвращает reinterpret_cast<const VkPhysicalDeviceAccelerationStructureFeaturesKHR *>( this )
```

<a id="sym-1967158"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator VkPhysicalDeviceAccelerationStructureFeaturesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94875 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator VkPhysicalDeviceAccelerationStructureFeaturesKHR*()
```

Границы Ctags · строки 94875–94878

```
94877 Возвращает reinterpret_cast<VkPhysicalDeviceAccelerationStructureFeaturesKHR *>( this )
```

<a id="sym-1967159"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94882 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, accelerationStructure, accelerationStructureCaptureReplay, accelerationStructureIndirectBuild, accelerationStructureHostCommands, descriptorBindingAccelerationStructureUpdateAfterBind . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94882–94891

```
94884 Возвращает std::tie( sType, pNext, accelerationStructure, accelerationStructureCaptureReplay, accelerationStructureIndirectBuild, accelerationStructureHostCommands, descriptorBindingAccelerationStructureUpdateAfterBind )
```

<a id="sym-1967160"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94895 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator <=>(PhysicalDeviceAccelerationStructureFeaturesKHR const &) const
```

Явное объявление · строки 94895–94895

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967161"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94897 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator ==(PhysicalDeviceAccelerationStructureFeaturesKHR const & rhs) const
```

AST · строки 94897–94908

```
94899 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
94900   Возвращает this->reflect() == rhs.reflect()
94901   Ветка препроцессора — # else
94902     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( accelerationStructure == rhs.accelerationStructure ) && ( accelerationStructureCaptureReplay == rhs.accelerationStructureCaptureReplay ) && ( accelerationStructureIndirectBuild == rhs.accelerationStructureIndirectBuild ) && ( accelerationStructureHostCommands == rhs.accelerationStructureHostCommands ) && ( descriptorBindingAccelerationStructureUpdateAfterBind == rhs.descriptorBindingAccelerationStructureUpdateAfterBind )
```

<a id="sym-1967162"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94910 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR::operator !=(PhysicalDeviceAccelerationStructureFeaturesKHR const & rhs) const
```

AST · строки 94910–94913

```
94912 Возвращает !operator==( rhs )
```

<a id="sym-1967163"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::PhysicalDeviceAccelerationStructurePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94950 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::PhysicalDeviceAccelerationStructurePropertiesKHR(uint64_t maxGeometryCount_={},uint64_t maxInstanceCount_={},uint64_t maxPrimitiveCount_={},uint32_t maxPerStageDescriptorAccelerationStructures_={},uint32_t maxPerStageDescriptorUpdateAfterBindAccelerationStructures_={},uint32_t maxDescriptorSetAccelerationStructures_={},uint32_t maxDescriptorSetUpdateAfterBindAccelerationStructures_={},uint32_t minAccelerationStructureScratchOffsetAlignment_={},void * pNext_=nullptr)
```

Границы Ctags · строки 94950–94969

```
94968 Пустое тело функции.
```

<a id="sym-1967164"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::PhysicalDeviceAccelerationStructurePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94972 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::PhysicalDeviceAccelerationStructurePropertiesKHR(PhysicalDeviceAccelerationStructurePropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967165"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::PhysicalDeviceAccelerationStructurePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94974 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::PhysicalDeviceAccelerationStructurePropertiesKHR(VkPhysicalDeviceAccelerationStructurePropertiesKHR const & rhs)
```

AST · строки 94974–94977

```
94975 Инициализирует — : PhysicalDeviceAccelerationStructurePropertiesKHR( *reinterpret_cast<PhysicalDeviceAccelerationStructurePropertiesKHR const *>( &rhs ) )
94976 Пустое тело функции.
```

<a id="sym-1967166"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94979 · prototype

```
PhysicalDeviceAccelerationStructurePropertiesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator =(PhysicalDeviceAccelerationStructurePropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967167"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94982 · function

```
PhysicalDeviceAccelerationStructurePropertiesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator =(VkPhysicalDeviceAccelerationStructurePropertiesKHR const & rhs)
```

Границы Ctags · строки 94982–94986

```
94984 Записывает в *this значение *reinterpret_cast<PhysicalDeviceAccelerationStructurePropertiesKHR const *>( &rhs )
94985 Возвращает *this
```

<a id="sym-1967168"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator VkPhysicalDeviceAccelerationStructurePropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94988 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator VkPhysicalDeviceAccelerationStructurePropertiesKHR const&() const
```

Границы Ctags · строки 94988–94991

```
94990 Возвращает *reinterpret_cast<const VkPhysicalDeviceAccelerationStructurePropertiesKHR *>( this )
```

<a id="sym-1967169"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator VkPhysicalDeviceAccelerationStructurePropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94993 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator VkPhysicalDeviceAccelerationStructurePropertiesKHR&()
```

Границы Ctags · строки 94993–94996

```
94995 Возвращает *reinterpret_cast<VkPhysicalDeviceAccelerationStructurePropertiesKHR *>( this )
```

<a id="sym-1967170"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator VkPhysicalDeviceAccelerationStructurePropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 94998 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator VkPhysicalDeviceAccelerationStructurePropertiesKHR const*() const
```

Границы Ctags · строки 94998–95001

```
95000 Возвращает reinterpret_cast<const VkPhysicalDeviceAccelerationStructurePropertiesKHR *>( this )
```

<a id="sym-1967171"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator VkPhysicalDeviceAccelerationStructurePropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95003 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator VkPhysicalDeviceAccelerationStructurePropertiesKHR*()
```

Границы Ctags · строки 95003–95006

```
95005 Возвращает reinterpret_cast<VkPhysicalDeviceAccelerationStructurePropertiesKHR *>( this )
```

<a id="sym-1967172"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95019 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxGeometryCount, maxInstanceCount, maxPrimitiveCount, maxPerStageDescriptorAccelerationStructures, maxPerStageDescriptorUpdateAfterBindAccelerationStructures, maxDescriptorSetAccelerationStructures, maxDescriptorSetUpdateAfterBindAccelerationStructures, minAccelerationStructureScratchOffsetAlignment . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95019–95031

```
95021 Возвращает std::tie( sType, pNext, maxGeometryCount, maxInstanceCount, maxPrimitiveCount, maxPerStageDescriptorAccelerationStructures, maxPerStageDescriptorUpdateAfterBindAccelerationStructures, maxDescriptorSetAccelerationStructures, maxDescriptorSetUpdateAfterBindAccelerationStructures, minAccelerationStructureScratchOffsetAlignment )
```

<a id="sym-1967173"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95035 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator <=>(PhysicalDeviceAccelerationStructurePropertiesKHR const &) const
```

Явное объявление · строки 95035–95035

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967174"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95037 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator ==(PhysicalDeviceAccelerationStructurePropertiesKHR const & rhs) const
```

AST · строки 95037–95050

```
95039 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
95040   Возвращает this->reflect() == rhs.reflect()
95041   Ветка препроцессора — # else
95042     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( maxGeometryCount == rhs.maxGeometryCount ) && ( maxInstanceCount == rhs.maxInstanceCount ) && ( maxPrimitiveCount == rhs.maxPrimitiveCount ) && ( maxPerStageDescriptorAccelerationStructures == rhs.maxPerStageDescriptorAccelerationStructures ) && ( maxPerStageDescriptorUpdateAfterBindAccelerationStructures == rhs.maxPerStageDescriptorUpdateAfterBindAccelerationStructures ) && ( maxDescriptorSetAccelerationStructures == rhs.maxDescriptorSetAccelerationStructures ) && ( maxDescriptorSetUpdateAfterBindAccelerationStructures == rhs.maxDescriptorSetUpdateAfterBindAccelerationStructures ) && ( minAccelerationStructureScratchOffsetAlignment == rhs.minAccelerationStructureScratchOffsetAlignment )
```

<a id="sym-1967175"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95052 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR::operator !=(PhysicalDeviceAccelerationStructurePropertiesKHR const & rhs) const
```

AST · строки 95052–95055

```
95054 Возвращает !operator==( rhs )
```

<a id="sym-1967176"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::PhysicalDeviceAddressBindingReportFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95095 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::PhysicalDeviceAddressBindingReportFeaturesEXT(Bool32 reportAddressBinding_={},void * pNext_=nullptr)
```

Границы Ctags · строки 95095–95099

```
95098 Пустое тело функции.
```

<a id="sym-1967177"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::PhysicalDeviceAddressBindingReportFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95102 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::PhysicalDeviceAddressBindingReportFeaturesEXT(PhysicalDeviceAddressBindingReportFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967178"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::PhysicalDeviceAddressBindingReportFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95104 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::PhysicalDeviceAddressBindingReportFeaturesEXT(VkPhysicalDeviceAddressBindingReportFeaturesEXT const & rhs)
```

AST · строки 95104–95107

```
95105 Инициализирует — : PhysicalDeviceAddressBindingReportFeaturesEXT( *reinterpret_cast<PhysicalDeviceAddressBindingReportFeaturesEXT const *>( &rhs ) )
95106 Пустое тело функции.
```

<a id="sym-1967179"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95109 · prototype

```
PhysicalDeviceAddressBindingReportFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator =(PhysicalDeviceAddressBindingReportFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967180"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95112 · function

```
PhysicalDeviceAddressBindingReportFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator =(VkPhysicalDeviceAddressBindingReportFeaturesEXT const & rhs)
```

Границы Ctags · строки 95112–95116

```
95114 Записывает в *this значение *reinterpret_cast<PhysicalDeviceAddressBindingReportFeaturesEXT const *>( &rhs )
95115 Возвращает *this
```

<a id="sym-1967181"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95119 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAddressBindingReportFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 95119–95123

```
95121 Записывает в pNext значение pNext_
95122 Возвращает *this
```

<a id="sym-1967182"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95125 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAddressBindingReportFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 95125–95129

```
95127 Записывает в pNext значение pNext_
95128 Возвращает std::move( *this )
```

<a id="sym-1967183"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::setReportAddressBinding

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95131 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAddressBindingReportFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::setReportAddressBinding(Bool32 reportAddressBinding_)
```

Границы Ctags · строки 95131–95135

```
95133 Записывает в reportAddressBinding значение reportAddressBinding_
95134 Возвращает *this
```

<a id="sym-1967184"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::setReportAddressBinding

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95137 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAddressBindingReportFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::setReportAddressBinding(Bool32 reportAddressBinding_)
```

Границы Ctags · строки 95137–95141

```
95139 Записывает в reportAddressBinding значение reportAddressBinding_
95140 Возвращает std::move( *this )
```

<a id="sym-1967185"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator VkPhysicalDeviceAddressBindingReportFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95144 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator VkPhysicalDeviceAddressBindingReportFeaturesEXT const&() const
```

Границы Ctags · строки 95144–95147

```
95146 Возвращает *reinterpret_cast<const VkPhysicalDeviceAddressBindingReportFeaturesEXT *>( this )
```

<a id="sym-1967186"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator VkPhysicalDeviceAddressBindingReportFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95149 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator VkPhysicalDeviceAddressBindingReportFeaturesEXT&()
```

Границы Ctags · строки 95149–95152

```
95151 Возвращает *reinterpret_cast<VkPhysicalDeviceAddressBindingReportFeaturesEXT *>( this )
```

<a id="sym-1967187"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator VkPhysicalDeviceAddressBindingReportFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95154 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator VkPhysicalDeviceAddressBindingReportFeaturesEXT const*() const
```

Границы Ctags · строки 95154–95157

```
95156 Возвращает reinterpret_cast<const VkPhysicalDeviceAddressBindingReportFeaturesEXT *>( this )
```

<a id="sym-1967188"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator VkPhysicalDeviceAddressBindingReportFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95159 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator VkPhysicalDeviceAddressBindingReportFeaturesEXT*()
```

Границы Ctags · строки 95159–95162

```
95161 Возвращает reinterpret_cast<VkPhysicalDeviceAddressBindingReportFeaturesEXT *>( this )
```

<a id="sym-1967189"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95165 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, reportAddressBinding . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95165–95168

```
95167 Возвращает std::tie( sType, pNext, reportAddressBinding )
```

<a id="sym-1967190"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95172 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator <=>(PhysicalDeviceAddressBindingReportFeaturesEXT const &) const
```

Явное объявление · строки 95172–95172

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967191"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95174 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator ==(PhysicalDeviceAddressBindingReportFeaturesEXT const & rhs) const
```

AST · строки 95174–95181

```
95176 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
95177   Возвращает this->reflect() == rhs.reflect()
95178   Ветка препроцессора — # else
95179     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( reportAddressBinding == rhs.reportAddressBinding )
```

<a id="sym-1967192"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95183 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT::operator !=(PhysicalDeviceAddressBindingReportFeaturesEXT const & rhs) const
```

AST · строки 95183–95186

```
95185 Возвращает !operator==( rhs )
```

<a id="sym-1967193"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::PhysicalDeviceAmigoProfilingFeaturesSEC

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95219 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::PhysicalDeviceAmigoProfilingFeaturesSEC(Bool32 amigoProfiling_={},void * pNext_=nullptr)
```

Границы Ctags · строки 95219–95223

```
95222 Пустое тело функции.
```

<a id="sym-1967194"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::PhysicalDeviceAmigoProfilingFeaturesSEC

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95225 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::PhysicalDeviceAmigoProfilingFeaturesSEC(PhysicalDeviceAmigoProfilingFeaturesSEC const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967195"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::PhysicalDeviceAmigoProfilingFeaturesSEC

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95227 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::PhysicalDeviceAmigoProfilingFeaturesSEC(VkPhysicalDeviceAmigoProfilingFeaturesSEC const & rhs)
```

AST · строки 95227–95230

```
95228 Инициализирует — : PhysicalDeviceAmigoProfilingFeaturesSEC( *reinterpret_cast<PhysicalDeviceAmigoProfilingFeaturesSEC const *>( &rhs ) )
95229 Пустое тело функции.
```

<a id="sym-1967196"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95232 · prototype

```
PhysicalDeviceAmigoProfilingFeaturesSEC & VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator =(PhysicalDeviceAmigoProfilingFeaturesSEC const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967197"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95235 · function

```
PhysicalDeviceAmigoProfilingFeaturesSEC & VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator =(VkPhysicalDeviceAmigoProfilingFeaturesSEC const & rhs)
```

Границы Ctags · строки 95235–95239

```
95237 Записывает в *this значение *reinterpret_cast<PhysicalDeviceAmigoProfilingFeaturesSEC const *>( &rhs )
95238 Возвращает *this
```

<a id="sym-1967198"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95242 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAmigoProfilingFeaturesSEC & VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::setPNext(void * pNext_)
```

Границы Ctags · строки 95242–95246

```
95244 Записывает в pNext значение pNext_
95245 Возвращает *this
```

<a id="sym-1967199"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95248 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAmigoProfilingFeaturesSEC && VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::setPNext(void * pNext_)
```

Границы Ctags · строки 95248–95252

```
95250 Записывает в pNext значение pNext_
95251 Возвращает std::move( *this )
```

<a id="sym-1967200"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::setAmigoProfiling

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95254 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAmigoProfilingFeaturesSEC & VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::setAmigoProfiling(Bool32 amigoProfiling_)
```

Границы Ctags · строки 95254–95258

```
95256 Записывает в amigoProfiling значение amigoProfiling_
95257 Возвращает *this
```

<a id="sym-1967201"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::setAmigoProfiling

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95260 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAmigoProfilingFeaturesSEC && VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::setAmigoProfiling(Bool32 amigoProfiling_)
```

Границы Ctags · строки 95260–95264

```
95262 Записывает в amigoProfiling значение amigoProfiling_
95263 Возвращает std::move( *this )
```

<a id="sym-1967202"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator VkPhysicalDeviceAmigoProfilingFeaturesSEC const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95267 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator VkPhysicalDeviceAmigoProfilingFeaturesSEC const&() const
```

Границы Ctags · строки 95267–95270

```
95269 Возвращает *reinterpret_cast<const VkPhysicalDeviceAmigoProfilingFeaturesSEC *>( this )
```

<a id="sym-1967203"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator VkPhysicalDeviceAmigoProfilingFeaturesSEC&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95272 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator VkPhysicalDeviceAmigoProfilingFeaturesSEC&()
```

Границы Ctags · строки 95272–95275

```
95274 Возвращает *reinterpret_cast<VkPhysicalDeviceAmigoProfilingFeaturesSEC *>( this )
```

<a id="sym-1967204"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator VkPhysicalDeviceAmigoProfilingFeaturesSEC const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95277 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator VkPhysicalDeviceAmigoProfilingFeaturesSEC const*() const
```

Границы Ctags · строки 95277–95280

```
95279 Возвращает reinterpret_cast<const VkPhysicalDeviceAmigoProfilingFeaturesSEC *>( this )
```

<a id="sym-1967205"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator VkPhysicalDeviceAmigoProfilingFeaturesSEC*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95282 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator VkPhysicalDeviceAmigoProfilingFeaturesSEC*()
```

Границы Ctags · строки 95282–95285

```
95284 Возвращает reinterpret_cast<VkPhysicalDeviceAmigoProfilingFeaturesSEC *>( this )
```

<a id="sym-1967206"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95288 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, amigoProfiling . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95288–95291

```
95290 Возвращает std::tie( sType, pNext, amigoProfiling )
```

<a id="sym-1967207"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95295 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator <=>(PhysicalDeviceAmigoProfilingFeaturesSEC const &) const
```

Явное объявление · строки 95295–95295

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967208"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95297 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator ==(PhysicalDeviceAmigoProfilingFeaturesSEC const & rhs) const
```

AST · строки 95297–95304

```
95299 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
95300   Возвращает this->reflect() == rhs.reflect()
95301   Ветка препроцессора — # else
95302     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( amigoProfiling == rhs.amigoProfiling )
```

<a id="sym-1967209"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95306 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC::operator !=(PhysicalDeviceAmigoProfilingFeaturesSEC const & rhs) const
```

AST · строки 95306–95309

```
95308 Возвращает !operator==( rhs )
```

<a id="sym-1967210"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::PhysicalDeviceAntiLagFeaturesAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95342 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::PhysicalDeviceAntiLagFeaturesAMD(Bool32 antiLag_={},void * pNext_=nullptr)
```

Границы Ctags · строки 95342–95346

```
95345 Пустое тело функции.
```

<a id="sym-1967211"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::PhysicalDeviceAntiLagFeaturesAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95348 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::PhysicalDeviceAntiLagFeaturesAMD(PhysicalDeviceAntiLagFeaturesAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967212"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::PhysicalDeviceAntiLagFeaturesAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95350 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::PhysicalDeviceAntiLagFeaturesAMD(VkPhysicalDeviceAntiLagFeaturesAMD const & rhs)
```

AST · строки 95350–95353

```
95351 Инициализирует — : PhysicalDeviceAntiLagFeaturesAMD( *reinterpret_cast<PhysicalDeviceAntiLagFeaturesAMD const *>( &rhs ) )
95352 Пустое тело функции.
```

<a id="sym-1967213"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95355 · prototype

```
PhysicalDeviceAntiLagFeaturesAMD & VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator =(PhysicalDeviceAntiLagFeaturesAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967214"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95358 · function

```
PhysicalDeviceAntiLagFeaturesAMD & VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator =(VkPhysicalDeviceAntiLagFeaturesAMD const & rhs)
```

Границы Ctags · строки 95358–95362

```
95360 Записывает в *this значение *reinterpret_cast<PhysicalDeviceAntiLagFeaturesAMD const *>( &rhs )
95361 Возвращает *this
```

<a id="sym-1967215"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95365 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAntiLagFeaturesAMD & VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::setPNext(void * pNext_)
```

Границы Ctags · строки 95365–95369

```
95367 Записывает в pNext значение pNext_
95368 Возвращает *this
```

<a id="sym-1967216"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95371 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAntiLagFeaturesAMD && VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::setPNext(void * pNext_)
```

Границы Ctags · строки 95371–95375

```
95373 Записывает в pNext значение pNext_
95374 Возвращает std::move( *this )
```

<a id="sym-1967217"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::setAntiLag

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95377 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAntiLagFeaturesAMD & VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::setAntiLag(Bool32 antiLag_)
```

Границы Ctags · строки 95377–95381

```
95379 Записывает в antiLag значение antiLag_
95380 Возвращает *this
```

<a id="sym-1967218"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::setAntiLag

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95383 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAntiLagFeaturesAMD && VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::setAntiLag(Bool32 antiLag_)
```

Границы Ctags · строки 95383–95387

```
95385 Записывает в antiLag значение antiLag_
95386 Возвращает std::move( *this )
```

<a id="sym-1967219"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator VkPhysicalDeviceAntiLagFeaturesAMD const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95390 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator VkPhysicalDeviceAntiLagFeaturesAMD const&() const
```

Границы Ctags · строки 95390–95393

```
95392 Возвращает *reinterpret_cast<const VkPhysicalDeviceAntiLagFeaturesAMD *>( this )
```

<a id="sym-1967220"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator VkPhysicalDeviceAntiLagFeaturesAMD&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95395 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator VkPhysicalDeviceAntiLagFeaturesAMD&()
```

Границы Ctags · строки 95395–95398

```
95397 Возвращает *reinterpret_cast<VkPhysicalDeviceAntiLagFeaturesAMD *>( this )
```

<a id="sym-1967221"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator VkPhysicalDeviceAntiLagFeaturesAMD const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95400 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator VkPhysicalDeviceAntiLagFeaturesAMD const*() const
```

Границы Ctags · строки 95400–95403

```
95402 Возвращает reinterpret_cast<const VkPhysicalDeviceAntiLagFeaturesAMD *>( this )
```

<a id="sym-1967222"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator VkPhysicalDeviceAntiLagFeaturesAMD*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95405 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator VkPhysicalDeviceAntiLagFeaturesAMD*()
```

Границы Ctags · строки 95405–95408

```
95407 Возвращает reinterpret_cast<VkPhysicalDeviceAntiLagFeaturesAMD *>( this )
```

<a id="sym-1967223"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95411 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, antiLag . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95411–95414

```
95413 Возвращает std::tie( sType, pNext, antiLag )
```

<a id="sym-1967224"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95418 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator <=>(PhysicalDeviceAntiLagFeaturesAMD const &) const
```

Явное объявление · строки 95418–95418

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967225"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95420 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator ==(PhysicalDeviceAntiLagFeaturesAMD const & rhs) const
```

AST · строки 95420–95427

```
95422 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
95423   Возвращает this->reflect() == rhs.reflect()
95424   Ветка препроцессора — # else
95425     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( antiLag == rhs.antiLag )
```

<a id="sym-1967226"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95429 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD::operator !=(PhysicalDeviceAntiLagFeaturesAMD const & rhs) const
```

AST · строки 95429–95432

```
95431 Возвращает !operator==( rhs )
```

<a id="sym-1967227"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95465 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT(Bool32 attachmentFeedbackLoopDynamicState_={},void * pNext_=nullptr)
```

Границы Ctags · строки 95465–95470

```
95469 Пустое тело функции.
```

<a id="sym-1967228"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95472 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT(PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967229"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95475 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT(VkPhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT const & rhs)
```

AST · строки 95475–95479

```
95476 Инициализирует — : PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT( *reinterpret_cast<PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT const *>( &rhs ) )
95478 Пустое тело функции.
```

<a id="sym-1967230"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95482 · prototype

```
PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator =(PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967231"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95486 · function

```
PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator =(VkPhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT const & rhs)
```

AST · строки 95486–95490

```
95488 Записывает в *this значение *reinterpret_cast<PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT const *>( &rhs )
95489 Возвращает *this
```

<a id="sym-1967232"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95493 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 95493–95497

```
95495 Записывает в pNext значение pNext_
95496 Возвращает *this
```

<a id="sym-1967233"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95499 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 95499–95503

```
95501 Записывает в pNext значение pNext_
95502 Возвращает std::move( *this )
```

<a id="sym-1967234"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::setAttachmentFeedbackLoopDynamicState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95506 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::setAttachmentFeedbackLoopDynamicState(Bool32 attachmentFeedbackLoopDynamicState_)
```

AST · строки 95506–95511

```
95509 Записывает в attachmentFeedbackLoopDynamicState значение attachmentFeedbackLoopDynamicState_
95510 Возвращает *this
```

<a id="sym-1967235"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::setAttachmentFeedbackLoopDynamicState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95514 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::setAttachmentFeedbackLoopDynamicState(Bool32 attachmentFeedbackLoopDynamicState_)
```

AST · строки 95514–95519

```
95517 Записывает в attachmentFeedbackLoopDynamicState значение attachmentFeedbackLoopDynamicState_
95518 Возвращает std::move( *this )
```

<a id="sym-1967236"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator VkPhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95522 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator VkPhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT const&() const
```

Границы Ctags · строки 95522–95525

```
95524 Возвращает *reinterpret_cast<const VkPhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT *>( this )
```

<a id="sym-1967237"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator VkPhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95527 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator VkPhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT&()
```

Границы Ctags · строки 95527–95530

```
95529 Возвращает *reinterpret_cast<VkPhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT *>( this )
```

<a id="sym-1967238"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator VkPhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95532 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator VkPhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT const*() const
```

Границы Ctags · строки 95532–95535

```
95534 Возвращает reinterpret_cast<const VkPhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT *>( this )
```

<a id="sym-1967239"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator VkPhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95537 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator VkPhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT*()
```

Границы Ctags · строки 95537–95540

```
95539 Возвращает reinterpret_cast<VkPhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT *>( this )
```

<a id="sym-1967240"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95543 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, attachmentFeedbackLoopDynamicState . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95543–95546

```
95545 Возвращает std::tie( sType, pNext, attachmentFeedbackLoopDynamicState )
```

<a id="sym-1967241"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95550 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator <=>(PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT const &) const
```

Явное объявление · строки 95550–95550

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967242"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95552 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator ==(PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT const & rhs) const
```

AST · строки 95552–95559

```
95554 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
95555   Возвращает this->reflect() == rhs.reflect()
95556   Ветка препроцессора — # else
95557     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( attachmentFeedbackLoopDynamicState == rhs.attachmentFeedbackLoopDynamicState )
```

<a id="sym-1967243"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95561 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT::operator !=(PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT const & rhs) const
```

AST · строки 95561–95564

```
95563 Возвращает !operator==( rhs )
```

<a id="sym-1967244"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95597 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT(Bool32 attachmentFeedbackLoopLayout_={},void * pNext_=nullptr)
```

Границы Ctags · строки 95597–95602

```
95601 Пустое тело функции.
```

<a id="sym-1967245"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95605 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT(PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967246"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95607 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT(VkPhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT const & rhs)
```

AST · строки 95607–95610

```
95608 Инициализирует — : PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT( *reinterpret_cast<PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT const *>( &rhs ) )
95609 Пустое тело функции.
```

<a id="sym-1967247"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95613 · prototype

```
PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator =(PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967248"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95616 · function

```
PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator =(VkPhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT const & rhs)
```

Границы Ctags · строки 95616–95620

```
95618 Записывает в *this значение *reinterpret_cast<PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT const *>( &rhs )
95619 Возвращает *this
```

<a id="sym-1967249"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95623 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 95623–95627

```
95625 Записывает в pNext значение pNext_
95626 Возвращает *this
```

<a id="sym-1967250"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95629 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 95629–95633

```
95631 Записывает в pNext значение pNext_
95632 Возвращает std::move( *this )
```

<a id="sym-1967251"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::setAttachmentFeedbackLoopLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95635 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::setAttachmentFeedbackLoopLayout(Bool32 attachmentFeedbackLoopLayout_)
```

Границы Ctags · строки 95635–95640

```
95638 Записывает в attachmentFeedbackLoopLayout значение attachmentFeedbackLoopLayout_
95639 Возвращает *this
```

<a id="sym-1967252"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::setAttachmentFeedbackLoopLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95642 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::setAttachmentFeedbackLoopLayout(Bool32 attachmentFeedbackLoopLayout_)
```

Границы Ctags · строки 95642–95647

```
95645 Записывает в attachmentFeedbackLoopLayout значение attachmentFeedbackLoopLayout_
95646 Возвращает std::move( *this )
```

<a id="sym-1967253"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator VkPhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95650 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator VkPhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT const&() const
```

Границы Ctags · строки 95650–95653

```
95652 Возвращает *reinterpret_cast<const VkPhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT *>( this )
```

<a id="sym-1967254"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator VkPhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95655 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator VkPhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT&()
```

Границы Ctags · строки 95655–95658

```
95657 Возвращает *reinterpret_cast<VkPhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT *>( this )
```

<a id="sym-1967255"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator VkPhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95660 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator VkPhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT const*() const
```

Границы Ctags · строки 95660–95663

```
95662 Возвращает reinterpret_cast<const VkPhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT *>( this )
```

<a id="sym-1967256"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator VkPhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95665 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator VkPhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT*()
```

Границы Ctags · строки 95665–95668

```
95667 Возвращает reinterpret_cast<VkPhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT *>( this )
```

<a id="sym-1967257"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95671 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, attachmentFeedbackLoopLayout . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95671–95674

```
95673 Возвращает std::tie( sType, pNext, attachmentFeedbackLoopLayout )
```

<a id="sym-1967258"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95678 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator <=>(PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT const &) const
```

Явное объявление · строки 95678–95678

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967259"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95680 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator ==(PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT const & rhs) const
```

AST · строки 95680–95687

```
95682 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
95683   Возвращает this->reflect() == rhs.reflect()
95684   Ветка препроцессора — # else
95685     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( attachmentFeedbackLoopLayout == rhs.attachmentFeedbackLoopLayout )
```

<a id="sym-1967260"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95689 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT::operator !=(PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT const & rhs) const
```

AST · строки 95689–95692

```
95691 Возвращает !operator==( rhs )
```

<a id="sym-1967261"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::PhysicalDeviceBlendOperationAdvancedFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95725 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::PhysicalDeviceBlendOperationAdvancedFeaturesEXT(Bool32 advancedBlendCoherentOperations_={},void * pNext_=nullptr)
```

Границы Ctags · строки 95725–95730

```
95729 Пустое тело функции.
```

<a id="sym-1967262"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::PhysicalDeviceBlendOperationAdvancedFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95733 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::PhysicalDeviceBlendOperationAdvancedFeaturesEXT(PhysicalDeviceBlendOperationAdvancedFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967263"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::PhysicalDeviceBlendOperationAdvancedFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95735 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::PhysicalDeviceBlendOperationAdvancedFeaturesEXT(VkPhysicalDeviceBlendOperationAdvancedFeaturesEXT const & rhs)
```

AST · строки 95735–95738

```
95736 Инициализирует — : PhysicalDeviceBlendOperationAdvancedFeaturesEXT( *reinterpret_cast<PhysicalDeviceBlendOperationAdvancedFeaturesEXT const *>( &rhs ) )
95737 Пустое тело функции.
```

<a id="sym-1967264"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95740 · prototype

```
PhysicalDeviceBlendOperationAdvancedFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator =(PhysicalDeviceBlendOperationAdvancedFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967265"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95743 · function

```
PhysicalDeviceBlendOperationAdvancedFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator =(VkPhysicalDeviceBlendOperationAdvancedFeaturesEXT const & rhs)
```

Границы Ctags · строки 95743–95747

```
95745 Записывает в *this значение *reinterpret_cast<PhysicalDeviceBlendOperationAdvancedFeaturesEXT const *>( &rhs )
95746 Возвращает *this
```

<a id="sym-1967266"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95750 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBlendOperationAdvancedFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 95750–95754

```
95752 Записывает в pNext значение pNext_
95753 Возвращает *this
```

<a id="sym-1967267"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95756 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBlendOperationAdvancedFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 95756–95760

```
95758 Записывает в pNext значение pNext_
95759 Возвращает std::move( *this )
```

<a id="sym-1967268"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::setAdvancedBlendCoherentOperations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95762 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBlendOperationAdvancedFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::setAdvancedBlendCoherentOperations(Bool32 advancedBlendCoherentOperations_)
```

Границы Ctags · строки 95762–95767

```
95765 Записывает в advancedBlendCoherentOperations значение advancedBlendCoherentOperations_
95766 Возвращает *this
```

<a id="sym-1967269"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::setAdvancedBlendCoherentOperations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95769 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBlendOperationAdvancedFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::setAdvancedBlendCoherentOperations(Bool32 advancedBlendCoherentOperations_)
```

Границы Ctags · строки 95769–95774

```
95772 Записывает в advancedBlendCoherentOperations значение advancedBlendCoherentOperations_
95773 Возвращает std::move( *this )
```

<a id="sym-1967270"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator VkPhysicalDeviceBlendOperationAdvancedFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95777 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator VkPhysicalDeviceBlendOperationAdvancedFeaturesEXT const&() const
```

Границы Ctags · строки 95777–95780

```
95779 Возвращает *reinterpret_cast<const VkPhysicalDeviceBlendOperationAdvancedFeaturesEXT *>( this )
```

<a id="sym-1967271"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator VkPhysicalDeviceBlendOperationAdvancedFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95782 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator VkPhysicalDeviceBlendOperationAdvancedFeaturesEXT&()
```

Границы Ctags · строки 95782–95785

```
95784 Возвращает *reinterpret_cast<VkPhysicalDeviceBlendOperationAdvancedFeaturesEXT *>( this )
```

<a id="sym-1967272"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator VkPhysicalDeviceBlendOperationAdvancedFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95787 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator VkPhysicalDeviceBlendOperationAdvancedFeaturesEXT const*() const
```

Границы Ctags · строки 95787–95790

```
95789 Возвращает reinterpret_cast<const VkPhysicalDeviceBlendOperationAdvancedFeaturesEXT *>( this )
```

<a id="sym-1967273"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator VkPhysicalDeviceBlendOperationAdvancedFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95792 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator VkPhysicalDeviceBlendOperationAdvancedFeaturesEXT*()
```

Границы Ctags · строки 95792–95795

```
95794 Возвращает reinterpret_cast<VkPhysicalDeviceBlendOperationAdvancedFeaturesEXT *>( this )
```

<a id="sym-1967274"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95798 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, advancedBlendCoherentOperations . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95798–95801

```
95800 Возвращает std::tie( sType, pNext, advancedBlendCoherentOperations )
```

<a id="sym-1967275"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95805 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator <=>(PhysicalDeviceBlendOperationAdvancedFeaturesEXT const &) const
```

Явное объявление · строки 95805–95805

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967276"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95807 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator ==(PhysicalDeviceBlendOperationAdvancedFeaturesEXT const & rhs) const
```

AST · строки 95807–95814

```
95809 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
95810   Возвращает this->reflect() == rhs.reflect()
95811   Ветка препроцессора — # else
95812     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( advancedBlendCoherentOperations == rhs.advancedBlendCoherentOperations )
```

<a id="sym-1967277"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95816 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT::operator !=(PhysicalDeviceBlendOperationAdvancedFeaturesEXT const & rhs) const
```

AST · строки 95816–95819

```
95818 Возвращает !operator==( rhs )
```

<a id="sym-1967278"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::PhysicalDeviceBlendOperationAdvancedPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95852 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::PhysicalDeviceBlendOperationAdvancedPropertiesEXT(uint32_t advancedBlendMaxColorAttachments_={},Bool32 advancedBlendIndependentBlend_={},Bool32 advancedBlendNonPremultipliedSrcColor_={},Bool32 advancedBlendNonPremultipliedDstColor_={},Bool32 advancedBlendCorrelatedOverlap_={},Bool32 advancedBlendAllOperations_={},void * pNext_=nullptr)
```

Границы Ctags · строки 95852–95867

```
95866 Пустое тело функции.
```

<a id="sym-1967279"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::PhysicalDeviceBlendOperationAdvancedPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95870 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::PhysicalDeviceBlendOperationAdvancedPropertiesEXT(PhysicalDeviceBlendOperationAdvancedPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967280"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::PhysicalDeviceBlendOperationAdvancedPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95872 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::PhysicalDeviceBlendOperationAdvancedPropertiesEXT(VkPhysicalDeviceBlendOperationAdvancedPropertiesEXT const & rhs)
```

AST · строки 95872–95875

```
95873 Инициализирует — : PhysicalDeviceBlendOperationAdvancedPropertiesEXT( *reinterpret_cast<PhysicalDeviceBlendOperationAdvancedPropertiesEXT const *>( &rhs ) )
95874 Пустое тело функции.
```

<a id="sym-1967281"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95878 · prototype

```
PhysicalDeviceBlendOperationAdvancedPropertiesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator =(PhysicalDeviceBlendOperationAdvancedPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967282"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95881 · function

```
PhysicalDeviceBlendOperationAdvancedPropertiesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator =(VkPhysicalDeviceBlendOperationAdvancedPropertiesEXT const & rhs)
```

Границы Ctags · строки 95881–95885

```
95883 Записывает в *this значение *reinterpret_cast<PhysicalDeviceBlendOperationAdvancedPropertiesEXT const *>( &rhs )
95884 Возвращает *this
```

<a id="sym-1967283"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator VkPhysicalDeviceBlendOperationAdvancedPropertiesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95887 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator VkPhysicalDeviceBlendOperationAdvancedPropertiesEXT const&() const
```

Границы Ctags · строки 95887–95890

```
95889 Возвращает *reinterpret_cast<const VkPhysicalDeviceBlendOperationAdvancedPropertiesEXT *>( this )
```

<a id="sym-1967284"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator VkPhysicalDeviceBlendOperationAdvancedPropertiesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95892 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator VkPhysicalDeviceBlendOperationAdvancedPropertiesEXT&()
```

Границы Ctags · строки 95892–95895

```
95894 Возвращает *reinterpret_cast<VkPhysicalDeviceBlendOperationAdvancedPropertiesEXT *>( this )
```

<a id="sym-1967285"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator VkPhysicalDeviceBlendOperationAdvancedPropertiesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95897 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator VkPhysicalDeviceBlendOperationAdvancedPropertiesEXT const*() const
```

Границы Ctags · строки 95897–95900

```
95899 Возвращает reinterpret_cast<const VkPhysicalDeviceBlendOperationAdvancedPropertiesEXT *>( this )
```

<a id="sym-1967286"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator VkPhysicalDeviceBlendOperationAdvancedPropertiesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95902 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator VkPhysicalDeviceBlendOperationAdvancedPropertiesEXT*()
```

Границы Ctags · строки 95902–95905

```
95904 Возвращает reinterpret_cast<VkPhysicalDeviceBlendOperationAdvancedPropertiesEXT *>( this )
```

<a id="sym-1967287"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95909 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, advancedBlendMaxColorAttachments, advancedBlendIndependentBlend, advancedBlendNonPremultipliedSrcColor, advancedBlendNonPremultipliedDstColor, advancedBlendCorrelatedOverlap, advancedBlendAllOperations . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95909–95919

```
95911 Возвращает std::tie( sType, pNext, advancedBlendMaxColorAttachments, advancedBlendIndependentBlend, advancedBlendNonPremultipliedSrcColor, advancedBlendNonPremultipliedDstColor, advancedBlendCorrelatedOverlap, advancedBlendAllOperations )
```

<a id="sym-1967288"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95923 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator <=>(PhysicalDeviceBlendOperationAdvancedPropertiesEXT const &) const
```

Явное объявление · строки 95923–95923

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967289"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95925 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator ==(PhysicalDeviceBlendOperationAdvancedPropertiesEXT const & rhs) const
```

AST · строки 95925–95936

```
95927 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
95928   Возвращает this->reflect() == rhs.reflect()
95929   Ветка препроцессора — # else
95930     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( advancedBlendMaxColorAttachments == rhs.advancedBlendMaxColorAttachments ) && ( advancedBlendIndependentBlend == rhs.advancedBlendIndependentBlend ) && ( advancedBlendNonPremultipliedSrcColor == rhs.advancedBlendNonPremultipliedSrcColor ) && ( advancedBlendNonPremultipliedDstColor == rhs.advancedBlendNonPremultipliedDstColor ) && ( advancedBlendCorrelatedOverlap == rhs.advancedBlendCorrelatedOverlap ) && ( advancedBlendAllOperations == rhs.advancedBlendAllOperations )
```

<a id="sym-1967290"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95938 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT::operator !=(PhysicalDeviceBlendOperationAdvancedPropertiesEXT const & rhs) const
```

AST · строки 95938–95941

```
95940 Возвращает !operator==( rhs )
```

<a id="sym-1967291"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::PhysicalDeviceBorderColorSwizzleFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95979 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::PhysicalDeviceBorderColorSwizzleFeaturesEXT(Bool32 borderColorSwizzle_={},Bool32 borderColorSwizzleFromImage_={},void * pNext_=nullptr)
```

Границы Ctags · строки 95979–95986

```
95985 Пустое тело функции.
```

<a id="sym-1967292"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::PhysicalDeviceBorderColorSwizzleFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95988 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::PhysicalDeviceBorderColorSwizzleFeaturesEXT(PhysicalDeviceBorderColorSwizzleFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967293"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::PhysicalDeviceBorderColorSwizzleFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95990 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::PhysicalDeviceBorderColorSwizzleFeaturesEXT(VkPhysicalDeviceBorderColorSwizzleFeaturesEXT const & rhs)
```

AST · строки 95990–95993

```
95991 Инициализирует — : PhysicalDeviceBorderColorSwizzleFeaturesEXT( *reinterpret_cast<PhysicalDeviceBorderColorSwizzleFeaturesEXT const *>( &rhs ) )
95992 Пустое тело функции.
```

<a id="sym-1967294"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95995 · prototype

```
PhysicalDeviceBorderColorSwizzleFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator =(PhysicalDeviceBorderColorSwizzleFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967295"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 95998 · function

```
PhysicalDeviceBorderColorSwizzleFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator =(VkPhysicalDeviceBorderColorSwizzleFeaturesEXT const & rhs)
```

Границы Ctags · строки 95998–96002

```
96000 Записывает в *this значение *reinterpret_cast<PhysicalDeviceBorderColorSwizzleFeaturesEXT const *>( &rhs )
96001 Возвращает *this
```

<a id="sym-1967296"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96005 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBorderColorSwizzleFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 96005–96009

```
96007 Записывает в pNext значение pNext_
96008 Возвращает *this
```

<a id="sym-1967297"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96011 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBorderColorSwizzleFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 96011–96015

```
96013 Записывает в pNext значение pNext_
96014 Возвращает std::move( *this )
```

<a id="sym-1967298"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::setBorderColorSwizzle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96017 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBorderColorSwizzleFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::setBorderColorSwizzle(Bool32 borderColorSwizzle_)
```

Границы Ctags · строки 96017–96021

```
96019 Записывает в borderColorSwizzle значение borderColorSwizzle_
96020 Возвращает *this
```

<a id="sym-1967299"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::setBorderColorSwizzle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96023 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBorderColorSwizzleFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::setBorderColorSwizzle(Bool32 borderColorSwizzle_)
```

Границы Ctags · строки 96023–96027

```
96025 Записывает в borderColorSwizzle значение borderColorSwizzle_
96026 Возвращает std::move( *this )
```

<a id="sym-1967300"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::setBorderColorSwizzleFromImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96029 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBorderColorSwizzleFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::setBorderColorSwizzleFromImage(Bool32 borderColorSwizzleFromImage_)
```

Границы Ctags · строки 96029–96034

```
96032 Записывает в borderColorSwizzleFromImage значение borderColorSwizzleFromImage_
96033 Возвращает *this
```

<a id="sym-1967301"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::setBorderColorSwizzleFromImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96036 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBorderColorSwizzleFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::setBorderColorSwizzleFromImage(Bool32 borderColorSwizzleFromImage_)
```

Границы Ctags · строки 96036–96041

```
96039 Записывает в borderColorSwizzleFromImage значение borderColorSwizzleFromImage_
96040 Возвращает std::move( *this )
```

<a id="sym-1967302"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator VkPhysicalDeviceBorderColorSwizzleFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96044 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator VkPhysicalDeviceBorderColorSwizzleFeaturesEXT const&() const
```

Границы Ctags · строки 96044–96047

```
96046 Возвращает *reinterpret_cast<const VkPhysicalDeviceBorderColorSwizzleFeaturesEXT *>( this )
```

<a id="sym-1967303"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator VkPhysicalDeviceBorderColorSwizzleFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96049 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator VkPhysicalDeviceBorderColorSwizzleFeaturesEXT&()
```

Границы Ctags · строки 96049–96052

```
96051 Возвращает *reinterpret_cast<VkPhysicalDeviceBorderColorSwizzleFeaturesEXT *>( this )
```

<a id="sym-1967304"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator VkPhysicalDeviceBorderColorSwizzleFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96054 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator VkPhysicalDeviceBorderColorSwizzleFeaturesEXT const*() const
```

Границы Ctags · строки 96054–96057

```
96056 Возвращает reinterpret_cast<const VkPhysicalDeviceBorderColorSwizzleFeaturesEXT *>( this )
```

<a id="sym-1967305"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator VkPhysicalDeviceBorderColorSwizzleFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96059 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator VkPhysicalDeviceBorderColorSwizzleFeaturesEXT*()
```

Границы Ctags · строки 96059–96062

```
96061 Возвращает reinterpret_cast<VkPhysicalDeviceBorderColorSwizzleFeaturesEXT *>( this )
```

<a id="sym-1967306"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96065 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, borderColorSwizzle, borderColorSwizzleFromImage . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96065–96068

```
96067 Возвращает std::tie( sType, pNext, borderColorSwizzle, borderColorSwizzleFromImage )
```

<a id="sym-1967307"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96072 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator <=>(PhysicalDeviceBorderColorSwizzleFeaturesEXT const &) const
```

Явное объявление · строки 96072–96072

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967308"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96074 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator ==(PhysicalDeviceBorderColorSwizzleFeaturesEXT const & rhs) const
```

AST · строки 96074–96082

```
96076 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
96077   Возвращает this->reflect() == rhs.reflect()
96078   Ветка препроцессора — # else
96079     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( borderColorSwizzle == rhs.borderColorSwizzle ) && ( borderColorSwizzleFromImage == rhs.borderColorSwizzleFromImage )
```

<a id="sym-1967309"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96084 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT::operator !=(PhysicalDeviceBorderColorSwizzleFeaturesEXT const & rhs) const
```

AST · строки 96084–96087

```
96086 Возвращает !operator==( rhs )
```

<a id="sym-1967310"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::PhysicalDeviceBufferDeviceAddressFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96121 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::PhysicalDeviceBufferDeviceAddressFeatures(Bool32 bufferDeviceAddress_={},Bool32 bufferDeviceAddressCaptureReplay_={},Bool32 bufferDeviceAddressMultiDevice_={},void * pNext_=nullptr)
```

Границы Ctags · строки 96121–96130

```
96129 Пустое тело функции.
```

<a id="sym-1967311"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::PhysicalDeviceBufferDeviceAddressFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96132 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::PhysicalDeviceBufferDeviceAddressFeatures(PhysicalDeviceBufferDeviceAddressFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967312"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::PhysicalDeviceBufferDeviceAddressFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96134 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::PhysicalDeviceBufferDeviceAddressFeatures(VkPhysicalDeviceBufferDeviceAddressFeatures const & rhs)
```

AST · строки 96134–96137

```
96135 Инициализирует — : PhysicalDeviceBufferDeviceAddressFeatures( *reinterpret_cast<PhysicalDeviceBufferDeviceAddressFeatures const *>( &rhs ) )
96136 Пустое тело функции.
```

<a id="sym-1967313"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96139 · prototype

```
PhysicalDeviceBufferDeviceAddressFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator =(PhysicalDeviceBufferDeviceAddressFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967314"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96142 · function

```
PhysicalDeviceBufferDeviceAddressFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator =(VkPhysicalDeviceBufferDeviceAddressFeatures const & rhs)
```

Границы Ctags · строки 96142–96146

```
96144 Записывает в *this значение *reinterpret_cast<PhysicalDeviceBufferDeviceAddressFeatures const *>( &rhs )
96145 Возвращает *this
```

<a id="sym-1967315"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96149 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBufferDeviceAddressFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 96149–96153

```
96151 Записывает в pNext значение pNext_
96152 Возвращает *this
```

<a id="sym-1967316"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96155 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBufferDeviceAddressFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 96155–96159

```
96157 Записывает в pNext значение pNext_
96158 Возвращает std::move( *this )
```

<a id="sym-1967317"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::setBufferDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96161 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBufferDeviceAddressFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::setBufferDeviceAddress(Bool32 bufferDeviceAddress_)
```

Границы Ctags · строки 96161–96165

```
96163 Записывает в bufferDeviceAddress значение bufferDeviceAddress_
96164 Возвращает *this
```

<a id="sym-1967318"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::setBufferDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96167 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBufferDeviceAddressFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::setBufferDeviceAddress(Bool32 bufferDeviceAddress_)
```

Границы Ctags · строки 96167–96171

```
96169 Записывает в bufferDeviceAddress значение bufferDeviceAddress_
96170 Возвращает std::move( *this )
```

<a id="sym-1967319"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::setBufferDeviceAddressCaptureReplay

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96173 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBufferDeviceAddressFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::setBufferDeviceAddressCaptureReplay(Bool32 bufferDeviceAddressCaptureReplay_)
```

Границы Ctags · строки 96173–96178

```
96176 Записывает в bufferDeviceAddressCaptureReplay значение bufferDeviceAddressCaptureReplay_
96177 Возвращает *this
```

<a id="sym-1967320"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::setBufferDeviceAddressCaptureReplay

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96180 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBufferDeviceAddressFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::setBufferDeviceAddressCaptureReplay(Bool32 bufferDeviceAddressCaptureReplay_)
```

Границы Ctags · строки 96180–96185

```
96183 Записывает в bufferDeviceAddressCaptureReplay значение bufferDeviceAddressCaptureReplay_
96184 Возвращает std::move( *this )
```

<a id="sym-1967321"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::setBufferDeviceAddressMultiDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96187 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBufferDeviceAddressFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::setBufferDeviceAddressMultiDevice(Bool32 bufferDeviceAddressMultiDevice_)
```

Границы Ctags · строки 96187–96192

```
96190 Записывает в bufferDeviceAddressMultiDevice значение bufferDeviceAddressMultiDevice_
96191 Возвращает *this
```

<a id="sym-1967322"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::setBufferDeviceAddressMultiDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96194 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBufferDeviceAddressFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::setBufferDeviceAddressMultiDevice(Bool32 bufferDeviceAddressMultiDevice_)
```

Границы Ctags · строки 96194–96199

```
96197 Записывает в bufferDeviceAddressMultiDevice значение bufferDeviceAddressMultiDevice_
96198 Возвращает std::move( *this )
```

<a id="sym-1967323"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator VkPhysicalDeviceBufferDeviceAddressFeatures const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96202 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator VkPhysicalDeviceBufferDeviceAddressFeatures const&() const
```

Границы Ctags · строки 96202–96205

```
96204 Возвращает *reinterpret_cast<const VkPhysicalDeviceBufferDeviceAddressFeatures *>( this )
```

<a id="sym-1967324"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator VkPhysicalDeviceBufferDeviceAddressFeatures&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96207 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator VkPhysicalDeviceBufferDeviceAddressFeatures&()
```

Границы Ctags · строки 96207–96210

```
96209 Возвращает *reinterpret_cast<VkPhysicalDeviceBufferDeviceAddressFeatures *>( this )
```

<a id="sym-1967325"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator VkPhysicalDeviceBufferDeviceAddressFeatures const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96212 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator VkPhysicalDeviceBufferDeviceAddressFeatures const*() const
```

Границы Ctags · строки 96212–96215

```
96214 Возвращает reinterpret_cast<const VkPhysicalDeviceBufferDeviceAddressFeatures *>( this )
```

<a id="sym-1967326"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator VkPhysicalDeviceBufferDeviceAddressFeatures*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96217 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator VkPhysicalDeviceBufferDeviceAddressFeatures*()
```

Границы Ctags · строки 96217–96220

```
96219 Возвращает reinterpret_cast<VkPhysicalDeviceBufferDeviceAddressFeatures *>( this )
```

<a id="sym-1967327"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96223 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, bufferDeviceAddress, bufferDeviceAddressCaptureReplay, bufferDeviceAddressMultiDevice . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96223–96226

```
96225 Возвращает std::tie( sType, pNext, bufferDeviceAddress, bufferDeviceAddressCaptureReplay, bufferDeviceAddressMultiDevice )
```

<a id="sym-1967328"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96230 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator <=>(PhysicalDeviceBufferDeviceAddressFeatures const &) const
```

Явное объявление · строки 96230–96230

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967329"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96232 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator ==(PhysicalDeviceBufferDeviceAddressFeatures const & rhs) const
```

AST · строки 96232–96241

```
96234 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
96235   Возвращает this->reflect() == rhs.reflect()
96236   Ветка препроцессора — # else
96237     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( bufferDeviceAddress == rhs.bufferDeviceAddress ) && ( bufferDeviceAddressCaptureReplay == rhs.bufferDeviceAddressCaptureReplay ) && ( bufferDeviceAddressMultiDevice == rhs.bufferDeviceAddressMultiDevice )
```

<a id="sym-1967330"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96243 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures::operator !=(PhysicalDeviceBufferDeviceAddressFeatures const & rhs) const
```

AST · строки 96243–96246

```
96245 Возвращает !operator==( rhs )
```

<a id="sym-1967331"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::PhysicalDeviceBufferDeviceAddressFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96283 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::PhysicalDeviceBufferDeviceAddressFeaturesEXT(Bool32 bufferDeviceAddress_={},Bool32 bufferDeviceAddressCaptureReplay_={},Bool32 bufferDeviceAddressMultiDevice_={},void * pNext_=nullptr)
```

Границы Ctags · строки 96283–96292

```
96291 Пустое тело функции.
```

<a id="sym-1967332"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::PhysicalDeviceBufferDeviceAddressFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96294 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::PhysicalDeviceBufferDeviceAddressFeaturesEXT(PhysicalDeviceBufferDeviceAddressFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967333"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::PhysicalDeviceBufferDeviceAddressFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96296 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::PhysicalDeviceBufferDeviceAddressFeaturesEXT(VkPhysicalDeviceBufferDeviceAddressFeaturesEXT const & rhs)
```

AST · строки 96296–96299

```
96297 Инициализирует — : PhysicalDeviceBufferDeviceAddressFeaturesEXT( *reinterpret_cast<PhysicalDeviceBufferDeviceAddressFeaturesEXT const *>( &rhs ) )
96298 Пустое тело функции.
```

<a id="sym-1967334"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96301 · prototype

```
PhysicalDeviceBufferDeviceAddressFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator =(PhysicalDeviceBufferDeviceAddressFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967335"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96304 · function

```
PhysicalDeviceBufferDeviceAddressFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator =(VkPhysicalDeviceBufferDeviceAddressFeaturesEXT const & rhs)
```

Границы Ctags · строки 96304–96308

```
96306 Записывает в *this значение *reinterpret_cast<PhysicalDeviceBufferDeviceAddressFeaturesEXT const *>( &rhs )
96307 Возвращает *this
```

<a id="sym-1967336"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96311 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBufferDeviceAddressFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 96311–96315

```
96313 Записывает в pNext значение pNext_
96314 Возвращает *this
```

<a id="sym-1967337"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96317 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBufferDeviceAddressFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 96317–96321

```
96319 Записывает в pNext значение pNext_
96320 Возвращает std::move( *this )
```

<a id="sym-1967338"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::setBufferDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96323 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBufferDeviceAddressFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::setBufferDeviceAddress(Bool32 bufferDeviceAddress_)
```

Границы Ctags · строки 96323–96327

```
96325 Записывает в bufferDeviceAddress значение bufferDeviceAddress_
96326 Возвращает *this
```

<a id="sym-1967339"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::setBufferDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96329 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBufferDeviceAddressFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::setBufferDeviceAddress(Bool32 bufferDeviceAddress_)
```

Границы Ctags · строки 96329–96333

```
96331 Записывает в bufferDeviceAddress значение bufferDeviceAddress_
96332 Возвращает std::move( *this )
```

<a id="sym-1967340"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::setBufferDeviceAddressCaptureReplay

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96335 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBufferDeviceAddressFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::setBufferDeviceAddressCaptureReplay(Bool32 bufferDeviceAddressCaptureReplay_)
```

Границы Ctags · строки 96335–96340

```
96338 Записывает в bufferDeviceAddressCaptureReplay значение bufferDeviceAddressCaptureReplay_
96339 Возвращает *this
```

<a id="sym-1967341"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::setBufferDeviceAddressCaptureReplay

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96342 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBufferDeviceAddressFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::setBufferDeviceAddressCaptureReplay(Bool32 bufferDeviceAddressCaptureReplay_)
```

Границы Ctags · строки 96342–96347

```
96345 Записывает в bufferDeviceAddressCaptureReplay значение bufferDeviceAddressCaptureReplay_
96346 Возвращает std::move( *this )
```

<a id="sym-1967342"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::setBufferDeviceAddressMultiDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96349 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBufferDeviceAddressFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::setBufferDeviceAddressMultiDevice(Bool32 bufferDeviceAddressMultiDevice_)
```

Границы Ctags · строки 96349–96354

```
96352 Записывает в bufferDeviceAddressMultiDevice значение bufferDeviceAddressMultiDevice_
96353 Возвращает *this
```

<a id="sym-1967343"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::setBufferDeviceAddressMultiDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96356 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceBufferDeviceAddressFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::setBufferDeviceAddressMultiDevice(Bool32 bufferDeviceAddressMultiDevice_)
```

Границы Ctags · строки 96356–96361

```
96359 Записывает в bufferDeviceAddressMultiDevice значение bufferDeviceAddressMultiDevice_
96360 Возвращает std::move( *this )
```

<a id="sym-1967344"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator VkPhysicalDeviceBufferDeviceAddressFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96364 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator VkPhysicalDeviceBufferDeviceAddressFeaturesEXT const&() const
```

Границы Ctags · строки 96364–96367

```
96366 Возвращает *reinterpret_cast<const VkPhysicalDeviceBufferDeviceAddressFeaturesEXT *>( this )
```

<a id="sym-1967345"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator VkPhysicalDeviceBufferDeviceAddressFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96369 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator VkPhysicalDeviceBufferDeviceAddressFeaturesEXT&()
```

Границы Ctags · строки 96369–96372

```
96371 Возвращает *reinterpret_cast<VkPhysicalDeviceBufferDeviceAddressFeaturesEXT *>( this )
```

<a id="sym-1967346"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator VkPhysicalDeviceBufferDeviceAddressFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96374 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator VkPhysicalDeviceBufferDeviceAddressFeaturesEXT const*() const
```

Границы Ctags · строки 96374–96377

```
96376 Возвращает reinterpret_cast<const VkPhysicalDeviceBufferDeviceAddressFeaturesEXT *>( this )
```

<a id="sym-1967347"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator VkPhysicalDeviceBufferDeviceAddressFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96379 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator VkPhysicalDeviceBufferDeviceAddressFeaturesEXT*()
```

Границы Ctags · строки 96379–96382

```
96381 Возвращает reinterpret_cast<VkPhysicalDeviceBufferDeviceAddressFeaturesEXT *>( this )
```

<a id="sym-1967348"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96385 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, bufferDeviceAddress, bufferDeviceAddressCaptureReplay, bufferDeviceAddressMultiDevice . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96385–96388

```
96387 Возвращает std::tie( sType, pNext, bufferDeviceAddress, bufferDeviceAddressCaptureReplay, bufferDeviceAddressMultiDevice )
```

<a id="sym-1967349"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96392 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator <=>(PhysicalDeviceBufferDeviceAddressFeaturesEXT const &) const
```

Явное объявление · строки 96392–96392

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967350"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96394 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator ==(PhysicalDeviceBufferDeviceAddressFeaturesEXT const & rhs) const
```

AST · строки 96394–96403

```
96396 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
96397   Возвращает this->reflect() == rhs.reflect()
96398   Ветка препроцессора — # else
96399     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( bufferDeviceAddress == rhs.bufferDeviceAddress ) && ( bufferDeviceAddressCaptureReplay == rhs.bufferDeviceAddressCaptureReplay ) && ( bufferDeviceAddressMultiDevice == rhs.bufferDeviceAddressMultiDevice )
```

<a id="sym-1967351"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96405 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT::operator !=(PhysicalDeviceBufferDeviceAddressFeaturesEXT const & rhs) const
```

AST · строки 96405–96408

```
96407 Возвращает !operator==( rhs )
```

<a id="sym-1967352"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::PhysicalDeviceClusterAccelerationStructureFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96445 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::PhysicalDeviceClusterAccelerationStructureFeaturesNV(Bool32 clusterAccelerationStructure_={},void * pNext_=nullptr)
```

Границы Ctags · строки 96445–96450

```
96449 Пустое тело функции.
```

<a id="sym-1967353"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::PhysicalDeviceClusterAccelerationStructureFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96453 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::PhysicalDeviceClusterAccelerationStructureFeaturesNV(PhysicalDeviceClusterAccelerationStructureFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967354"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::PhysicalDeviceClusterAccelerationStructureFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96455 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::PhysicalDeviceClusterAccelerationStructureFeaturesNV(VkPhysicalDeviceClusterAccelerationStructureFeaturesNV const & rhs)
```

AST · строки 96455–96458

```
96456 Инициализирует — : PhysicalDeviceClusterAccelerationStructureFeaturesNV( *reinterpret_cast<PhysicalDeviceClusterAccelerationStructureFeaturesNV const *>( &rhs ) )
96457 Пустое тело функции.
```

<a id="sym-1967355"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96461 · prototype

```
PhysicalDeviceClusterAccelerationStructureFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator =(PhysicalDeviceClusterAccelerationStructureFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967356"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96464 · function

```
PhysicalDeviceClusterAccelerationStructureFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator =(VkPhysicalDeviceClusterAccelerationStructureFeaturesNV const & rhs)
```

Границы Ctags · строки 96464–96468

```
96466 Записывает в *this значение *reinterpret_cast<PhysicalDeviceClusterAccelerationStructureFeaturesNV const *>( &rhs )
96467 Возвращает *this
```

<a id="sym-1967357"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96471 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceClusterAccelerationStructureFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 96471–96475

```
96473 Записывает в pNext значение pNext_
96474 Возвращает *this
```

<a id="sym-1967358"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96477 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceClusterAccelerationStructureFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 96477–96481

```
96479 Записывает в pNext значение pNext_
96480 Возвращает std::move( *this )
```

<a id="sym-1967359"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::setClusterAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96483 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceClusterAccelerationStructureFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::setClusterAccelerationStructure(Bool32 clusterAccelerationStructure_)
```

Границы Ctags · строки 96483–96488

```
96486 Записывает в clusterAccelerationStructure значение clusterAccelerationStructure_
96487 Возвращает *this
```

<a id="sym-1967360"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::setClusterAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96490 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceClusterAccelerationStructureFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::setClusterAccelerationStructure(Bool32 clusterAccelerationStructure_)
```

Границы Ctags · строки 96490–96495

```
96493 Записывает в clusterAccelerationStructure значение clusterAccelerationStructure_
96494 Возвращает std::move( *this )
```

<a id="sym-1967361"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator VkPhysicalDeviceClusterAccelerationStructureFeaturesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96498 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator VkPhysicalDeviceClusterAccelerationStructureFeaturesNV const&() const
```

Границы Ctags · строки 96498–96501

```
96500 Возвращает *reinterpret_cast<const VkPhysicalDeviceClusterAccelerationStructureFeaturesNV *>( this )
```

<a id="sym-1967362"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator VkPhysicalDeviceClusterAccelerationStructureFeaturesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96503 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator VkPhysicalDeviceClusterAccelerationStructureFeaturesNV&()
```

Границы Ctags · строки 96503–96506

```
96505 Возвращает *reinterpret_cast<VkPhysicalDeviceClusterAccelerationStructureFeaturesNV *>( this )
```

<a id="sym-1967363"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator VkPhysicalDeviceClusterAccelerationStructureFeaturesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96508 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator VkPhysicalDeviceClusterAccelerationStructureFeaturesNV const*() const
```

Границы Ctags · строки 96508–96511

```
96510 Возвращает reinterpret_cast<const VkPhysicalDeviceClusterAccelerationStructureFeaturesNV *>( this )
```

<a id="sym-1967364"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator VkPhysicalDeviceClusterAccelerationStructureFeaturesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96513 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator VkPhysicalDeviceClusterAccelerationStructureFeaturesNV*()
```

Границы Ctags · строки 96513–96516

```
96515 Возвращает reinterpret_cast<VkPhysicalDeviceClusterAccelerationStructureFeaturesNV *>( this )
```

<a id="sym-1967365"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96519 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, clusterAccelerationStructure . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96519–96522

```
96521 Возвращает std::tie( sType, pNext, clusterAccelerationStructure )
```

<a id="sym-1967366"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96526 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator <=>(PhysicalDeviceClusterAccelerationStructureFeaturesNV const &) const
```

Явное объявление · строки 96526–96526

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967367"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96528 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator ==(PhysicalDeviceClusterAccelerationStructureFeaturesNV const & rhs) const
```

AST · строки 96528–96535

```
96530 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
96531   Возвращает this->reflect() == rhs.reflect()
96532   Ветка препроцессора — # else
96533     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( clusterAccelerationStructure == rhs.clusterAccelerationStructure )
```

<a id="sym-1967368"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96537 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV::operator !=(PhysicalDeviceClusterAccelerationStructureFeaturesNV const & rhs) const
```

AST · строки 96537–96540

```
96539 Возвращает !operator==( rhs )
```

<a id="sym-1967369"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::PhysicalDeviceClusterAccelerationStructurePropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96573 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::PhysicalDeviceClusterAccelerationStructurePropertiesNV(uint32_t maxVerticesPerCluster_={},uint32_t maxTrianglesPerCluster_={},uint32_t clusterScratchByteAlignment_={},uint32_t clusterByteAlignment_={},uint32_t clusterTemplateByteAlignment_={},uint32_t clusterBottomLevelByteAlignment_={},uint32_t clusterTemplateBoundsByteAlignment_={},uint32_t maxClusterGeometryIndex_={},void * pNext_=nullptr)
```

Границы Ctags · строки 96573–96592

```
96591 Пустое тело функции.
```

<a id="sym-1967370"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::PhysicalDeviceClusterAccelerationStructurePropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96594 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::PhysicalDeviceClusterAccelerationStructurePropertiesNV(PhysicalDeviceClusterAccelerationStructurePropertiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967371"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::PhysicalDeviceClusterAccelerationStructurePropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96597 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::PhysicalDeviceClusterAccelerationStructurePropertiesNV(VkPhysicalDeviceClusterAccelerationStructurePropertiesNV const & rhs)
```

AST · строки 96597–96600

```
96598 Инициализирует — : PhysicalDeviceClusterAccelerationStructurePropertiesNV( *reinterpret_cast<PhysicalDeviceClusterAccelerationStructurePropertiesNV const *>( &rhs ) )
96599 Пустое тело функции.
```

<a id="sym-1967372"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96603 · prototype

```
PhysicalDeviceClusterAccelerationStructurePropertiesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator =(PhysicalDeviceClusterAccelerationStructurePropertiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967373"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96607 · function

```
PhysicalDeviceClusterAccelerationStructurePropertiesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator =(VkPhysicalDeviceClusterAccelerationStructurePropertiesNV const & rhs)
```

AST · строки 96607–96611

```
96609 Записывает в *this значение *reinterpret_cast<PhysicalDeviceClusterAccelerationStructurePropertiesNV const *>( &rhs )
96610 Возвращает *this
```

<a id="sym-1967374"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator VkPhysicalDeviceClusterAccelerationStructurePropertiesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96613 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator VkPhysicalDeviceClusterAccelerationStructurePropertiesNV const&() const
```

Границы Ctags · строки 96613–96616

```
96615 Возвращает *reinterpret_cast<const VkPhysicalDeviceClusterAccelerationStructurePropertiesNV *>( this )
```

<a id="sym-1967375"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator VkPhysicalDeviceClusterAccelerationStructurePropertiesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96618 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator VkPhysicalDeviceClusterAccelerationStructurePropertiesNV&()
```

Границы Ctags · строки 96618–96621

```
96620 Возвращает *reinterpret_cast<VkPhysicalDeviceClusterAccelerationStructurePropertiesNV *>( this )
```

<a id="sym-1967376"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator VkPhysicalDeviceClusterAccelerationStructurePropertiesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96623 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator VkPhysicalDeviceClusterAccelerationStructurePropertiesNV const*() const
```

Границы Ctags · строки 96623–96626

```
96625 Возвращает reinterpret_cast<const VkPhysicalDeviceClusterAccelerationStructurePropertiesNV *>( this )
```

<a id="sym-1967377"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator VkPhysicalDeviceClusterAccelerationStructurePropertiesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96628 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator VkPhysicalDeviceClusterAccelerationStructurePropertiesNV*()
```

Границы Ctags · строки 96628–96631

```
96630 Возвращает reinterpret_cast<VkPhysicalDeviceClusterAccelerationStructurePropertiesNV *>( this )
```

<a id="sym-1967378"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96644 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxVerticesPerCluster, maxTrianglesPerCluster, clusterScratchByteAlignment, clusterByteAlignment, clusterTemplateByteAlignment, clusterBottomLevelByteAlignment, clusterTemplateBoundsByteAlignment, maxClusterGeometryIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96644–96656

```
96646 Возвращает std::tie( sType, pNext, maxVerticesPerCluster, maxTrianglesPerCluster, clusterScratchByteAlignment, clusterByteAlignment, clusterTemplateByteAlignment, clusterBottomLevelByteAlignment, clusterTemplateBoundsByteAlignment, maxClusterGeometryIndex )
```

<a id="sym-1967379"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96660 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator <=>(PhysicalDeviceClusterAccelerationStructurePropertiesNV const &) const
```

Явное объявление · строки 96660–96660

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967380"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96662 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator ==(PhysicalDeviceClusterAccelerationStructurePropertiesNV const & rhs) const
```

AST · строки 96662–96673

```
96664 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
96665   Возвращает this->reflect() == rhs.reflect()
96666   Ветка препроцессора — # else
96667     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( maxVerticesPerCluster == rhs.maxVerticesPerCluster ) && ( maxTrianglesPerCluster == rhs.maxTrianglesPerCluster ) && ( clusterScratchByteAlignment == rhs.clusterScratchByteAlignment ) && ( clusterByteAlignment == rhs.clusterByteAlignment ) && ( clusterTemplateByteAlignment == rhs.clusterTemplateByteAlignment ) && ( clusterBottomLevelByteAlignment == rhs.clusterBottomLevelByteAlignment ) && ( clusterTemplateBoundsByteAlignment == rhs.clusterTemplateBoundsByteAlignment ) && ( maxClusterGeometryIndex == rhs.maxClusterGeometryIndex )
```

<a id="sym-1967381"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96675 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV::operator !=(PhysicalDeviceClusterAccelerationStructurePropertiesNV const & rhs) const
```

AST · строки 96675–96678

```
96677 Возвращает !operator==( rhs )
```

<a id="sym-1967382"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96718 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI(Bool32 clustercullingShader_={},Bool32 multiviewClusterCullingShader_={},void * pNext_=nullptr)
```

Границы Ctags · строки 96718–96725

```
96724 Пустое тело функции.
```

<a id="sym-1967383"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96728 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI(PhysicalDeviceClusterCullingShaderFeaturesHUAWEI const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967384"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96730 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI(VkPhysicalDeviceClusterCullingShaderFeaturesHUAWEI const & rhs)
```

AST · строки 96730–96733

```
96731 Инициализирует — : PhysicalDeviceClusterCullingShaderFeaturesHUAWEI( *reinterpret_cast<PhysicalDeviceClusterCullingShaderFeaturesHUAWEI const *>( &rhs ) )
96732 Пустое тело функции.
```

<a id="sym-1967385"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96735 · prototype

```
PhysicalDeviceClusterCullingShaderFeaturesHUAWEI & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator =(PhysicalDeviceClusterCullingShaderFeaturesHUAWEI const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967386"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96738 · function

```
PhysicalDeviceClusterCullingShaderFeaturesHUAWEI & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator =(VkPhysicalDeviceClusterCullingShaderFeaturesHUAWEI const & rhs)
```

Границы Ctags · строки 96738–96742

```
96740 Записывает в *this значение *reinterpret_cast<PhysicalDeviceClusterCullingShaderFeaturesHUAWEI const *>( &rhs )
96741 Возвращает *this
```

<a id="sym-1967387"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96745 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceClusterCullingShaderFeaturesHUAWEI & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::setPNext(void * pNext_)
```

Границы Ctags · строки 96745–96749

```
96747 Записывает в pNext значение pNext_
96748 Возвращает *this
```

<a id="sym-1967388"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96751 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceClusterCullingShaderFeaturesHUAWEI && VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::setPNext(void * pNext_)
```

Границы Ctags · строки 96751–96755

```
96753 Записывает в pNext значение pNext_
96754 Возвращает std::move( *this )
```

<a id="sym-1967389"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::setClustercullingShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96757 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceClusterCullingShaderFeaturesHUAWEI & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::setClustercullingShader(Bool32 clustercullingShader_)
```

Границы Ctags · строки 96757–96761

```
96759 Записывает в clustercullingShader значение clustercullingShader_
96760 Возвращает *this
```

<a id="sym-1967390"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::setClustercullingShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96763 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceClusterCullingShaderFeaturesHUAWEI && VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::setClustercullingShader(Bool32 clustercullingShader_)
```

Границы Ctags · строки 96763–96767

```
96765 Записывает в clustercullingShader значение clustercullingShader_
96766 Возвращает std::move( *this )
```

<a id="sym-1967391"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::setMultiviewClusterCullingShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96769 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceClusterCullingShaderFeaturesHUAWEI & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::setMultiviewClusterCullingShader(Bool32 multiviewClusterCullingShader_)
```

Границы Ctags · строки 96769–96774

```
96772 Записывает в multiviewClusterCullingShader значение multiviewClusterCullingShader_
96773 Возвращает *this
```

<a id="sym-1967392"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::setMultiviewClusterCullingShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96776 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceClusterCullingShaderFeaturesHUAWEI && VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::setMultiviewClusterCullingShader(Bool32 multiviewClusterCullingShader_)
```

Границы Ctags · строки 96776–96781

```
96779 Записывает в multiviewClusterCullingShader значение multiviewClusterCullingShader_
96780 Возвращает std::move( *this )
```

<a id="sym-1967393"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderFeaturesHUAWEI const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96784 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderFeaturesHUAWEI const&() const
```

Границы Ctags · строки 96784–96787

```
96786 Возвращает *reinterpret_cast<const VkPhysicalDeviceClusterCullingShaderFeaturesHUAWEI *>( this )
```

<a id="sym-1967394"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderFeaturesHUAWEI&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96789 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderFeaturesHUAWEI&()
```

Границы Ctags · строки 96789–96792

```
96791 Возвращает *reinterpret_cast<VkPhysicalDeviceClusterCullingShaderFeaturesHUAWEI *>( this )
```

<a id="sym-1967395"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderFeaturesHUAWEI const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96794 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderFeaturesHUAWEI const*() const
```

Границы Ctags · строки 96794–96797

```
96796 Возвращает reinterpret_cast<const VkPhysicalDeviceClusterCullingShaderFeaturesHUAWEI *>( this )
```

<a id="sym-1967396"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderFeaturesHUAWEI*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96799 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderFeaturesHUAWEI*()
```

Границы Ctags · строки 96799–96802

```
96801 Возвращает reinterpret_cast<VkPhysicalDeviceClusterCullingShaderFeaturesHUAWEI *>( this )
```

<a id="sym-1967397"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96805 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, clustercullingShader, multiviewClusterCullingShader . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96805–96808

```
96807 Возвращает std::tie( sType, pNext, clustercullingShader, multiviewClusterCullingShader )
```

<a id="sym-1967398"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96812 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator <=>(PhysicalDeviceClusterCullingShaderFeaturesHUAWEI const &) const
```

Явное объявление · строки 96812–96812

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967399"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96814 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator ==(PhysicalDeviceClusterCullingShaderFeaturesHUAWEI const & rhs) const
```

AST · строки 96814–96822

```
96816 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
96817   Возвращает this->reflect() == rhs.reflect()
96818   Ветка препроцессора — # else
96819     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( clustercullingShader == rhs.clustercullingShader ) && ( multiviewClusterCullingShader == rhs.multiviewClusterCullingShader )
```

<a id="sym-1967400"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96824 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI::operator !=(PhysicalDeviceClusterCullingShaderFeaturesHUAWEI const & rhs) const
```

AST · строки 96824–96827

```
96826 Возвращает !operator==( rhs )
```

<a id="sym-1967401"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96861 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI(std::array<uint32_t,3> const & maxWorkGroupCount_={},std::array<uint32_t,3> const & maxWorkGroupSize_={},uint32_t maxOutputClusterCount_={},DeviceSize indirectBufferOffsetAlignment_={},void * pNext_=nullptr)
```

Границы Ctags · строки 96861–96872

```
96871 Пустое тело функции.
```

<a id="sym-1967402"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96875 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI(PhysicalDeviceClusterCullingShaderPropertiesHUAWEI const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967403"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96877 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI(VkPhysicalDeviceClusterCullingShaderPropertiesHUAWEI const & rhs)
```

AST · строки 96877–96880

```
96878 Инициализирует — : PhysicalDeviceClusterCullingShaderPropertiesHUAWEI( *reinterpret_cast<PhysicalDeviceClusterCullingShaderPropertiesHUAWEI const *>( &rhs ) )
96879 Пустое тело функции.
```

<a id="sym-1967404"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96883 · prototype

```
PhysicalDeviceClusterCullingShaderPropertiesHUAWEI & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator =(PhysicalDeviceClusterCullingShaderPropertiesHUAWEI const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967405"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96886 · function

```
PhysicalDeviceClusterCullingShaderPropertiesHUAWEI & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator =(VkPhysicalDeviceClusterCullingShaderPropertiesHUAWEI const & rhs)
```

Границы Ctags · строки 96886–96890

```
96888 Записывает в *this значение *reinterpret_cast<PhysicalDeviceClusterCullingShaderPropertiesHUAWEI const *>( &rhs )
96889 Возвращает *this
```

<a id="sym-1967406"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderPropertiesHUAWEI const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96892 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderPropertiesHUAWEI const&() const
```

Границы Ctags · строки 96892–96895

```
96894 Возвращает *reinterpret_cast<const VkPhysicalDeviceClusterCullingShaderPropertiesHUAWEI *>( this )
```

<a id="sym-1967407"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderPropertiesHUAWEI&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96897 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderPropertiesHUAWEI&()
```

Границы Ctags · строки 96897–96900

```
96899 Возвращает *reinterpret_cast<VkPhysicalDeviceClusterCullingShaderPropertiesHUAWEI *>( this )
```

<a id="sym-1967408"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderPropertiesHUAWEI const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96902 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderPropertiesHUAWEI const*() const
```

Границы Ctags · строки 96902–96905

```
96904 Возвращает reinterpret_cast<const VkPhysicalDeviceClusterCullingShaderPropertiesHUAWEI *>( this )
```

<a id="sym-1967409"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderPropertiesHUAWEI*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96907 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderPropertiesHUAWEI*()
```

Границы Ctags · строки 96907–96910

```
96909 Возвращает reinterpret_cast<VkPhysicalDeviceClusterCullingShaderPropertiesHUAWEI *>( this )
```

<a id="sym-1967410"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96919 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxWorkGroupCount, maxWorkGroupSize, maxOutputClusterCount, indirectBufferOffsetAlignment . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96919–96922

```
96921 Возвращает std::tie( sType, pNext, maxWorkGroupCount, maxWorkGroupSize, maxOutputClusterCount, indirectBufferOffsetAlignment )
```

<a id="sym-1967411"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96926 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator <=>(PhysicalDeviceClusterCullingShaderPropertiesHUAWEI const &) const
```

Явное объявление · строки 96926–96926

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967412"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96928 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator ==(PhysicalDeviceClusterCullingShaderPropertiesHUAWEI const & rhs) const
```

AST · строки 96928–96937

```
96930 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
96931   Возвращает this->reflect() == rhs.reflect()
96932   Ветка препроцессора — # else
96933     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( maxWorkGroupCount == rhs.maxWorkGroupCount ) && ( maxWorkGroupSize == rhs.maxWorkGroupSize ) && ( maxOutputClusterCount == rhs.maxOutputClusterCount ) && ( indirectBufferOffsetAlignment == rhs.indirectBufferOffsetAlignment )
```

<a id="sym-1967413"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96939 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI::operator !=(PhysicalDeviceClusterCullingShaderPropertiesHUAWEI const & rhs) const
```

AST · строки 96939–96942

```
96941 Возвращает !operator==( rhs )
```

<a id="sym-1967414"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96978 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI(Bool32 clusterShadingRate_={},void * pNext_=nullptr)
```

Границы Ctags · строки 96978–96982

```
96981 Пустое тело функции.
```

<a id="sym-1967415"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96985 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI(PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967416"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96987 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI(VkPhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI const & rhs)
```

AST · строки 96987–96990

```
96988 Инициализирует — : PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI( *reinterpret_cast<PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI const *>( &rhs ) )
96989 Пустое тело функции.
```

<a id="sym-1967417"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96993 · prototype

```
PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator =(PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967418"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 96996 · function

```
PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator =(VkPhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI const & rhs)
```

Границы Ctags · строки 96996–97000

```
96998 Записывает в *this значение *reinterpret_cast<PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI const *>( &rhs )
96999 Возвращает *this
```

<a id="sym-1967419"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97003 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::setPNext(void * pNext_)
```

Границы Ctags · строки 97003–97007

```
97005 Записывает в pNext значение pNext_
97006 Возвращает *this
```

<a id="sym-1967420"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97009 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI && VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::setPNext(void * pNext_)
```

Границы Ctags · строки 97009–97013

```
97011 Записывает в pNext значение pNext_
97012 Возвращает std::move( *this )
```

<a id="sym-1967421"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::setClusterShadingRate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97015 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI & VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::setClusterShadingRate(Bool32 clusterShadingRate_)
```

Границы Ctags · строки 97015–97019

```
97017 Записывает в clusterShadingRate значение clusterShadingRate_
97018 Возвращает *this
```

<a id="sym-1967422"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::setClusterShadingRate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97021 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI && VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::setClusterShadingRate(Bool32 clusterShadingRate_)
```

Границы Ctags · строки 97021–97025

```
97023 Записывает в clusterShadingRate значение clusterShadingRate_
97024 Возвращает std::move( *this )
```

<a id="sym-1967423"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97028 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI const&() const
```

Границы Ctags · строки 97028–97031

```
97030 Возвращает *reinterpret_cast<const VkPhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI *>( this )
```

<a id="sym-1967424"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97033 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI&()
```

Границы Ctags · строки 97033–97036

```
97035 Возвращает *reinterpret_cast<VkPhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI *>( this )
```

<a id="sym-1967425"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97038 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI const*() const
```

Границы Ctags · строки 97038–97041

```
97040 Возвращает reinterpret_cast<const VkPhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI *>( this )
```

<a id="sym-1967426"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97043 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator VkPhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI*()
```

Границы Ctags · строки 97043–97046

```
97045 Возвращает reinterpret_cast<VkPhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI *>( this )
```

<a id="sym-1967427"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97049 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, clusterShadingRate . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97049–97052

```
97051 Возвращает std::tie( sType, pNext, clusterShadingRate )
```

<a id="sym-1967428"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97056 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator <=>(PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI const &) const
```

Явное объявление · строки 97056–97056

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967429"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97058 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator ==(PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI const & rhs) const
```

AST · строки 97058–97065

```
97060 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
97061   Возвращает this->reflect() == rhs.reflect()
97062   Ветка препроцессора — # else
97063     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( clusterShadingRate == rhs.clusterShadingRate )
```

<a id="sym-1967430"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97067 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI::operator !=(PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI const & rhs) const
```

AST · строки 97067–97070

```
97069 Возвращает !operator==( rhs )
```

<a id="sym-1967431"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::PhysicalDeviceCoherentMemoryFeaturesAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97103 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::PhysicalDeviceCoherentMemoryFeaturesAMD(Bool32 deviceCoherentMemory_={},void * pNext_=nullptr)
```

Границы Ctags · строки 97103–97107

```
97106 Пустое тело функции.
```

<a id="sym-1967432"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::PhysicalDeviceCoherentMemoryFeaturesAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97109 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::PhysicalDeviceCoherentMemoryFeaturesAMD(PhysicalDeviceCoherentMemoryFeaturesAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967433"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::PhysicalDeviceCoherentMemoryFeaturesAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97111 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::PhysicalDeviceCoherentMemoryFeaturesAMD(VkPhysicalDeviceCoherentMemoryFeaturesAMD const & rhs)
```

AST · строки 97111–97114

```
97112 Инициализирует — : PhysicalDeviceCoherentMemoryFeaturesAMD( *reinterpret_cast<PhysicalDeviceCoherentMemoryFeaturesAMD const *>( &rhs ) )
97113 Пустое тело функции.
```

<a id="sym-1967434"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97116 · prototype

```
PhysicalDeviceCoherentMemoryFeaturesAMD & VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator =(PhysicalDeviceCoherentMemoryFeaturesAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967435"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97119 · function

```
PhysicalDeviceCoherentMemoryFeaturesAMD & VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator =(VkPhysicalDeviceCoherentMemoryFeaturesAMD const & rhs)
```

Границы Ctags · строки 97119–97123

```
97121 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCoherentMemoryFeaturesAMD const *>( &rhs )
97122 Возвращает *this
```

<a id="sym-1967436"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97126 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCoherentMemoryFeaturesAMD & VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::setPNext(void * pNext_)
```

Границы Ctags · строки 97126–97130

```
97128 Записывает в pNext значение pNext_
97129 Возвращает *this
```

<a id="sym-1967437"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97132 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCoherentMemoryFeaturesAMD && VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::setPNext(void * pNext_)
```

Границы Ctags · строки 97132–97136

```
97134 Записывает в pNext значение pNext_
97135 Возвращает std::move( *this )
```

<a id="sym-1967438"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::setDeviceCoherentMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97138 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCoherentMemoryFeaturesAMD & VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::setDeviceCoherentMemory(Bool32 deviceCoherentMemory_)
```

Границы Ctags · строки 97138–97142

```
97140 Записывает в deviceCoherentMemory значение deviceCoherentMemory_
97141 Возвращает *this
```

<a id="sym-1967439"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::setDeviceCoherentMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97144 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCoherentMemoryFeaturesAMD && VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::setDeviceCoherentMemory(Bool32 deviceCoherentMemory_)
```

Границы Ctags · строки 97144–97148

```
97146 Записывает в deviceCoherentMemory значение deviceCoherentMemory_
97147 Возвращает std::move( *this )
```

<a id="sym-1967440"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator VkPhysicalDeviceCoherentMemoryFeaturesAMD const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97151 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator VkPhysicalDeviceCoherentMemoryFeaturesAMD const&() const
```

Границы Ctags · строки 97151–97154

```
97153 Возвращает *reinterpret_cast<const VkPhysicalDeviceCoherentMemoryFeaturesAMD *>( this )
```

<a id="sym-1967441"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator VkPhysicalDeviceCoherentMemoryFeaturesAMD&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97156 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator VkPhysicalDeviceCoherentMemoryFeaturesAMD&()
```

Границы Ctags · строки 97156–97159

```
97158 Возвращает *reinterpret_cast<VkPhysicalDeviceCoherentMemoryFeaturesAMD *>( this )
```

<a id="sym-1967442"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator VkPhysicalDeviceCoherentMemoryFeaturesAMD const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97161 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator VkPhysicalDeviceCoherentMemoryFeaturesAMD const*() const
```

Границы Ctags · строки 97161–97164

```
97163 Возвращает reinterpret_cast<const VkPhysicalDeviceCoherentMemoryFeaturesAMD *>( this )
```

<a id="sym-1967443"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator VkPhysicalDeviceCoherentMemoryFeaturesAMD*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97166 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator VkPhysicalDeviceCoherentMemoryFeaturesAMD*()
```

Границы Ctags · строки 97166–97169

```
97168 Возвращает reinterpret_cast<VkPhysicalDeviceCoherentMemoryFeaturesAMD *>( this )
```

<a id="sym-1967444"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97172 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, deviceCoherentMemory . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97172–97175

```
97174 Возвращает std::tie( sType, pNext, deviceCoherentMemory )
```

<a id="sym-1967445"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97179 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator <=>(PhysicalDeviceCoherentMemoryFeaturesAMD const &) const
```

Явное объявление · строки 97179–97179

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967446"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97181 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator ==(PhysicalDeviceCoherentMemoryFeaturesAMD const & rhs) const
```

AST · строки 97181–97188

```
97183 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
97184   Возвращает this->reflect() == rhs.reflect()
97185   Ветка препроцессора — # else
97186     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( deviceCoherentMemory == rhs.deviceCoherentMemory )
```

<a id="sym-1967447"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97190 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD::operator !=(PhysicalDeviceCoherentMemoryFeaturesAMD const & rhs) const
```

AST · строки 97190–97193

```
97192 Возвращает !operator==( rhs )
```

<a id="sym-1967448"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::PhysicalDeviceColorWriteEnableFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97226 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::PhysicalDeviceColorWriteEnableFeaturesEXT(Bool32 colorWriteEnable_={},void * pNext_=nullptr)
```

Границы Ctags · строки 97226–97230

```
97229 Пустое тело функции.
```

<a id="sym-1967449"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::PhysicalDeviceColorWriteEnableFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97232 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::PhysicalDeviceColorWriteEnableFeaturesEXT(PhysicalDeviceColorWriteEnableFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967450"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::PhysicalDeviceColorWriteEnableFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97234 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::PhysicalDeviceColorWriteEnableFeaturesEXT(VkPhysicalDeviceColorWriteEnableFeaturesEXT const & rhs)
```

AST · строки 97234–97237

```
97235 Инициализирует — : PhysicalDeviceColorWriteEnableFeaturesEXT( *reinterpret_cast<PhysicalDeviceColorWriteEnableFeaturesEXT const *>( &rhs ) )
97236 Пустое тело функции.
```

<a id="sym-1967451"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97239 · prototype

```
PhysicalDeviceColorWriteEnableFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator =(PhysicalDeviceColorWriteEnableFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967452"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97242 · function

```
PhysicalDeviceColorWriteEnableFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator =(VkPhysicalDeviceColorWriteEnableFeaturesEXT const & rhs)
```

Границы Ctags · строки 97242–97246

```
97244 Записывает в *this значение *reinterpret_cast<PhysicalDeviceColorWriteEnableFeaturesEXT const *>( &rhs )
97245 Возвращает *this
```

<a id="sym-1967453"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97249 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceColorWriteEnableFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 97249–97253

```
97251 Записывает в pNext значение pNext_
97252 Возвращает *this
```

<a id="sym-1967454"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97255 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceColorWriteEnableFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 97255–97259

```
97257 Записывает в pNext значение pNext_
97258 Возвращает std::move( *this )
```

<a id="sym-1967455"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::setColorWriteEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97261 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceColorWriteEnableFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::setColorWriteEnable(Bool32 colorWriteEnable_)
```

Границы Ctags · строки 97261–97265

```
97263 Записывает в colorWriteEnable значение colorWriteEnable_
97264 Возвращает *this
```

<a id="sym-1967456"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::setColorWriteEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97267 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceColorWriteEnableFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::setColorWriteEnable(Bool32 colorWriteEnable_)
```

Границы Ctags · строки 97267–97271

```
97269 Записывает в colorWriteEnable значение colorWriteEnable_
97270 Возвращает std::move( *this )
```

<a id="sym-1967457"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator VkPhysicalDeviceColorWriteEnableFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97274 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator VkPhysicalDeviceColorWriteEnableFeaturesEXT const&() const
```

Границы Ctags · строки 97274–97277

```
97276 Возвращает *reinterpret_cast<const VkPhysicalDeviceColorWriteEnableFeaturesEXT *>( this )
```

<a id="sym-1967458"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator VkPhysicalDeviceColorWriteEnableFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97279 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator VkPhysicalDeviceColorWriteEnableFeaturesEXT&()
```

Границы Ctags · строки 97279–97282

```
97281 Возвращает *reinterpret_cast<VkPhysicalDeviceColorWriteEnableFeaturesEXT *>( this )
```

<a id="sym-1967459"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator VkPhysicalDeviceColorWriteEnableFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97284 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator VkPhysicalDeviceColorWriteEnableFeaturesEXT const*() const
```

Границы Ctags · строки 97284–97287

```
97286 Возвращает reinterpret_cast<const VkPhysicalDeviceColorWriteEnableFeaturesEXT *>( this )
```

<a id="sym-1967460"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator VkPhysicalDeviceColorWriteEnableFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97289 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator VkPhysicalDeviceColorWriteEnableFeaturesEXT*()
```

Границы Ctags · строки 97289–97292

```
97291 Возвращает reinterpret_cast<VkPhysicalDeviceColorWriteEnableFeaturesEXT *>( this )
```

<a id="sym-1967461"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97295 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, colorWriteEnable . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97295–97298

```
97297 Возвращает std::tie( sType, pNext, colorWriteEnable )
```

<a id="sym-1967462"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97302 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator <=>(PhysicalDeviceColorWriteEnableFeaturesEXT const &) const
```

Явное объявление · строки 97302–97302

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967463"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97304 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator ==(PhysicalDeviceColorWriteEnableFeaturesEXT const & rhs) const
```

AST · строки 97304–97311

```
97306 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
97307   Возвращает this->reflect() == rhs.reflect()
97308   Ветка препроцессора — # else
97309     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( colorWriteEnable == rhs.colorWriteEnable )
```

<a id="sym-1967464"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97313 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT::operator !=(PhysicalDeviceColorWriteEnableFeaturesEXT const & rhs) const
```

AST · строки 97313–97316

```
97315 Возвращает !operator==( rhs )
```

<a id="sym-1967465"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::PhysicalDeviceCommandBufferInheritanceFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97349 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::PhysicalDeviceCommandBufferInheritanceFeaturesNV(Bool32 commandBufferInheritance_={},void * pNext_=nullptr)
```

Границы Ctags · строки 97349–97353

```
97352 Пустое тело функции.
```

<a id="sym-1967466"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::PhysicalDeviceCommandBufferInheritanceFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97356 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::PhysicalDeviceCommandBufferInheritanceFeaturesNV(PhysicalDeviceCommandBufferInheritanceFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967467"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::PhysicalDeviceCommandBufferInheritanceFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97358 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::PhysicalDeviceCommandBufferInheritanceFeaturesNV(VkPhysicalDeviceCommandBufferInheritanceFeaturesNV const & rhs)
```

AST · строки 97358–97361

```
97359 Инициализирует — : PhysicalDeviceCommandBufferInheritanceFeaturesNV( *reinterpret_cast<PhysicalDeviceCommandBufferInheritanceFeaturesNV const *>( &rhs ) )
97360 Пустое тело функции.
```

<a id="sym-1967468"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97363 · prototype

```
PhysicalDeviceCommandBufferInheritanceFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator =(PhysicalDeviceCommandBufferInheritanceFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967469"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97366 · function

```
PhysicalDeviceCommandBufferInheritanceFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator =(VkPhysicalDeviceCommandBufferInheritanceFeaturesNV const & rhs)
```

Границы Ctags · строки 97366–97370

```
97368 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCommandBufferInheritanceFeaturesNV const *>( &rhs )
97369 Возвращает *this
```

<a id="sym-1967470"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97373 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCommandBufferInheritanceFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 97373–97377

```
97375 Записывает в pNext значение pNext_
97376 Возвращает *this
```

<a id="sym-1967471"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97379 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCommandBufferInheritanceFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 97379–97383

```
97381 Записывает в pNext значение pNext_
97382 Возвращает std::move( *this )
```

<a id="sym-1967472"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::setCommandBufferInheritance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97385 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCommandBufferInheritanceFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::setCommandBufferInheritance(Bool32 commandBufferInheritance_)
```

Границы Ctags · строки 97385–97390

```
97388 Записывает в commandBufferInheritance значение commandBufferInheritance_
97389 Возвращает *this
```

<a id="sym-1967473"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::setCommandBufferInheritance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97392 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCommandBufferInheritanceFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::setCommandBufferInheritance(Bool32 commandBufferInheritance_)
```

Границы Ctags · строки 97392–97397

```
97395 Записывает в commandBufferInheritance значение commandBufferInheritance_
97396 Возвращает std::move( *this )
```

<a id="sym-1967474"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator VkPhysicalDeviceCommandBufferInheritanceFeaturesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97400 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator VkPhysicalDeviceCommandBufferInheritanceFeaturesNV const&() const
```

Границы Ctags · строки 97400–97403

```
97402 Возвращает *reinterpret_cast<const VkPhysicalDeviceCommandBufferInheritanceFeaturesNV *>( this )
```

<a id="sym-1967475"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator VkPhysicalDeviceCommandBufferInheritanceFeaturesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97405 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator VkPhysicalDeviceCommandBufferInheritanceFeaturesNV&()
```

Границы Ctags · строки 97405–97408

```
97407 Возвращает *reinterpret_cast<VkPhysicalDeviceCommandBufferInheritanceFeaturesNV *>( this )
```

<a id="sym-1967476"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator VkPhysicalDeviceCommandBufferInheritanceFeaturesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97410 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator VkPhysicalDeviceCommandBufferInheritanceFeaturesNV const*() const
```

Границы Ctags · строки 97410–97413

```
97412 Возвращает reinterpret_cast<const VkPhysicalDeviceCommandBufferInheritanceFeaturesNV *>( this )
```

<a id="sym-1967477"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator VkPhysicalDeviceCommandBufferInheritanceFeaturesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97415 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator VkPhysicalDeviceCommandBufferInheritanceFeaturesNV*()
```

Границы Ctags · строки 97415–97418

```
97417 Возвращает reinterpret_cast<VkPhysicalDeviceCommandBufferInheritanceFeaturesNV *>( this )
```

<a id="sym-1967478"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97421 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, commandBufferInheritance . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97421–97424

```
97423 Возвращает std::tie( sType, pNext, commandBufferInheritance )
```

<a id="sym-1967479"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97428 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator <=>(PhysicalDeviceCommandBufferInheritanceFeaturesNV const &) const
```

Явное объявление · строки 97428–97428

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967480"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97430 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator ==(PhysicalDeviceCommandBufferInheritanceFeaturesNV const & rhs) const
```

AST · строки 97430–97437

```
97432 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
97433   Возвращает this->reflect() == rhs.reflect()
97434   Ветка препроцессора — # else
97435     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( commandBufferInheritance == rhs.commandBufferInheritance )
```

<a id="sym-1967481"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97439 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV::operator !=(PhysicalDeviceCommandBufferInheritanceFeaturesNV const & rhs) const
```

AST · строки 97439–97442

```
97441 Возвращает !operator==( rhs )
```

<a id="sym-1967482"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::PhysicalDeviceComputeOccupancyPriorityFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97475 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::PhysicalDeviceComputeOccupancyPriorityFeaturesNV(Bool32 computeOccupancyPriority_={},void * pNext_=nullptr)
```

Границы Ctags · строки 97475–97479

```
97478 Пустое тело функции.
```

<a id="sym-1967483"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::PhysicalDeviceComputeOccupancyPriorityFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97482 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::PhysicalDeviceComputeOccupancyPriorityFeaturesNV(PhysicalDeviceComputeOccupancyPriorityFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967484"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::PhysicalDeviceComputeOccupancyPriorityFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97484 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::PhysicalDeviceComputeOccupancyPriorityFeaturesNV(VkPhysicalDeviceComputeOccupancyPriorityFeaturesNV const & rhs)
```

AST · строки 97484–97487

```
97485 Инициализирует — : PhysicalDeviceComputeOccupancyPriorityFeaturesNV( *reinterpret_cast<PhysicalDeviceComputeOccupancyPriorityFeaturesNV const *>( &rhs ) )
97486 Пустое тело функции.
```

<a id="sym-1967485"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97489 · prototype

```
PhysicalDeviceComputeOccupancyPriorityFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator =(PhysicalDeviceComputeOccupancyPriorityFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967486"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97492 · function

```
PhysicalDeviceComputeOccupancyPriorityFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator =(VkPhysicalDeviceComputeOccupancyPriorityFeaturesNV const & rhs)
```

Границы Ctags · строки 97492–97496

```
97494 Записывает в *this значение *reinterpret_cast<PhysicalDeviceComputeOccupancyPriorityFeaturesNV const *>( &rhs )
97495 Возвращает *this
```

<a id="sym-1967487"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97499 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceComputeOccupancyPriorityFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 97499–97503

```
97501 Записывает в pNext значение pNext_
97502 Возвращает *this
```

<a id="sym-1967488"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97505 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceComputeOccupancyPriorityFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 97505–97509

```
97507 Записывает в pNext значение pNext_
97508 Возвращает std::move( *this )
```

<a id="sym-1967489"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::setComputeOccupancyPriority

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97511 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceComputeOccupancyPriorityFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::setComputeOccupancyPriority(Bool32 computeOccupancyPriority_)
```

Границы Ctags · строки 97511–97516

```
97514 Записывает в computeOccupancyPriority значение computeOccupancyPriority_
97515 Возвращает *this
```

<a id="sym-1967490"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::setComputeOccupancyPriority

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97518 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceComputeOccupancyPriorityFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::setComputeOccupancyPriority(Bool32 computeOccupancyPriority_)
```

Границы Ctags · строки 97518–97523

```
97521 Записывает в computeOccupancyPriority значение computeOccupancyPriority_
97522 Возвращает std::move( *this )
```

<a id="sym-1967491"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator VkPhysicalDeviceComputeOccupancyPriorityFeaturesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97526 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator VkPhysicalDeviceComputeOccupancyPriorityFeaturesNV const&() const
```

Границы Ctags · строки 97526–97529

```
97528 Возвращает *reinterpret_cast<const VkPhysicalDeviceComputeOccupancyPriorityFeaturesNV *>( this )
```

<a id="sym-1967492"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator VkPhysicalDeviceComputeOccupancyPriorityFeaturesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97531 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator VkPhysicalDeviceComputeOccupancyPriorityFeaturesNV&()
```

Границы Ctags · строки 97531–97534

```
97533 Возвращает *reinterpret_cast<VkPhysicalDeviceComputeOccupancyPriorityFeaturesNV *>( this )
```

<a id="sym-1967493"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator VkPhysicalDeviceComputeOccupancyPriorityFeaturesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97536 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator VkPhysicalDeviceComputeOccupancyPriorityFeaturesNV const*() const
```

Границы Ctags · строки 97536–97539

```
97538 Возвращает reinterpret_cast<const VkPhysicalDeviceComputeOccupancyPriorityFeaturesNV *>( this )
```

<a id="sym-1967494"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator VkPhysicalDeviceComputeOccupancyPriorityFeaturesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97541 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator VkPhysicalDeviceComputeOccupancyPriorityFeaturesNV*()
```

Границы Ctags · строки 97541–97544

```
97543 Возвращает reinterpret_cast<VkPhysicalDeviceComputeOccupancyPriorityFeaturesNV *>( this )
```

<a id="sym-1967495"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97547 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, computeOccupancyPriority . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97547–97550

```
97549 Возвращает std::tie( sType, pNext, computeOccupancyPriority )
```

<a id="sym-1967496"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97554 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator <=>(PhysicalDeviceComputeOccupancyPriorityFeaturesNV const &) const
```

Явное объявление · строки 97554–97554

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967497"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97556 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator ==(PhysicalDeviceComputeOccupancyPriorityFeaturesNV const & rhs) const
```

AST · строки 97556–97563

```
97558 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
97559   Возвращает this->reflect() == rhs.reflect()
97560   Ветка препроцессора — # else
97561     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( computeOccupancyPriority == rhs.computeOccupancyPriority )
```

<a id="sym-1967498"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97565 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV::operator !=(PhysicalDeviceComputeOccupancyPriorityFeaturesNV const & rhs) const
```

AST · строки 97565–97568

```
97567 Возвращает !operator==( rhs )
```

<a id="sym-1967499"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::PhysicalDeviceComputeShaderDerivativesFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97601 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::PhysicalDeviceComputeShaderDerivativesFeaturesKHR(Bool32 computeDerivativeGroupQuads_={},Bool32 computeDerivativeGroupLinear_={},void * pNext_=nullptr)
```

Границы Ctags · строки 97601–97608

```
97607 Пустое тело функции.
```

<a id="sym-1967500"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::PhysicalDeviceComputeShaderDerivativesFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97611 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::PhysicalDeviceComputeShaderDerivativesFeaturesKHR(PhysicalDeviceComputeShaderDerivativesFeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967501"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::PhysicalDeviceComputeShaderDerivativesFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97613 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::PhysicalDeviceComputeShaderDerivativesFeaturesKHR(VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR const & rhs)
```

AST · строки 97613–97616

```
97614 Инициализирует — : PhysicalDeviceComputeShaderDerivativesFeaturesKHR( *reinterpret_cast<PhysicalDeviceComputeShaderDerivativesFeaturesKHR const *>( &rhs ) )
97615 Пустое тело функции.
```

<a id="sym-1967502"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97619 · prototype

```
PhysicalDeviceComputeShaderDerivativesFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator =(PhysicalDeviceComputeShaderDerivativesFeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967503"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97622 · function

```
PhysicalDeviceComputeShaderDerivativesFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator =(VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR const & rhs)
```

Границы Ctags · строки 97622–97626

```
97624 Записывает в *this значение *reinterpret_cast<PhysicalDeviceComputeShaderDerivativesFeaturesKHR const *>( &rhs )
97625 Возвращает *this
```

<a id="sym-1967504"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97629 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceComputeShaderDerivativesFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 97629–97633

```
97631 Записывает в pNext значение pNext_
97632 Возвращает *this
```

<a id="sym-1967505"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97635 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceComputeShaderDerivativesFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 97635–97639

```
97637 Записывает в pNext значение pNext_
97638 Возвращает std::move( *this )
```

<a id="sym-1967506"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::setComputeDerivativeGroupQuads

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97641 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceComputeShaderDerivativesFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::setComputeDerivativeGroupQuads(Bool32 computeDerivativeGroupQuads_)
```

Границы Ctags · строки 97641–97646

```
97644 Записывает в computeDerivativeGroupQuads значение computeDerivativeGroupQuads_
97645 Возвращает *this
```

<a id="sym-1967507"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::setComputeDerivativeGroupQuads

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97648 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceComputeShaderDerivativesFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::setComputeDerivativeGroupQuads(Bool32 computeDerivativeGroupQuads_)
```

Границы Ctags · строки 97648–97653

```
97651 Записывает в computeDerivativeGroupQuads значение computeDerivativeGroupQuads_
97652 Возвращает std::move( *this )
```

<a id="sym-1967508"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::setComputeDerivativeGroupLinear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97655 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceComputeShaderDerivativesFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::setComputeDerivativeGroupLinear(Bool32 computeDerivativeGroupLinear_)
```

Границы Ctags · строки 97655–97660

```
97658 Записывает в computeDerivativeGroupLinear значение computeDerivativeGroupLinear_
97659 Возвращает *this
```

<a id="sym-1967509"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::setComputeDerivativeGroupLinear

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97662 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceComputeShaderDerivativesFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::setComputeDerivativeGroupLinear(Bool32 computeDerivativeGroupLinear_)
```

Границы Ctags · строки 97662–97667

```
97665 Записывает в computeDerivativeGroupLinear значение computeDerivativeGroupLinear_
97666 Возвращает std::move( *this )
```

<a id="sym-1967510"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97670 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR const&() const
```

Границы Ctags · строки 97670–97673

```
97672 Возвращает *reinterpret_cast<const VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR *>( this )
```

<a id="sym-1967511"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97675 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR&()
```

Границы Ctags · строки 97675–97678

```
97677 Возвращает *reinterpret_cast<VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR *>( this )
```

<a id="sym-1967512"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97680 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR const*() const
```

Границы Ctags · строки 97680–97683

```
97682 Возвращает reinterpret_cast<const VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR *>( this )
```

<a id="sym-1967513"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97685 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR*()
```

Границы Ctags · строки 97685–97688

```
97687 Возвращает reinterpret_cast<VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR *>( this )
```

<a id="sym-1967514"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97691 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, computeDerivativeGroupQuads, computeDerivativeGroupLinear . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97691–97694

```
97693 Возвращает std::tie( sType, pNext, computeDerivativeGroupQuads, computeDerivativeGroupLinear )
```

<a id="sym-1967515"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97698 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator <=>(PhysicalDeviceComputeShaderDerivativesFeaturesKHR const &) const
```

Явное объявление · строки 97698–97698

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967516"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97700 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator ==(PhysicalDeviceComputeShaderDerivativesFeaturesKHR const & rhs) const
```

AST · строки 97700–97708

```
97702 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
97703   Возвращает this->reflect() == rhs.reflect()
97704   Ветка препроцессора — # else
97705     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( computeDerivativeGroupQuads == rhs.computeDerivativeGroupQuads ) && ( computeDerivativeGroupLinear == rhs.computeDerivativeGroupLinear )
```

<a id="sym-1967517"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97710 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR::operator !=(PhysicalDeviceComputeShaderDerivativesFeaturesKHR const & rhs) const
```

AST · строки 97710–97713

```
97712 Возвращает !operator==( rhs )
```

<a id="sym-1967518"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::PhysicalDeviceComputeShaderDerivativesPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97749 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::PhysicalDeviceComputeShaderDerivativesPropertiesKHR(Bool32 meshAndTaskShaderDerivatives_={},void * pNext_=nullptr)
```

Границы Ctags · строки 97749–97754

```
97753 Пустое тело функции.
```

<a id="sym-1967519"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::PhysicalDeviceComputeShaderDerivativesPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97757 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::PhysicalDeviceComputeShaderDerivativesPropertiesKHR(PhysicalDeviceComputeShaderDerivativesPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967520"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::PhysicalDeviceComputeShaderDerivativesPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97759 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::PhysicalDeviceComputeShaderDerivativesPropertiesKHR(VkPhysicalDeviceComputeShaderDerivativesPropertiesKHR const & rhs)
```

AST · строки 97759–97762

```
97760 Инициализирует — : PhysicalDeviceComputeShaderDerivativesPropertiesKHR( *reinterpret_cast<PhysicalDeviceComputeShaderDerivativesPropertiesKHR const *>( &rhs ) )
97761 Пустое тело функции.
```

<a id="sym-1967521"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97765 · prototype

```
PhysicalDeviceComputeShaderDerivativesPropertiesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator =(PhysicalDeviceComputeShaderDerivativesPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967522"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97768 · function

```
PhysicalDeviceComputeShaderDerivativesPropertiesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator =(VkPhysicalDeviceComputeShaderDerivativesPropertiesKHR const & rhs)
```

Границы Ctags · строки 97768–97772

```
97770 Записывает в *this значение *reinterpret_cast<PhysicalDeviceComputeShaderDerivativesPropertiesKHR const *>( &rhs )
97771 Возвращает *this
```

<a id="sym-1967523"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator VkPhysicalDeviceComputeShaderDerivativesPropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97774 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator VkPhysicalDeviceComputeShaderDerivativesPropertiesKHR const&() const
```

Границы Ctags · строки 97774–97777

```
97776 Возвращает *reinterpret_cast<const VkPhysicalDeviceComputeShaderDerivativesPropertiesKHR *>( this )
```

<a id="sym-1967524"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator VkPhysicalDeviceComputeShaderDerivativesPropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97779 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator VkPhysicalDeviceComputeShaderDerivativesPropertiesKHR&()
```

Границы Ctags · строки 97779–97782

```
97781 Возвращает *reinterpret_cast<VkPhysicalDeviceComputeShaderDerivativesPropertiesKHR *>( this )
```

<a id="sym-1967525"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator VkPhysicalDeviceComputeShaderDerivativesPropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97784 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator VkPhysicalDeviceComputeShaderDerivativesPropertiesKHR const*() const
```

Границы Ctags · строки 97784–97787

```
97786 Возвращает reinterpret_cast<const VkPhysicalDeviceComputeShaderDerivativesPropertiesKHR *>( this )
```

<a id="sym-1967526"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator VkPhysicalDeviceComputeShaderDerivativesPropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97789 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator VkPhysicalDeviceComputeShaderDerivativesPropertiesKHR*()
```

Границы Ctags · строки 97789–97792

```
97791 Возвращает reinterpret_cast<VkPhysicalDeviceComputeShaderDerivativesPropertiesKHR *>( this )
```

<a id="sym-1967527"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97795 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, meshAndTaskShaderDerivatives . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97795–97798

```
97797 Возвращает std::tie( sType, pNext, meshAndTaskShaderDerivatives )
```

<a id="sym-1967528"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97802 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator <=>(PhysicalDeviceComputeShaderDerivativesPropertiesKHR const &) const
```

Явное объявление · строки 97802–97802

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967529"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97804 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator ==(PhysicalDeviceComputeShaderDerivativesPropertiesKHR const & rhs) const
```

AST · строки 97804–97811

```
97806 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
97807   Возвращает this->reflect() == rhs.reflect()
97808   Ветка препроцессора — # else
97809     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( meshAndTaskShaderDerivatives == rhs.meshAndTaskShaderDerivatives )
```

<a id="sym-1967530"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97813 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR::operator !=(PhysicalDeviceComputeShaderDerivativesPropertiesKHR const & rhs) const
```

AST · строки 97813–97816

```
97815 Возвращает !operator==( rhs )
```

<a id="sym-1967531"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::PhysicalDeviceConditionalRenderingFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97849 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::PhysicalDeviceConditionalRenderingFeaturesEXT(Bool32 conditionalRendering_={},Bool32 inheritedConditionalRendering_={},void * pNext_=nullptr)
```

Границы Ctags · строки 97849–97856

```
97855 Пустое тело функции.
```

<a id="sym-1967532"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::PhysicalDeviceConditionalRenderingFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97859 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::PhysicalDeviceConditionalRenderingFeaturesEXT(PhysicalDeviceConditionalRenderingFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967533"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::PhysicalDeviceConditionalRenderingFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97861 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::PhysicalDeviceConditionalRenderingFeaturesEXT(VkPhysicalDeviceConditionalRenderingFeaturesEXT const & rhs)
```

AST · строки 97861–97864

```
97862 Инициализирует — : PhysicalDeviceConditionalRenderingFeaturesEXT( *reinterpret_cast<PhysicalDeviceConditionalRenderingFeaturesEXT const *>( &rhs ) )
97863 Пустое тело функции.
```

<a id="sym-1967534"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97866 · prototype

```
PhysicalDeviceConditionalRenderingFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator =(PhysicalDeviceConditionalRenderingFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967535"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97869 · function

```
PhysicalDeviceConditionalRenderingFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator =(VkPhysicalDeviceConditionalRenderingFeaturesEXT const & rhs)
```

Границы Ctags · строки 97869–97873

```
97871 Записывает в *this значение *reinterpret_cast<PhysicalDeviceConditionalRenderingFeaturesEXT const *>( &rhs )
97872 Возвращает *this
```

<a id="sym-1967536"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97876 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceConditionalRenderingFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 97876–97880

```
97878 Записывает в pNext значение pNext_
97879 Возвращает *this
```

<a id="sym-1967537"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97882 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceConditionalRenderingFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 97882–97886

```
97884 Записывает в pNext значение pNext_
97885 Возвращает std::move( *this )
```

<a id="sym-1967538"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::setConditionalRendering

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97888 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceConditionalRenderingFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::setConditionalRendering(Bool32 conditionalRendering_)
```

Границы Ctags · строки 97888–97892

```
97890 Записывает в conditionalRendering значение conditionalRendering_
97891 Возвращает *this
```

<a id="sym-1967539"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::setConditionalRendering

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97894 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceConditionalRenderingFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::setConditionalRendering(Bool32 conditionalRendering_)
```

Границы Ctags · строки 97894–97898

```
97896 Записывает в conditionalRendering значение conditionalRendering_
97897 Возвращает std::move( *this )
```

<a id="sym-1967540"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::setInheritedConditionalRendering

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97900 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceConditionalRenderingFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::setInheritedConditionalRendering(Bool32 inheritedConditionalRendering_)
```

Границы Ctags · строки 97900–97905

```
97903 Записывает в inheritedConditionalRendering значение inheritedConditionalRendering_
97904 Возвращает *this
```

<a id="sym-1967541"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::setInheritedConditionalRendering

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97907 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceConditionalRenderingFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::setInheritedConditionalRendering(Bool32 inheritedConditionalRendering_)
```

Границы Ctags · строки 97907–97912

```
97910 Записывает в inheritedConditionalRendering значение inheritedConditionalRendering_
97911 Возвращает std::move( *this )
```

<a id="sym-1967542"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator VkPhysicalDeviceConditionalRenderingFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97915 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator VkPhysicalDeviceConditionalRenderingFeaturesEXT const&() const
```

Границы Ctags · строки 97915–97918

```
97917 Возвращает *reinterpret_cast<const VkPhysicalDeviceConditionalRenderingFeaturesEXT *>( this )
```

<a id="sym-1967543"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator VkPhysicalDeviceConditionalRenderingFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97920 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator VkPhysicalDeviceConditionalRenderingFeaturesEXT&()
```

Границы Ctags · строки 97920–97923

```
97922 Возвращает *reinterpret_cast<VkPhysicalDeviceConditionalRenderingFeaturesEXT *>( this )
```

<a id="sym-1967544"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator VkPhysicalDeviceConditionalRenderingFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97925 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator VkPhysicalDeviceConditionalRenderingFeaturesEXT const*() const
```

Границы Ctags · строки 97925–97928

```
97927 Возвращает reinterpret_cast<const VkPhysicalDeviceConditionalRenderingFeaturesEXT *>( this )
```

<a id="sym-1967545"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator VkPhysicalDeviceConditionalRenderingFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97930 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator VkPhysicalDeviceConditionalRenderingFeaturesEXT*()
```

Границы Ctags · строки 97930–97933

```
97932 Возвращает reinterpret_cast<VkPhysicalDeviceConditionalRenderingFeaturesEXT *>( this )
```

<a id="sym-1967546"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97936 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, conditionalRendering, inheritedConditionalRendering . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97936–97939

```
97938 Возвращает std::tie( sType, pNext, conditionalRendering, inheritedConditionalRendering )
```

<a id="sym-1967547"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97943 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator <=>(PhysicalDeviceConditionalRenderingFeaturesEXT const &) const
```

Явное объявление · строки 97943–97943

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967548"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97945 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator ==(PhysicalDeviceConditionalRenderingFeaturesEXT const & rhs) const
```

AST · строки 97945–97953

```
97947 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
97948   Возвращает this->reflect() == rhs.reflect()
97949   Ветка препроцессора — # else
97950     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( conditionalRendering == rhs.conditionalRendering ) && ( inheritedConditionalRendering == rhs.inheritedConditionalRendering )
```

<a id="sym-1967549"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97955 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT::operator !=(PhysicalDeviceConditionalRenderingFeaturesEXT const & rhs) const
```

AST · строки 97955–97958

```
97957 Возвращает !operator==( rhs )
```

<a id="sym-1967550"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::PhysicalDeviceConservativeRasterizationPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 97992 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::PhysicalDeviceConservativeRasterizationPropertiesEXT(float primitiveOverestimationSize_={},float maxExtraPrimitiveOverestimationSize_={},float extraPrimitiveOverestimationSizeGranularity_={},Bool32 primitiveUnderestimation_={},Bool32 conservativePointAndLineRasterization_={},Bool32 degenerateTrianglesRasterized_={},Bool32 degenerateLinesRasterized_={},Bool32 fullyCoveredFragmentShaderInputVariable_={},Bool32 conservativeRasterizationPostDepthCoverage_={},void * pNext_=nullptr)
```

Границы Ctags · строки 97992–98013

```
98012 Пустое тело функции.
```

<a id="sym-1967551"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::PhysicalDeviceConservativeRasterizationPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98016 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::PhysicalDeviceConservativeRasterizationPropertiesEXT(PhysicalDeviceConservativeRasterizationPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967552"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::PhysicalDeviceConservativeRasterizationPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98018 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::PhysicalDeviceConservativeRasterizationPropertiesEXT(VkPhysicalDeviceConservativeRasterizationPropertiesEXT const & rhs)
```

AST · строки 98018–98021

```
98019 Инициализирует — : PhysicalDeviceConservativeRasterizationPropertiesEXT( *reinterpret_cast<PhysicalDeviceConservativeRasterizationPropertiesEXT const *>( &rhs ) )
98020 Пустое тело функции.
```

<a id="sym-1967553"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98024 · prototype

```
PhysicalDeviceConservativeRasterizationPropertiesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator =(PhysicalDeviceConservativeRasterizationPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967554"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98027 · function

```
PhysicalDeviceConservativeRasterizationPropertiesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator =(VkPhysicalDeviceConservativeRasterizationPropertiesEXT const & rhs)
```

Границы Ctags · строки 98027–98031

```
98029 Записывает в *this значение *reinterpret_cast<PhysicalDeviceConservativeRasterizationPropertiesEXT const *>( &rhs )
98030 Возвращает *this
```

<a id="sym-1967555"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator VkPhysicalDeviceConservativeRasterizationPropertiesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98033 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator VkPhysicalDeviceConservativeRasterizationPropertiesEXT const&() const
```

Границы Ctags · строки 98033–98036

```
98035 Возвращает *reinterpret_cast<const VkPhysicalDeviceConservativeRasterizationPropertiesEXT *>( this )
```

<a id="sym-1967556"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator VkPhysicalDeviceConservativeRasterizationPropertiesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98038 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator VkPhysicalDeviceConservativeRasterizationPropertiesEXT&()
```

Границы Ctags · строки 98038–98041

```
98040 Возвращает *reinterpret_cast<VkPhysicalDeviceConservativeRasterizationPropertiesEXT *>( this )
```

<a id="sym-1967557"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator VkPhysicalDeviceConservativeRasterizationPropertiesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98043 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator VkPhysicalDeviceConservativeRasterizationPropertiesEXT const*() const
```

Границы Ctags · строки 98043–98046

```
98045 Возвращает reinterpret_cast<const VkPhysicalDeviceConservativeRasterizationPropertiesEXT *>( this )
```

<a id="sym-1967558"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator VkPhysicalDeviceConservativeRasterizationPropertiesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98048 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator VkPhysicalDeviceConservativeRasterizationPropertiesEXT*()
```

Границы Ctags · строки 98048–98051

```
98050 Возвращает reinterpret_cast<VkPhysicalDeviceConservativeRasterizationPropertiesEXT *>( this )
```

<a id="sym-1967559"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98065 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, primitiveOverestimationSize, maxExtraPrimitiveOverestimationSize, extraPrimitiveOverestimationSizeGranularity, primitiveUnderestimation, conservativePointAndLineRasterization, degenerateTrianglesRasterized, degenerateLinesRasterized, fullyCoveredFragmentShaderInputVariable, conservativeRasterizationPostDepthCoverage . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98065–98078

```
98067 Возвращает std::tie( sType, pNext, primitiveOverestimationSize, maxExtraPrimitiveOverestimationSize, extraPrimitiveOverestimationSizeGranularity, primitiveUnderestimation, conservativePointAndLineRasterization, degenerateTrianglesRasterized, degenerateLinesRasterized, fullyCoveredFragmentShaderInputVariable, conservativeRasterizationPostDepthCoverage )
```

<a id="sym-1967560"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98082 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator <=>(PhysicalDeviceConservativeRasterizationPropertiesEXT const &) const
```

Явное объявление · строки 98082–98082

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967561"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98084 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator ==(PhysicalDeviceConservativeRasterizationPropertiesEXT const & rhs) const
```

AST · строки 98084–98098

```
98086 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
98087   Возвращает this->reflect() == rhs.reflect()
98088   Ветка препроцессора — # else
98089     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( primitiveOverestimationSize == rhs.primitiveOverestimationSize ) && ( maxExtraPrimitiveOverestimationSize == rhs.maxExtraPrimitiveOverestimationSize ) && ( extraPrimitiveOverestimationSizeGranularity == rhs.extraPrimitiveOverestimationSizeGranularity ) && ( primitiveUnderestimation == rhs.primitiveUnderestimation ) && ( conservativePointAndLineRasterization == rhs.conservativePointAndLineRasterization ) && ( degenerateTrianglesRasterized == rhs.degenerateTrianglesRasterized ) && ( degenerateLinesRasterized == rhs.degenerateLinesRasterized ) && ( fullyCoveredFragmentShaderInputVariable == rhs.fullyCoveredFragmentShaderInputVariable ) && ( conservativeRasterizationPostDepthCoverage == rhs.conservativeRasterizationPostDepthCoverage )
```

<a id="sym-1967562"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98100 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT::operator !=(PhysicalDeviceConservativeRasterizationPropertiesEXT const & rhs) const
```

AST · строки 98100–98103

```
98102 Возвращает !operator==( rhs )
```

<a id="sym-1967563"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::PhysicalDeviceCooperativeMatrix2FeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98144 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::PhysicalDeviceCooperativeMatrix2FeaturesNV(Bool32 cooperativeMatrixWorkgroupScope_={},Bool32 cooperativeMatrixFlexibleDimensions_={},Bool32 cooperativeMatrixReductions_={},Bool32 cooperativeMatrixConversions_={},Bool32 cooperativeMatrixPerElementOperations_={},Bool32 cooperativeMatrixTensorAddressing_={},Bool32 cooperativeMatrixBlockLoads_={},void * pNext_=nullptr)
```

Границы Ctags · строки 98144–98161

```
98160 Пустое тело функции.
```

<a id="sym-1967564"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::PhysicalDeviceCooperativeMatrix2FeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98163 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::PhysicalDeviceCooperativeMatrix2FeaturesNV(PhysicalDeviceCooperativeMatrix2FeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967565"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::PhysicalDeviceCooperativeMatrix2FeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98165 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::PhysicalDeviceCooperativeMatrix2FeaturesNV(VkPhysicalDeviceCooperativeMatrix2FeaturesNV const & rhs)
```

AST · строки 98165–98168

```
98166 Инициализирует — : PhysicalDeviceCooperativeMatrix2FeaturesNV( *reinterpret_cast<PhysicalDeviceCooperativeMatrix2FeaturesNV const *>( &rhs ) )
98167 Пустое тело функции.
```

<a id="sym-1967566"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98170 · prototype

```
PhysicalDeviceCooperativeMatrix2FeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator =(PhysicalDeviceCooperativeMatrix2FeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967567"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98173 · function

```
PhysicalDeviceCooperativeMatrix2FeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator =(VkPhysicalDeviceCooperativeMatrix2FeaturesNV const & rhs)
```

Границы Ctags · строки 98173–98177

```
98175 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCooperativeMatrix2FeaturesNV const *>( &rhs )
98176 Возвращает *this
```

<a id="sym-1967568"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98180 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrix2FeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 98180–98184

```
98182 Записывает в pNext значение pNext_
98183 Возвращает *this
```

<a id="sym-1967569"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98186 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrix2FeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 98186–98190

```
98188 Записывает в pNext значение pNext_
98189 Возвращает std::move( *this )
```

<a id="sym-1967570"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixWorkgroupScope

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98192 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrix2FeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixWorkgroupScope(Bool32 cooperativeMatrixWorkgroupScope_)
```

Границы Ctags · строки 98192–98197

```
98195 Записывает в cooperativeMatrixWorkgroupScope значение cooperativeMatrixWorkgroupScope_
98196 Возвращает *this
```

<a id="sym-1967571"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixWorkgroupScope

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98199 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrix2FeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixWorkgroupScope(Bool32 cooperativeMatrixWorkgroupScope_)
```

Границы Ctags · строки 98199–98204

```
98202 Записывает в cooperativeMatrixWorkgroupScope значение cooperativeMatrixWorkgroupScope_
98203 Возвращает std::move( *this )
```

<a id="sym-1967572"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixFlexibleDimensions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98206 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrix2FeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixFlexibleDimensions(Bool32 cooperativeMatrixFlexibleDimensions_)
```

Границы Ctags · строки 98206–98211

```
98209 Записывает в cooperativeMatrixFlexibleDimensions значение cooperativeMatrixFlexibleDimensions_
98210 Возвращает *this
```

<a id="sym-1967573"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixFlexibleDimensions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98214 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrix2FeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixFlexibleDimensions(Bool32 cooperativeMatrixFlexibleDimensions_)
```

AST · строки 98214–98219

```
98217 Записывает в cooperativeMatrixFlexibleDimensions значение cooperativeMatrixFlexibleDimensions_
98218 Возвращает std::move( *this )
```

<a id="sym-1967574"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixReductions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98221 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrix2FeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixReductions(Bool32 cooperativeMatrixReductions_)
```

Границы Ctags · строки 98221–98226

```
98224 Записывает в cooperativeMatrixReductions значение cooperativeMatrixReductions_
98225 Возвращает *this
```

<a id="sym-1967575"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixReductions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98228 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrix2FeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixReductions(Bool32 cooperativeMatrixReductions_)
```

Границы Ctags · строки 98228–98233

```
98231 Записывает в cooperativeMatrixReductions значение cooperativeMatrixReductions_
98232 Возвращает std::move( *this )
```

<a id="sym-1967576"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixConversions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98235 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrix2FeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixConversions(Bool32 cooperativeMatrixConversions_)
```

Границы Ctags · строки 98235–98240

```
98238 Записывает в cooperativeMatrixConversions значение cooperativeMatrixConversions_
98239 Возвращает *this
```

<a id="sym-1967577"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixConversions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98242 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrix2FeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixConversions(Bool32 cooperativeMatrixConversions_)
```

Границы Ctags · строки 98242–98247

```
98245 Записывает в cooperativeMatrixConversions значение cooperativeMatrixConversions_
98246 Возвращает std::move( *this )
```

<a id="sym-1967578"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixPerElementOperations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98250 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrix2FeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixPerElementOperations(Bool32 cooperativeMatrixPerElementOperations_)
```

AST · строки 98250–98255

```
98253 Записывает в cooperativeMatrixPerElementOperations значение cooperativeMatrixPerElementOperations_
98254 Возвращает *this
```

<a id="sym-1967579"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixPerElementOperations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98258 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrix2FeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixPerElementOperations(Bool32 cooperativeMatrixPerElementOperations_)
```

AST · строки 98258–98263

```
98261 Записывает в cooperativeMatrixPerElementOperations значение cooperativeMatrixPerElementOperations_
98262 Возвращает std::move( *this )
```

<a id="sym-1967580"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixTensorAddressing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98265 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrix2FeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixTensorAddressing(Bool32 cooperativeMatrixTensorAddressing_)
```

Границы Ctags · строки 98265–98270

```
98268 Записывает в cooperativeMatrixTensorAddressing значение cooperativeMatrixTensorAddressing_
98269 Возвращает *this
```

<a id="sym-1967581"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixTensorAddressing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98272 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrix2FeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixTensorAddressing(Bool32 cooperativeMatrixTensorAddressing_)
```

Границы Ctags · строки 98272–98277

```
98275 Записывает в cooperativeMatrixTensorAddressing значение cooperativeMatrixTensorAddressing_
98276 Возвращает std::move( *this )
```

<a id="sym-1967582"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixBlockLoads

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98279 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrix2FeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixBlockLoads(Bool32 cooperativeMatrixBlockLoads_)
```

Границы Ctags · строки 98279–98284

```
98282 Записывает в cooperativeMatrixBlockLoads значение cooperativeMatrixBlockLoads_
98283 Возвращает *this
```

<a id="sym-1967583"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixBlockLoads

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98286 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrix2FeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::setCooperativeMatrixBlockLoads(Bool32 cooperativeMatrixBlockLoads_)
```

Границы Ctags · строки 98286–98291

```
98289 Записывает в cooperativeMatrixBlockLoads значение cooperativeMatrixBlockLoads_
98290 Возвращает std::move( *this )
```

<a id="sym-1967584"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator VkPhysicalDeviceCooperativeMatrix2FeaturesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98294 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator VkPhysicalDeviceCooperativeMatrix2FeaturesNV const&() const
```

Границы Ctags · строки 98294–98297

```
98296 Возвращает *reinterpret_cast<const VkPhysicalDeviceCooperativeMatrix2FeaturesNV *>( this )
```

<a id="sym-1967585"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator VkPhysicalDeviceCooperativeMatrix2FeaturesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98299 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator VkPhysicalDeviceCooperativeMatrix2FeaturesNV&()
```

Границы Ctags · строки 98299–98302

```
98301 Возвращает *reinterpret_cast<VkPhysicalDeviceCooperativeMatrix2FeaturesNV *>( this )
```

<a id="sym-1967586"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator VkPhysicalDeviceCooperativeMatrix2FeaturesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98304 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator VkPhysicalDeviceCooperativeMatrix2FeaturesNV const*() const
```

Границы Ctags · строки 98304–98307

```
98306 Возвращает reinterpret_cast<const VkPhysicalDeviceCooperativeMatrix2FeaturesNV *>( this )
```

<a id="sym-1967587"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator VkPhysicalDeviceCooperativeMatrix2FeaturesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98309 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator VkPhysicalDeviceCooperativeMatrix2FeaturesNV*()
```

Границы Ctags · строки 98309–98312

```
98311 Возвращает reinterpret_cast<VkPhysicalDeviceCooperativeMatrix2FeaturesNV *>( this )
```

<a id="sym-1967588"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98324 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, cooperativeMatrixWorkgroupScope, cooperativeMatrixFlexibleDimensions, cooperativeMatrixReductions, cooperativeMatrixConversions, cooperativeMatrixPerElementOperations, cooperativeMatrixTensorAddressing, cooperativeMatrixBlockLoads . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98324–98335

```
98326 Возвращает std::tie( sType, pNext, cooperativeMatrixWorkgroupScope, cooperativeMatrixFlexibleDimensions, cooperativeMatrixReductions, cooperativeMatrixConversions, cooperativeMatrixPerElementOperations, cooperativeMatrixTensorAddressing, cooperativeMatrixBlockLoads )
```

<a id="sym-1967589"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98339 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator <=>(PhysicalDeviceCooperativeMatrix2FeaturesNV const &) const
```

Явное объявление · строки 98339–98339

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967590"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98341 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator ==(PhysicalDeviceCooperativeMatrix2FeaturesNV const & rhs) const
```

AST · строки 98341–98353

```
98343 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
98344   Возвращает this->reflect() == rhs.reflect()
98345   Ветка препроцессора — # else
98346     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( cooperativeMatrixWorkgroupScope == rhs.cooperativeMatrixWorkgroupScope ) && ( cooperativeMatrixFlexibleDimensions == rhs.cooperativeMatrixFlexibleDimensions ) && ( cooperativeMatrixReductions == rhs.cooperativeMatrixReductions ) && ( cooperativeMatrixConversions == rhs.cooperativeMatrixConversions ) && ( cooperativeMatrixPerElementOperations == rhs.cooperativeMatrixPerElementOperations ) && ( cooperativeMatrixTensorAddressing == rhs.cooperativeMatrixTensorAddressing ) && ( cooperativeMatrixBlockLoads == rhs.cooperativeMatrixBlockLoads )
```

<a id="sym-1967591"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98355 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV::operator !=(PhysicalDeviceCooperativeMatrix2FeaturesNV const & rhs) const
```

AST · строки 98355–98358

```
98357 Возвращает !operator==( rhs )
```

<a id="sym-1967592"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::PhysicalDeviceCooperativeMatrix2PropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98397 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::PhysicalDeviceCooperativeMatrix2PropertiesNV(uint32_t cooperativeMatrixWorkgroupScopeMaxWorkgroupSize_={},uint32_t cooperativeMatrixFlexibleDimensionsMaxDimension_={},uint32_t cooperativeMatrixWorkgroupScopeReservedSharedMemory_={},void * pNext_=nullptr)
```

Границы Ctags · строки 98397–98406

```
98405 Пустое тело функции.
```

<a id="sym-1967593"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::PhysicalDeviceCooperativeMatrix2PropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98408 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::PhysicalDeviceCooperativeMatrix2PropertiesNV(PhysicalDeviceCooperativeMatrix2PropertiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967594"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::PhysicalDeviceCooperativeMatrix2PropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98410 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::PhysicalDeviceCooperativeMatrix2PropertiesNV(VkPhysicalDeviceCooperativeMatrix2PropertiesNV const & rhs)
```

AST · строки 98410–98413

```
98411 Инициализирует — : PhysicalDeviceCooperativeMatrix2PropertiesNV( *reinterpret_cast<PhysicalDeviceCooperativeMatrix2PropertiesNV const *>( &rhs ) )
98412 Пустое тело функции.
```

<a id="sym-1967595"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98415 · prototype

```
PhysicalDeviceCooperativeMatrix2PropertiesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator =(PhysicalDeviceCooperativeMatrix2PropertiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967596"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98418 · function

```
PhysicalDeviceCooperativeMatrix2PropertiesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator =(VkPhysicalDeviceCooperativeMatrix2PropertiesNV const & rhs)
```

Границы Ctags · строки 98418–98422

```
98420 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCooperativeMatrix2PropertiesNV const *>( &rhs )
98421 Возвращает *this
```

<a id="sym-1967597"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator VkPhysicalDeviceCooperativeMatrix2PropertiesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98424 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator VkPhysicalDeviceCooperativeMatrix2PropertiesNV const&() const
```

Границы Ctags · строки 98424–98427

```
98426 Возвращает *reinterpret_cast<const VkPhysicalDeviceCooperativeMatrix2PropertiesNV *>( this )
```

<a id="sym-1967598"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator VkPhysicalDeviceCooperativeMatrix2PropertiesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98429 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator VkPhysicalDeviceCooperativeMatrix2PropertiesNV&()
```

Границы Ctags · строки 98429–98432

```
98431 Возвращает *reinterpret_cast<VkPhysicalDeviceCooperativeMatrix2PropertiesNV *>( this )
```

<a id="sym-1967599"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator VkPhysicalDeviceCooperativeMatrix2PropertiesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98434 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator VkPhysicalDeviceCooperativeMatrix2PropertiesNV const*() const
```

Границы Ctags · строки 98434–98437

```
98436 Возвращает reinterpret_cast<const VkPhysicalDeviceCooperativeMatrix2PropertiesNV *>( this )
```

<a id="sym-1967600"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator VkPhysicalDeviceCooperativeMatrix2PropertiesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98439 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator VkPhysicalDeviceCooperativeMatrix2PropertiesNV*()
```

Границы Ctags · строки 98439–98442

```
98441 Возвращает reinterpret_cast<VkPhysicalDeviceCooperativeMatrix2PropertiesNV *>( this )
```

<a id="sym-1967601"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98445 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, cooperativeMatrixWorkgroupScopeMaxWorkgroupSize, cooperativeMatrixFlexibleDimensionsMaxDimension, cooperativeMatrixWorkgroupScopeReservedSharedMemory . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98445–98452

```
98447 Возвращает std::tie( sType, pNext, cooperativeMatrixWorkgroupScopeMaxWorkgroupSize, cooperativeMatrixFlexibleDimensionsMaxDimension, cooperativeMatrixWorkgroupScopeReservedSharedMemory )
```

<a id="sym-1967602"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98456 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator <=>(PhysicalDeviceCooperativeMatrix2PropertiesNV const &) const
```

Явное объявление · строки 98456–98456

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967603"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98458 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator ==(PhysicalDeviceCooperativeMatrix2PropertiesNV const & rhs) const
```

AST · строки 98458–98468

```
98460 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
98461   Возвращает this->reflect() == rhs.reflect()
98462   Ветка препроцессора — # else
98463     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( cooperativeMatrixWorkgroupScopeMaxWorkgroupSize == rhs.cooperativeMatrixWorkgroupScopeMaxWorkgroupSize ) && ( cooperativeMatrixFlexibleDimensionsMaxDimension == rhs.cooperativeMatrixFlexibleDimensionsMaxDimension ) && ( cooperativeMatrixWorkgroupScopeReservedSharedMemory == rhs.cooperativeMatrixWorkgroupScopeReservedSharedMemory )
```

<a id="sym-1967604"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98470 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV::operator !=(PhysicalDeviceCooperativeMatrix2PropertiesNV const & rhs) const
```

AST · строки 98470–98473

```
98472 Возвращает !operator==( rhs )
```

<a id="sym-1967605"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::PhysicalDeviceCooperativeMatrixFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98508 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::PhysicalDeviceCooperativeMatrixFeaturesKHR(Bool32 cooperativeMatrix_={},Bool32 cooperativeMatrixRobustBufferAccess_={},void * pNext_=nullptr)
```

Границы Ctags · строки 98508–98515

```
98514 Пустое тело функции.
```

<a id="sym-1967606"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::PhysicalDeviceCooperativeMatrixFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98517 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::PhysicalDeviceCooperativeMatrixFeaturesKHR(PhysicalDeviceCooperativeMatrixFeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967607"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::PhysicalDeviceCooperativeMatrixFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98519 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::PhysicalDeviceCooperativeMatrixFeaturesKHR(VkPhysicalDeviceCooperativeMatrixFeaturesKHR const & rhs)
```

AST · строки 98519–98522

```
98520 Инициализирует — : PhysicalDeviceCooperativeMatrixFeaturesKHR( *reinterpret_cast<PhysicalDeviceCooperativeMatrixFeaturesKHR const *>( &rhs ) )
98521 Пустое тело функции.
```

<a id="sym-1967608"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98524 · prototype

```
PhysicalDeviceCooperativeMatrixFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator =(PhysicalDeviceCooperativeMatrixFeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967609"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98527 · function

```
PhysicalDeviceCooperativeMatrixFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator =(VkPhysicalDeviceCooperativeMatrixFeaturesKHR const & rhs)
```

Границы Ctags · строки 98527–98531

```
98529 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCooperativeMatrixFeaturesKHR const *>( &rhs )
98530 Возвращает *this
```

<a id="sym-1967610"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98534 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrixFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 98534–98538

```
98536 Записывает в pNext значение pNext_
98537 Возвращает *this
```

<a id="sym-1967611"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98540 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrixFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 98540–98544

```
98542 Записывает в pNext значение pNext_
98543 Возвращает std::move( *this )
```

<a id="sym-1967612"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::setCooperativeMatrix

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98546 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrixFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::setCooperativeMatrix(Bool32 cooperativeMatrix_)
```

Границы Ctags · строки 98546–98550

```
98548 Записывает в cooperativeMatrix значение cooperativeMatrix_
98549 Возвращает *this
```

<a id="sym-1967613"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::setCooperativeMatrix

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98552 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrixFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::setCooperativeMatrix(Bool32 cooperativeMatrix_)
```

Границы Ctags · строки 98552–98556

```
98554 Записывает в cooperativeMatrix значение cooperativeMatrix_
98555 Возвращает std::move( *this )
```

<a id="sym-1967614"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::setCooperativeMatrixRobustBufferAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98558 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrixFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::setCooperativeMatrixRobustBufferAccess(Bool32 cooperativeMatrixRobustBufferAccess_)
```

Границы Ctags · строки 98558–98563

```
98561 Записывает в cooperativeMatrixRobustBufferAccess значение cooperativeMatrixRobustBufferAccess_
98562 Возвращает *this
```

<a id="sym-1967615"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::setCooperativeMatrixRobustBufferAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98566 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrixFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::setCooperativeMatrixRobustBufferAccess(Bool32 cooperativeMatrixRobustBufferAccess_)
```

AST · строки 98566–98571

```
98569 Записывает в cooperativeMatrixRobustBufferAccess значение cooperativeMatrixRobustBufferAccess_
98570 Возвращает std::move( *this )
```

<a id="sym-1967616"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator VkPhysicalDeviceCooperativeMatrixFeaturesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98574 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator VkPhysicalDeviceCooperativeMatrixFeaturesKHR const&() const
```

Границы Ctags · строки 98574–98577

```
98576 Возвращает *reinterpret_cast<const VkPhysicalDeviceCooperativeMatrixFeaturesKHR *>( this )
```

<a id="sym-1967617"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator VkPhysicalDeviceCooperativeMatrixFeaturesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98579 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator VkPhysicalDeviceCooperativeMatrixFeaturesKHR&()
```

Границы Ctags · строки 98579–98582

```
98581 Возвращает *reinterpret_cast<VkPhysicalDeviceCooperativeMatrixFeaturesKHR *>( this )
```

<a id="sym-1967618"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator VkPhysicalDeviceCooperativeMatrixFeaturesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98584 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator VkPhysicalDeviceCooperativeMatrixFeaturesKHR const*() const
```

Границы Ctags · строки 98584–98587

```
98586 Возвращает reinterpret_cast<const VkPhysicalDeviceCooperativeMatrixFeaturesKHR *>( this )
```

<a id="sym-1967619"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator VkPhysicalDeviceCooperativeMatrixFeaturesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98589 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator VkPhysicalDeviceCooperativeMatrixFeaturesKHR*()
```

Границы Ctags · строки 98589–98592

```
98591 Возвращает reinterpret_cast<VkPhysicalDeviceCooperativeMatrixFeaturesKHR *>( this )
```

<a id="sym-1967620"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98595 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, cooperativeMatrix, cooperativeMatrixRobustBufferAccess . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98595–98598

```
98597 Возвращает std::tie( sType, pNext, cooperativeMatrix, cooperativeMatrixRobustBufferAccess )
```

<a id="sym-1967621"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98602 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator <=>(PhysicalDeviceCooperativeMatrixFeaturesKHR const &) const
```

Явное объявление · строки 98602–98602

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967622"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98604 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator ==(PhysicalDeviceCooperativeMatrixFeaturesKHR const & rhs) const
```

AST · строки 98604–98612

```
98606 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
98607   Возвращает this->reflect() == rhs.reflect()
98608   Ветка препроцессора — # else
98609     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( cooperativeMatrix == rhs.cooperativeMatrix ) && ( cooperativeMatrixRobustBufferAccess == rhs.cooperativeMatrixRobustBufferAccess )
```

<a id="sym-1967623"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98614 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR::operator !=(PhysicalDeviceCooperativeMatrixFeaturesKHR const & rhs) const
```

AST · строки 98614–98617

```
98616 Возвращает !operator==( rhs )
```

<a id="sym-1967624"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::PhysicalDeviceCooperativeMatrixFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98651 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::PhysicalDeviceCooperativeMatrixFeaturesNV(Bool32 cooperativeMatrix_={},Bool32 cooperativeMatrixRobustBufferAccess_={},void * pNext_=nullptr)
```

Границы Ctags · строки 98651–98658

```
98657 Пустое тело функции.
```

<a id="sym-1967625"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::PhysicalDeviceCooperativeMatrixFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98660 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::PhysicalDeviceCooperativeMatrixFeaturesNV(PhysicalDeviceCooperativeMatrixFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967626"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::PhysicalDeviceCooperativeMatrixFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98662 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::PhysicalDeviceCooperativeMatrixFeaturesNV(VkPhysicalDeviceCooperativeMatrixFeaturesNV const & rhs)
```

AST · строки 98662–98665

```
98663 Инициализирует — : PhysicalDeviceCooperativeMatrixFeaturesNV( *reinterpret_cast<PhysicalDeviceCooperativeMatrixFeaturesNV const *>( &rhs ) )
98664 Пустое тело функции.
```

<a id="sym-1967627"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98667 · prototype

```
PhysicalDeviceCooperativeMatrixFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator =(PhysicalDeviceCooperativeMatrixFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967628"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98670 · function

```
PhysicalDeviceCooperativeMatrixFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator =(VkPhysicalDeviceCooperativeMatrixFeaturesNV const & rhs)
```

Границы Ctags · строки 98670–98674

```
98672 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCooperativeMatrixFeaturesNV const *>( &rhs )
98673 Возвращает *this
```

<a id="sym-1967629"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98677 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrixFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 98677–98681

```
98679 Записывает в pNext значение pNext_
98680 Возвращает *this
```

<a id="sym-1967630"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98683 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrixFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 98683–98687

```
98685 Записывает в pNext значение pNext_
98686 Возвращает std::move( *this )
```

<a id="sym-1967631"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::setCooperativeMatrix

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98689 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrixFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::setCooperativeMatrix(Bool32 cooperativeMatrix_)
```

Границы Ctags · строки 98689–98693

```
98691 Записывает в cooperativeMatrix значение cooperativeMatrix_
98692 Возвращает *this
```

<a id="sym-1967632"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::setCooperativeMatrix

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98695 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrixFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::setCooperativeMatrix(Bool32 cooperativeMatrix_)
```

Границы Ctags · строки 98695–98699

```
98697 Записывает в cooperativeMatrix значение cooperativeMatrix_
98698 Возвращает std::move( *this )
```

<a id="sym-1967633"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::setCooperativeMatrixRobustBufferAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98701 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrixFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::setCooperativeMatrixRobustBufferAccess(Bool32 cooperativeMatrixRobustBufferAccess_)
```

Границы Ctags · строки 98701–98706

```
98704 Записывает в cooperativeMatrixRobustBufferAccess значение cooperativeMatrixRobustBufferAccess_
98705 Возвращает *this
```

<a id="sym-1967634"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::setCooperativeMatrixRobustBufferAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98709 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeMatrixFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::setCooperativeMatrixRobustBufferAccess(Bool32 cooperativeMatrixRobustBufferAccess_)
```

AST · строки 98709–98714

```
98712 Записывает в cooperativeMatrixRobustBufferAccess значение cooperativeMatrixRobustBufferAccess_
98713 Возвращает std::move( *this )
```

<a id="sym-1967635"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator VkPhysicalDeviceCooperativeMatrixFeaturesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98717 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator VkPhysicalDeviceCooperativeMatrixFeaturesNV const&() const
```

Границы Ctags · строки 98717–98720

```
98719 Возвращает *reinterpret_cast<const VkPhysicalDeviceCooperativeMatrixFeaturesNV *>( this )
```

<a id="sym-1967636"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator VkPhysicalDeviceCooperativeMatrixFeaturesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98722 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator VkPhysicalDeviceCooperativeMatrixFeaturesNV&()
```

Границы Ctags · строки 98722–98725

```
98724 Возвращает *reinterpret_cast<VkPhysicalDeviceCooperativeMatrixFeaturesNV *>( this )
```

<a id="sym-1967637"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator VkPhysicalDeviceCooperativeMatrixFeaturesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98727 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator VkPhysicalDeviceCooperativeMatrixFeaturesNV const*() const
```

Границы Ctags · строки 98727–98730

```
98729 Возвращает reinterpret_cast<const VkPhysicalDeviceCooperativeMatrixFeaturesNV *>( this )
```

<a id="sym-1967638"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator VkPhysicalDeviceCooperativeMatrixFeaturesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98732 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator VkPhysicalDeviceCooperativeMatrixFeaturesNV*()
```

Границы Ctags · строки 98732–98735

```
98734 Возвращает reinterpret_cast<VkPhysicalDeviceCooperativeMatrixFeaturesNV *>( this )
```

<a id="sym-1967639"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98738 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, cooperativeMatrix, cooperativeMatrixRobustBufferAccess . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98738–98741

```
98740 Возвращает std::tie( sType, pNext, cooperativeMatrix, cooperativeMatrixRobustBufferAccess )
```

<a id="sym-1967640"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98745 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator <=>(PhysicalDeviceCooperativeMatrixFeaturesNV const &) const
```

Явное объявление · строки 98745–98745

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967641"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98747 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator ==(PhysicalDeviceCooperativeMatrixFeaturesNV const & rhs) const
```

AST · строки 98747–98755

```
98749 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
98750   Возвращает this->reflect() == rhs.reflect()
98751   Ветка препроцессора — # else
98752     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( cooperativeMatrix == rhs.cooperativeMatrix ) && ( cooperativeMatrixRobustBufferAccess == rhs.cooperativeMatrixRobustBufferAccess )
```

<a id="sym-1967642"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98757 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV::operator !=(PhysicalDeviceCooperativeMatrixFeaturesNV const & rhs) const
```

AST · строки 98757–98760

```
98759 Возвращает !operator==( rhs )
```

<a id="sym-1967643"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::PhysicalDeviceCooperativeMatrixPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98794 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::PhysicalDeviceCooperativeMatrixPropertiesKHR(ShaderStageFlags cooperativeMatrixSupportedStages_={},void * pNext_=nullptr)
```

Границы Ctags · строки 98794–98799

```
98798 Пустое тело функции.
```

<a id="sym-1967644"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::PhysicalDeviceCooperativeMatrixPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98801 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::PhysicalDeviceCooperativeMatrixPropertiesKHR(PhysicalDeviceCooperativeMatrixPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967645"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::PhysicalDeviceCooperativeMatrixPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98803 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::PhysicalDeviceCooperativeMatrixPropertiesKHR(VkPhysicalDeviceCooperativeMatrixPropertiesKHR const & rhs)
```

AST · строки 98803–98806

```
98804 Инициализирует — : PhysicalDeviceCooperativeMatrixPropertiesKHR( *reinterpret_cast<PhysicalDeviceCooperativeMatrixPropertiesKHR const *>( &rhs ) )
98805 Пустое тело функции.
```

<a id="sym-1967646"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98808 · prototype

```
PhysicalDeviceCooperativeMatrixPropertiesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator =(PhysicalDeviceCooperativeMatrixPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967647"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98811 · function

```
PhysicalDeviceCooperativeMatrixPropertiesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator =(VkPhysicalDeviceCooperativeMatrixPropertiesKHR const & rhs)
```

Границы Ctags · строки 98811–98815

```
98813 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCooperativeMatrixPropertiesKHR const *>( &rhs )
98814 Возвращает *this
```

<a id="sym-1967648"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator VkPhysicalDeviceCooperativeMatrixPropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98817 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator VkPhysicalDeviceCooperativeMatrixPropertiesKHR const&() const
```

Границы Ctags · строки 98817–98820

```
98819 Возвращает *reinterpret_cast<const VkPhysicalDeviceCooperativeMatrixPropertiesKHR *>( this )
```

<a id="sym-1967649"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator VkPhysicalDeviceCooperativeMatrixPropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98822 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator VkPhysicalDeviceCooperativeMatrixPropertiesKHR&()
```

Границы Ctags · строки 98822–98825

```
98824 Возвращает *reinterpret_cast<VkPhysicalDeviceCooperativeMatrixPropertiesKHR *>( this )
```

<a id="sym-1967650"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator VkPhysicalDeviceCooperativeMatrixPropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98827 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator VkPhysicalDeviceCooperativeMatrixPropertiesKHR const*() const
```

Границы Ctags · строки 98827–98830

```
98829 Возвращает reinterpret_cast<const VkPhysicalDeviceCooperativeMatrixPropertiesKHR *>( this )
```

<a id="sym-1967651"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator VkPhysicalDeviceCooperativeMatrixPropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98832 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator VkPhysicalDeviceCooperativeMatrixPropertiesKHR*()
```

Границы Ctags · строки 98832–98835

```
98834 Возвращает reinterpret_cast<VkPhysicalDeviceCooperativeMatrixPropertiesKHR *>( this )
```

<a id="sym-1967652"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98838 · function

```
std::tuple<StructureType const &,void * const &,ShaderStageFlags const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, cooperativeMatrixSupportedStages . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98838–98841

```
98840 Возвращает std::tie( sType, pNext, cooperativeMatrixSupportedStages )
```

<a id="sym-1967653"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98845 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator <=>(PhysicalDeviceCooperativeMatrixPropertiesKHR const &) const
```

Явное объявление · строки 98845–98845

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967654"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98847 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator ==(PhysicalDeviceCooperativeMatrixPropertiesKHR const & rhs) const
```

AST · строки 98847–98854

```
98849 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
98850   Возвращает this->reflect() == rhs.reflect()
98851   Ветка препроцессора — # else
98852     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( cooperativeMatrixSupportedStages == rhs.cooperativeMatrixSupportedStages )
```

<a id="sym-1967655"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98856 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR::operator !=(PhysicalDeviceCooperativeMatrixPropertiesKHR const & rhs) const
```

AST · строки 98856–98859

```
98858 Возвращает !operator==( rhs )
```

<a id="sym-1967656"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::PhysicalDeviceCooperativeMatrixPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98892 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::PhysicalDeviceCooperativeMatrixPropertiesNV(ShaderStageFlags cooperativeMatrixSupportedStages_={},void * pNext_=nullptr)
```

Границы Ctags · строки 98892–98897

```
98896 Пустое тело функции.
```

<a id="sym-1967657"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::PhysicalDeviceCooperativeMatrixPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98899 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::PhysicalDeviceCooperativeMatrixPropertiesNV(PhysicalDeviceCooperativeMatrixPropertiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967658"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::PhysicalDeviceCooperativeMatrixPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98901 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::PhysicalDeviceCooperativeMatrixPropertiesNV(VkPhysicalDeviceCooperativeMatrixPropertiesNV const & rhs)
```

AST · строки 98901–98904

```
98902 Инициализирует — : PhysicalDeviceCooperativeMatrixPropertiesNV( *reinterpret_cast<PhysicalDeviceCooperativeMatrixPropertiesNV const *>( &rhs ) )
98903 Пустое тело функции.
```

<a id="sym-1967659"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98906 · prototype

```
PhysicalDeviceCooperativeMatrixPropertiesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator =(PhysicalDeviceCooperativeMatrixPropertiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967660"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98909 · function

```
PhysicalDeviceCooperativeMatrixPropertiesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator =(VkPhysicalDeviceCooperativeMatrixPropertiesNV const & rhs)
```

Границы Ctags · строки 98909–98913

```
98911 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCooperativeMatrixPropertiesNV const *>( &rhs )
98912 Возвращает *this
```

<a id="sym-1967661"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator VkPhysicalDeviceCooperativeMatrixPropertiesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98915 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator VkPhysicalDeviceCooperativeMatrixPropertiesNV const&() const
```

Границы Ctags · строки 98915–98918

```
98917 Возвращает *reinterpret_cast<const VkPhysicalDeviceCooperativeMatrixPropertiesNV *>( this )
```

<a id="sym-1967662"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator VkPhysicalDeviceCooperativeMatrixPropertiesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98920 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator VkPhysicalDeviceCooperativeMatrixPropertiesNV&()
```

Границы Ctags · строки 98920–98923

```
98922 Возвращает *reinterpret_cast<VkPhysicalDeviceCooperativeMatrixPropertiesNV *>( this )
```

<a id="sym-1967663"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator VkPhysicalDeviceCooperativeMatrixPropertiesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98925 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator VkPhysicalDeviceCooperativeMatrixPropertiesNV const*() const
```

Границы Ctags · строки 98925–98928

```
98927 Возвращает reinterpret_cast<const VkPhysicalDeviceCooperativeMatrixPropertiesNV *>( this )
```

<a id="sym-1967664"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator VkPhysicalDeviceCooperativeMatrixPropertiesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98930 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator VkPhysicalDeviceCooperativeMatrixPropertiesNV*()
```

Границы Ctags · строки 98930–98933

```
98932 Возвращает reinterpret_cast<VkPhysicalDeviceCooperativeMatrixPropertiesNV *>( this )
```

<a id="sym-1967665"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98936 · function

```
std::tuple<StructureType const &,void * const &,ShaderStageFlags const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, cooperativeMatrixSupportedStages . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98936–98939

```
98938 Возвращает std::tie( sType, pNext, cooperativeMatrixSupportedStages )
```

<a id="sym-1967666"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98943 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator <=>(PhysicalDeviceCooperativeMatrixPropertiesNV const &) const
```

Явное объявление · строки 98943–98943

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967667"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98945 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator ==(PhysicalDeviceCooperativeMatrixPropertiesNV const & rhs) const
```

AST · строки 98945–98952

```
98947 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
98948   Возвращает this->reflect() == rhs.reflect()
98949   Ветка препроцессора — # else
98950     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( cooperativeMatrixSupportedStages == rhs.cooperativeMatrixSupportedStages )
```

<a id="sym-1967668"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98954 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV::operator !=(PhysicalDeviceCooperativeMatrixPropertiesNV const & rhs) const
```

AST · строки 98954–98957

```
98956 Возвращает !operator==( rhs )
```

<a id="sym-1967669"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::PhysicalDeviceCooperativeVectorFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98990 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::PhysicalDeviceCooperativeVectorFeaturesNV(Bool32 cooperativeVector_={},Bool32 cooperativeVectorTraining_={},void * pNext_=nullptr)
```

Границы Ctags · строки 98990–98997

```
98996 Пустое тело функции.
```

<a id="sym-1967670"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::PhysicalDeviceCooperativeVectorFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 98999 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::PhysicalDeviceCooperativeVectorFeaturesNV(PhysicalDeviceCooperativeVectorFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967671"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::PhysicalDeviceCooperativeVectorFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99001 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::PhysicalDeviceCooperativeVectorFeaturesNV(VkPhysicalDeviceCooperativeVectorFeaturesNV const & rhs)
```

AST · строки 99001–99004

```
99002 Инициализирует — : PhysicalDeviceCooperativeVectorFeaturesNV( *reinterpret_cast<PhysicalDeviceCooperativeVectorFeaturesNV const *>( &rhs ) )
99003 Пустое тело функции.
```

<a id="sym-1967672"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99006 · prototype

```
PhysicalDeviceCooperativeVectorFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator =(PhysicalDeviceCooperativeVectorFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967673"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99009 · function

```
PhysicalDeviceCooperativeVectorFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator =(VkPhysicalDeviceCooperativeVectorFeaturesNV const & rhs)
```

Границы Ctags · строки 99009–99013

```
99011 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCooperativeVectorFeaturesNV const *>( &rhs )
99012 Возвращает *this
```

<a id="sym-1967674"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99016 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeVectorFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 99016–99020

```
99018 Записывает в pNext значение pNext_
99019 Возвращает *this
```

<a id="sym-1967675"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99022 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeVectorFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 99022–99026

```
99024 Записывает в pNext значение pNext_
99025 Возвращает std::move( *this )
```

<a id="sym-1967676"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::setCooperativeVector

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99028 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeVectorFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::setCooperativeVector(Bool32 cooperativeVector_)
```

Границы Ctags · строки 99028–99032

```
99030 Записывает в cooperativeVector значение cooperativeVector_
99031 Возвращает *this
```

<a id="sym-1967677"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::setCooperativeVector

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99034 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeVectorFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::setCooperativeVector(Bool32 cooperativeVector_)
```

Границы Ctags · строки 99034–99038

```
99036 Записывает в cooperativeVector значение cooperativeVector_
99037 Возвращает std::move( *this )
```

<a id="sym-1967678"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::setCooperativeVectorTraining

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99040 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeVectorFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::setCooperativeVectorTraining(Bool32 cooperativeVectorTraining_)
```

Границы Ctags · строки 99040–99044

```
99042 Записывает в cooperativeVectorTraining значение cooperativeVectorTraining_
99043 Возвращает *this
```

<a id="sym-1967679"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::setCooperativeVectorTraining

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99046 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCooperativeVectorFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::setCooperativeVectorTraining(Bool32 cooperativeVectorTraining_)
```

Границы Ctags · строки 99046–99051

```
99049 Записывает в cooperativeVectorTraining значение cooperativeVectorTraining_
99050 Возвращает std::move( *this )
```

<a id="sym-1967680"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator VkPhysicalDeviceCooperativeVectorFeaturesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99054 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator VkPhysicalDeviceCooperativeVectorFeaturesNV const&() const
```

Границы Ctags · строки 99054–99057

```
99056 Возвращает *reinterpret_cast<const VkPhysicalDeviceCooperativeVectorFeaturesNV *>( this )
```

<a id="sym-1967681"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator VkPhysicalDeviceCooperativeVectorFeaturesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99059 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator VkPhysicalDeviceCooperativeVectorFeaturesNV&()
```

Границы Ctags · строки 99059–99062

```
99061 Возвращает *reinterpret_cast<VkPhysicalDeviceCooperativeVectorFeaturesNV *>( this )
```

<a id="sym-1967682"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator VkPhysicalDeviceCooperativeVectorFeaturesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99064 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator VkPhysicalDeviceCooperativeVectorFeaturesNV const*() const
```

Границы Ctags · строки 99064–99067

```
99066 Возвращает reinterpret_cast<const VkPhysicalDeviceCooperativeVectorFeaturesNV *>( this )
```

<a id="sym-1967683"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator VkPhysicalDeviceCooperativeVectorFeaturesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99069 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator VkPhysicalDeviceCooperativeVectorFeaturesNV*()
```

Границы Ctags · строки 99069–99072

```
99071 Возвращает reinterpret_cast<VkPhysicalDeviceCooperativeVectorFeaturesNV *>( this )
```

<a id="sym-1967684"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99075 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, cooperativeVector, cooperativeVectorTraining . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99075–99078

```
99077 Возвращает std::tie( sType, pNext, cooperativeVector, cooperativeVectorTraining )
```

<a id="sym-1967685"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99082 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator <=>(PhysicalDeviceCooperativeVectorFeaturesNV const &) const
```

Явное объявление · строки 99082–99082

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967686"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99084 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator ==(PhysicalDeviceCooperativeVectorFeaturesNV const & rhs) const
```

AST · строки 99084–99092

```
99086 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
99087   Возвращает this->reflect() == rhs.reflect()
99088   Ветка препроцессора — # else
99089     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( cooperativeVector == rhs.cooperativeVector ) && ( cooperativeVectorTraining == rhs.cooperativeVectorTraining )
```

<a id="sym-1967687"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99094 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV::operator !=(PhysicalDeviceCooperativeVectorFeaturesNV const & rhs) const
```

AST · строки 99094–99097

```
99096 Возвращает !operator==( rhs )
```

<a id="sym-1967688"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::PhysicalDeviceCooperativeVectorPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99131 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::PhysicalDeviceCooperativeVectorPropertiesNV(ShaderStageFlags cooperativeVectorSupportedStages_={},Bool32 cooperativeVectorTrainingFloat16Accumulation_={},Bool32 cooperativeVectorTrainingFloat32Accumulation_={},uint32_t maxCooperativeVectorComponents_={},void * pNext_=nullptr)
```

Границы Ctags · строки 99131–99142

```
99141 Пустое тело функции.
```

<a id="sym-1967689"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::PhysicalDeviceCooperativeVectorPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99144 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::PhysicalDeviceCooperativeVectorPropertiesNV(PhysicalDeviceCooperativeVectorPropertiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967690"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::PhysicalDeviceCooperativeVectorPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99146 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::PhysicalDeviceCooperativeVectorPropertiesNV(VkPhysicalDeviceCooperativeVectorPropertiesNV const & rhs)
```

AST · строки 99146–99149

```
99147 Инициализирует — : PhysicalDeviceCooperativeVectorPropertiesNV( *reinterpret_cast<PhysicalDeviceCooperativeVectorPropertiesNV const *>( &rhs ) )
99148 Пустое тело функции.
```

<a id="sym-1967691"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99151 · prototype

```
PhysicalDeviceCooperativeVectorPropertiesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator =(PhysicalDeviceCooperativeVectorPropertiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967692"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99154 · function

```
PhysicalDeviceCooperativeVectorPropertiesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator =(VkPhysicalDeviceCooperativeVectorPropertiesNV const & rhs)
```

Границы Ctags · строки 99154–99158

```
99156 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCooperativeVectorPropertiesNV const *>( &rhs )
99157 Возвращает *this
```

<a id="sym-1967693"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator VkPhysicalDeviceCooperativeVectorPropertiesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99160 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator VkPhysicalDeviceCooperativeVectorPropertiesNV const&() const
```

Границы Ctags · строки 99160–99163

```
99162 Возвращает *reinterpret_cast<const VkPhysicalDeviceCooperativeVectorPropertiesNV *>( this )
```

<a id="sym-1967694"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator VkPhysicalDeviceCooperativeVectorPropertiesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99165 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator VkPhysicalDeviceCooperativeVectorPropertiesNV&()
```

Границы Ctags · строки 99165–99168

```
99167 Возвращает *reinterpret_cast<VkPhysicalDeviceCooperativeVectorPropertiesNV *>( this )
```

<a id="sym-1967695"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator VkPhysicalDeviceCooperativeVectorPropertiesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99170 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator VkPhysicalDeviceCooperativeVectorPropertiesNV const*() const
```

Границы Ctags · строки 99170–99173

```
99172 Возвращает reinterpret_cast<const VkPhysicalDeviceCooperativeVectorPropertiesNV *>( this )
```

<a id="sym-1967696"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator VkPhysicalDeviceCooperativeVectorPropertiesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99175 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator VkPhysicalDeviceCooperativeVectorPropertiesNV*()
```

Границы Ctags · строки 99175–99178

```
99177 Возвращает reinterpret_cast<VkPhysicalDeviceCooperativeVectorPropertiesNV *>( this )
```

<a id="sym-1967697"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99182 · function

```
std::tuple<StructureType const &,void * const &,ShaderStageFlags const &,Bool32 const &,Bool32 const &,uint32_t const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, cooperativeVectorSupportedStages, cooperativeVectorTrainingFloat16Accumulation, cooperativeVectorTrainingFloat32Accumulation, maxCooperativeVectorComponents . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99182–99190

```
99184 Возвращает std::tie( sType, pNext, cooperativeVectorSupportedStages, cooperativeVectorTrainingFloat16Accumulation, cooperativeVectorTrainingFloat32Accumulation, maxCooperativeVectorComponents )
```

<a id="sym-1967698"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99194 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator <=>(PhysicalDeviceCooperativeVectorPropertiesNV const &) const
```

Явное объявление · строки 99194–99194

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967699"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99196 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator ==(PhysicalDeviceCooperativeVectorPropertiesNV const & rhs) const
```

AST · строки 99196–99206

```
99198 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
99199   Возвращает this->reflect() == rhs.reflect()
99200   Ветка препроцессора — # else
99201     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( cooperativeVectorSupportedStages == rhs.cooperativeVectorSupportedStages ) && ( cooperativeVectorTrainingFloat16Accumulation == rhs.cooperativeVectorTrainingFloat16Accumulation ) && ( cooperativeVectorTrainingFloat32Accumulation == rhs.cooperativeVectorTrainingFloat32Accumulation ) && ( maxCooperativeVectorComponents == rhs.maxCooperativeVectorComponents )
```

<a id="sym-1967700"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99208 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV::operator !=(PhysicalDeviceCooperativeVectorPropertiesNV const & rhs) const
```

AST · строки 99208–99211

```
99210 Возвращает !operator==( rhs )
```

<a id="sym-1967701"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::PhysicalDeviceCopyMemoryIndirectFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99247 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::PhysicalDeviceCopyMemoryIndirectFeaturesKHR(Bool32 indirectMemoryCopy_={},Bool32 indirectMemoryToImageCopy_={},void * pNext_=nullptr)
```

Границы Ctags · строки 99247–99254

```
99253 Пустое тело функции.
```

<a id="sym-1967702"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::PhysicalDeviceCopyMemoryIndirectFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99256 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::PhysicalDeviceCopyMemoryIndirectFeaturesKHR(PhysicalDeviceCopyMemoryIndirectFeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967703"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::PhysicalDeviceCopyMemoryIndirectFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99258 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::PhysicalDeviceCopyMemoryIndirectFeaturesKHR(VkPhysicalDeviceCopyMemoryIndirectFeaturesKHR const & rhs)
```

AST · строки 99258–99261

```
99259 Инициализирует — : PhysicalDeviceCopyMemoryIndirectFeaturesKHR( *reinterpret_cast<PhysicalDeviceCopyMemoryIndirectFeaturesKHR const *>( &rhs ) )
99260 Пустое тело функции.
```

<a id="sym-1967704"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99263 · prototype

```
PhysicalDeviceCopyMemoryIndirectFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator =(PhysicalDeviceCopyMemoryIndirectFeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967705"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99266 · function

```
PhysicalDeviceCopyMemoryIndirectFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator =(VkPhysicalDeviceCopyMemoryIndirectFeaturesKHR const & rhs)
```

Границы Ctags · строки 99266–99270

```
99268 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCopyMemoryIndirectFeaturesKHR const *>( &rhs )
99269 Возвращает *this
```

<a id="sym-1967706"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99273 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCopyMemoryIndirectFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 99273–99277

```
99275 Записывает в pNext значение pNext_
99276 Возвращает *this
```

<a id="sym-1967707"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99279 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCopyMemoryIndirectFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 99279–99283

```
99281 Записывает в pNext значение pNext_
99282 Возвращает std::move( *this )
```

<a id="sym-1967708"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::setIndirectMemoryCopy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99285 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCopyMemoryIndirectFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::setIndirectMemoryCopy(Bool32 indirectMemoryCopy_)
```

Границы Ctags · строки 99285–99289

```
99287 Записывает в indirectMemoryCopy значение indirectMemoryCopy_
99288 Возвращает *this
```

<a id="sym-1967709"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::setIndirectMemoryCopy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99291 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCopyMemoryIndirectFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::setIndirectMemoryCopy(Bool32 indirectMemoryCopy_)
```

Границы Ctags · строки 99291–99295

```
99293 Записывает в indirectMemoryCopy значение indirectMemoryCopy_
99294 Возвращает std::move( *this )
```

<a id="sym-1967710"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::setIndirectMemoryToImageCopy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99297 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCopyMemoryIndirectFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::setIndirectMemoryToImageCopy(Bool32 indirectMemoryToImageCopy_)
```

Границы Ctags · строки 99297–99302

```
99300 Записывает в indirectMemoryToImageCopy значение indirectMemoryToImageCopy_
99301 Возвращает *this
```

<a id="sym-1967711"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::setIndirectMemoryToImageCopy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99304 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCopyMemoryIndirectFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::setIndirectMemoryToImageCopy(Bool32 indirectMemoryToImageCopy_)
```

Границы Ctags · строки 99304–99309

```
99307 Записывает в indirectMemoryToImageCopy значение indirectMemoryToImageCopy_
99308 Возвращает std::move( *this )
```

<a id="sym-1967712"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator VkPhysicalDeviceCopyMemoryIndirectFeaturesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99312 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator VkPhysicalDeviceCopyMemoryIndirectFeaturesKHR const&() const
```

Границы Ctags · строки 99312–99315

```
99314 Возвращает *reinterpret_cast<const VkPhysicalDeviceCopyMemoryIndirectFeaturesKHR *>( this )
```

<a id="sym-1967713"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator VkPhysicalDeviceCopyMemoryIndirectFeaturesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99317 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator VkPhysicalDeviceCopyMemoryIndirectFeaturesKHR&()
```

Границы Ctags · строки 99317–99320

```
99319 Возвращает *reinterpret_cast<VkPhysicalDeviceCopyMemoryIndirectFeaturesKHR *>( this )
```

<a id="sym-1967714"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator VkPhysicalDeviceCopyMemoryIndirectFeaturesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99322 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator VkPhysicalDeviceCopyMemoryIndirectFeaturesKHR const*() const
```

Границы Ctags · строки 99322–99325

```
99324 Возвращает reinterpret_cast<const VkPhysicalDeviceCopyMemoryIndirectFeaturesKHR *>( this )
```

<a id="sym-1967715"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator VkPhysicalDeviceCopyMemoryIndirectFeaturesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99327 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator VkPhysicalDeviceCopyMemoryIndirectFeaturesKHR*()
```

Границы Ctags · строки 99327–99330

```
99329 Возвращает reinterpret_cast<VkPhysicalDeviceCopyMemoryIndirectFeaturesKHR *>( this )
```

<a id="sym-1967716"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99333 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, indirectMemoryCopy, indirectMemoryToImageCopy . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99333–99336

```
99335 Возвращает std::tie( sType, pNext, indirectMemoryCopy, indirectMemoryToImageCopy )
```

<a id="sym-1967717"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99340 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator <=>(PhysicalDeviceCopyMemoryIndirectFeaturesKHR const &) const
```

Явное объявление · строки 99340–99340

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967718"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99342 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator ==(PhysicalDeviceCopyMemoryIndirectFeaturesKHR const & rhs) const
```

AST · строки 99342–99350

```
99344 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
99345   Возвращает this->reflect() == rhs.reflect()
99346   Ветка препроцессора — # else
99347     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( indirectMemoryCopy == rhs.indirectMemoryCopy ) && ( indirectMemoryToImageCopy == rhs.indirectMemoryToImageCopy )
```

<a id="sym-1967719"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99352 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR::operator !=(PhysicalDeviceCopyMemoryIndirectFeaturesKHR const & rhs) const
```

AST · строки 99352–99355

```
99354 Возвращает !operator==( rhs )
```

<a id="sym-1967720"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::PhysicalDeviceCopyMemoryIndirectFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99389 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::PhysicalDeviceCopyMemoryIndirectFeaturesNV(Bool32 indirectCopy_={},void * pNext_=nullptr)
```

Границы Ctags · строки 99389–99393

```
99392 Пустое тело функции.
```

<a id="sym-1967721"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::PhysicalDeviceCopyMemoryIndirectFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99395 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::PhysicalDeviceCopyMemoryIndirectFeaturesNV(PhysicalDeviceCopyMemoryIndirectFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967722"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::PhysicalDeviceCopyMemoryIndirectFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99397 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::PhysicalDeviceCopyMemoryIndirectFeaturesNV(VkPhysicalDeviceCopyMemoryIndirectFeaturesNV const & rhs)
```

AST · строки 99397–99400

```
99398 Инициализирует — : PhysicalDeviceCopyMemoryIndirectFeaturesNV( *reinterpret_cast<PhysicalDeviceCopyMemoryIndirectFeaturesNV const *>( &rhs ) )
99399 Пустое тело функции.
```

<a id="sym-1967723"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99402 · prototype

```
PhysicalDeviceCopyMemoryIndirectFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator =(PhysicalDeviceCopyMemoryIndirectFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967724"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99405 · function

```
PhysicalDeviceCopyMemoryIndirectFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator =(VkPhysicalDeviceCopyMemoryIndirectFeaturesNV const & rhs)
```

Границы Ctags · строки 99405–99409

```
99407 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCopyMemoryIndirectFeaturesNV const *>( &rhs )
99408 Возвращает *this
```

<a id="sym-1967725"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99412 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCopyMemoryIndirectFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 99412–99416

```
99414 Записывает в pNext значение pNext_
99415 Возвращает *this
```

<a id="sym-1967726"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99418 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCopyMemoryIndirectFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 99418–99422

```
99420 Записывает в pNext значение pNext_
99421 Возвращает std::move( *this )
```

<a id="sym-1967727"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::setIndirectCopy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99424 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCopyMemoryIndirectFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::setIndirectCopy(Bool32 indirectCopy_)
```

Границы Ctags · строки 99424–99428

```
99426 Записывает в indirectCopy значение indirectCopy_
99427 Возвращает *this
```

<a id="sym-1967728"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::setIndirectCopy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99430 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCopyMemoryIndirectFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::setIndirectCopy(Bool32 indirectCopy_)
```

Границы Ctags · строки 99430–99434

```
99432 Записывает в indirectCopy значение indirectCopy_
99433 Возвращает std::move( *this )
```

<a id="sym-1967729"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator VkPhysicalDeviceCopyMemoryIndirectFeaturesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99437 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator VkPhysicalDeviceCopyMemoryIndirectFeaturesNV const&() const
```

Границы Ctags · строки 99437–99440

```
99439 Возвращает *reinterpret_cast<const VkPhysicalDeviceCopyMemoryIndirectFeaturesNV *>( this )
```

<a id="sym-1967730"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator VkPhysicalDeviceCopyMemoryIndirectFeaturesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99442 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator VkPhysicalDeviceCopyMemoryIndirectFeaturesNV&()
```

Границы Ctags · строки 99442–99445

```
99444 Возвращает *reinterpret_cast<VkPhysicalDeviceCopyMemoryIndirectFeaturesNV *>( this )
```

<a id="sym-1967731"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator VkPhysicalDeviceCopyMemoryIndirectFeaturesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99447 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator VkPhysicalDeviceCopyMemoryIndirectFeaturesNV const*() const
```

Границы Ctags · строки 99447–99450

```
99449 Возвращает reinterpret_cast<const VkPhysicalDeviceCopyMemoryIndirectFeaturesNV *>( this )
```

<a id="sym-1967732"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator VkPhysicalDeviceCopyMemoryIndirectFeaturesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99452 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator VkPhysicalDeviceCopyMemoryIndirectFeaturesNV*()
```

Границы Ctags · строки 99452–99455

```
99454 Возвращает reinterpret_cast<VkPhysicalDeviceCopyMemoryIndirectFeaturesNV *>( this )
```

<a id="sym-1967733"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99458 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, indirectCopy . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99458–99461

```
99460 Возвращает std::tie( sType, pNext, indirectCopy )
```

<a id="sym-1967734"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99465 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator <=>(PhysicalDeviceCopyMemoryIndirectFeaturesNV const &) const
```

Явное объявление · строки 99465–99465

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967735"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99467 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator ==(PhysicalDeviceCopyMemoryIndirectFeaturesNV const & rhs) const
```

AST · строки 99467–99474

```
99469 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
99470   Возвращает this->reflect() == rhs.reflect()
99471   Ветка препроцессора — # else
99472     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( indirectCopy == rhs.indirectCopy )
```

<a id="sym-1967736"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99476 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV::operator !=(PhysicalDeviceCopyMemoryIndirectFeaturesNV const & rhs) const
```

AST · строки 99476–99479

```
99478 Возвращает !operator==( rhs )
```

<a id="sym-1967737"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::PhysicalDeviceCopyMemoryIndirectPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99512 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::PhysicalDeviceCopyMemoryIndirectPropertiesKHR(QueueFlags supportedQueues_={},void * pNext_=nullptr)
```

Границы Ctags · строки 99512–99516

```
99515 Пустое тело функции.
```

<a id="sym-1967738"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::PhysicalDeviceCopyMemoryIndirectPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99519 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::PhysicalDeviceCopyMemoryIndirectPropertiesKHR(PhysicalDeviceCopyMemoryIndirectPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967739"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::PhysicalDeviceCopyMemoryIndirectPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99521 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::PhysicalDeviceCopyMemoryIndirectPropertiesKHR(VkPhysicalDeviceCopyMemoryIndirectPropertiesKHR const & rhs)
```

AST · строки 99521–99524

```
99522 Инициализирует — : PhysicalDeviceCopyMemoryIndirectPropertiesKHR( *reinterpret_cast<PhysicalDeviceCopyMemoryIndirectPropertiesKHR const *>( &rhs ) )
99523 Пустое тело функции.
```

<a id="sym-1967740"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99526 · prototype

```
PhysicalDeviceCopyMemoryIndirectPropertiesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator =(PhysicalDeviceCopyMemoryIndirectPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967741"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99529 · function

```
PhysicalDeviceCopyMemoryIndirectPropertiesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator =(VkPhysicalDeviceCopyMemoryIndirectPropertiesKHR const & rhs)
```

Границы Ctags · строки 99529–99533

```
99531 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCopyMemoryIndirectPropertiesKHR const *>( &rhs )
99532 Возвращает *this
```

<a id="sym-1967742"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator VkPhysicalDeviceCopyMemoryIndirectPropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99535 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator VkPhysicalDeviceCopyMemoryIndirectPropertiesKHR const&() const
```

Границы Ctags · строки 99535–99538

```
99537 Возвращает *reinterpret_cast<const VkPhysicalDeviceCopyMemoryIndirectPropertiesKHR *>( this )
```

<a id="sym-1967743"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator VkPhysicalDeviceCopyMemoryIndirectPropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99540 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator VkPhysicalDeviceCopyMemoryIndirectPropertiesKHR&()
```

Границы Ctags · строки 99540–99543

```
99542 Возвращает *reinterpret_cast<VkPhysicalDeviceCopyMemoryIndirectPropertiesKHR *>( this )
```

<a id="sym-1967744"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator VkPhysicalDeviceCopyMemoryIndirectPropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99545 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator VkPhysicalDeviceCopyMemoryIndirectPropertiesKHR const*() const
```

Границы Ctags · строки 99545–99548

```
99547 Возвращает reinterpret_cast<const VkPhysicalDeviceCopyMemoryIndirectPropertiesKHR *>( this )
```

<a id="sym-1967745"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator VkPhysicalDeviceCopyMemoryIndirectPropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99550 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator VkPhysicalDeviceCopyMemoryIndirectPropertiesKHR*()
```

Границы Ctags · строки 99550–99553

```
99552 Возвращает reinterpret_cast<VkPhysicalDeviceCopyMemoryIndirectPropertiesKHR *>( this )
```

<a id="sym-1967746"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99556 · function

```
std::tuple<StructureType const &,void * const &,QueueFlags const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, supportedQueues . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99556–99559

```
99558 Возвращает std::tie( sType, pNext, supportedQueues )
```

<a id="sym-1967747"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99563 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator <=>(PhysicalDeviceCopyMemoryIndirectPropertiesKHR const &) const
```

Явное объявление · строки 99563–99563

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967748"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99565 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator ==(PhysicalDeviceCopyMemoryIndirectPropertiesKHR const & rhs) const
```

AST · строки 99565–99572

```
99567 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
99568   Возвращает this->reflect() == rhs.reflect()
99569   Ветка препроцессора — # else
99570     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( supportedQueues == rhs.supportedQueues )
```

<a id="sym-1967749"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99574 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR::operator !=(PhysicalDeviceCopyMemoryIndirectPropertiesKHR const & rhs) const
```

AST · строки 99574–99577

```
99576 Возвращает !operator==( rhs )
```

<a id="sym-1967750"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::PhysicalDeviceCornerSampledImageFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99612 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::PhysicalDeviceCornerSampledImageFeaturesNV(Bool32 cornerSampledImage_={},void * pNext_=nullptr)
```

Границы Ctags · строки 99612–99616

```
99615 Пустое тело функции.
```

<a id="sym-1967751"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::PhysicalDeviceCornerSampledImageFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99618 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::PhysicalDeviceCornerSampledImageFeaturesNV(PhysicalDeviceCornerSampledImageFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967752"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::PhysicalDeviceCornerSampledImageFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99620 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::PhysicalDeviceCornerSampledImageFeaturesNV(VkPhysicalDeviceCornerSampledImageFeaturesNV const & rhs)
```

AST · строки 99620–99623

```
99621 Инициализирует — : PhysicalDeviceCornerSampledImageFeaturesNV( *reinterpret_cast<PhysicalDeviceCornerSampledImageFeaturesNV const *>( &rhs ) )
99622 Пустое тело функции.
```

<a id="sym-1967753"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99625 · prototype

```
PhysicalDeviceCornerSampledImageFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator =(PhysicalDeviceCornerSampledImageFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967754"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99628 · function

```
PhysicalDeviceCornerSampledImageFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator =(VkPhysicalDeviceCornerSampledImageFeaturesNV const & rhs)
```

Границы Ctags · строки 99628–99632

```
99630 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCornerSampledImageFeaturesNV const *>( &rhs )
99631 Возвращает *this
```

<a id="sym-1967755"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99635 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCornerSampledImageFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 99635–99639

```
99637 Записывает в pNext значение pNext_
99638 Возвращает *this
```

<a id="sym-1967756"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99641 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCornerSampledImageFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 99641–99645

```
99643 Записывает в pNext значение pNext_
99644 Возвращает std::move( *this )
```

<a id="sym-1967757"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::setCornerSampledImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99647 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCornerSampledImageFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::setCornerSampledImage(Bool32 cornerSampledImage_)
```

Границы Ctags · строки 99647–99651

```
99649 Записывает в cornerSampledImage значение cornerSampledImage_
99650 Возвращает *this
```

<a id="sym-1967758"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::setCornerSampledImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99653 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCornerSampledImageFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::setCornerSampledImage(Bool32 cornerSampledImage_)
```

Границы Ctags · строки 99653–99657

```
99655 Записывает в cornerSampledImage значение cornerSampledImage_
99656 Возвращает std::move( *this )
```

<a id="sym-1967759"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator VkPhysicalDeviceCornerSampledImageFeaturesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99660 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator VkPhysicalDeviceCornerSampledImageFeaturesNV const&() const
```

Границы Ctags · строки 99660–99663

```
99662 Возвращает *reinterpret_cast<const VkPhysicalDeviceCornerSampledImageFeaturesNV *>( this )
```

<a id="sym-1967760"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator VkPhysicalDeviceCornerSampledImageFeaturesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99665 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator VkPhysicalDeviceCornerSampledImageFeaturesNV&()
```

Границы Ctags · строки 99665–99668

```
99667 Возвращает *reinterpret_cast<VkPhysicalDeviceCornerSampledImageFeaturesNV *>( this )
```

<a id="sym-1967761"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator VkPhysicalDeviceCornerSampledImageFeaturesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99670 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator VkPhysicalDeviceCornerSampledImageFeaturesNV const*() const
```

Границы Ctags · строки 99670–99673

```
99672 Возвращает reinterpret_cast<const VkPhysicalDeviceCornerSampledImageFeaturesNV *>( this )
```

<a id="sym-1967762"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator VkPhysicalDeviceCornerSampledImageFeaturesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99675 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator VkPhysicalDeviceCornerSampledImageFeaturesNV*()
```

Границы Ctags · строки 99675–99678

```
99677 Возвращает reinterpret_cast<VkPhysicalDeviceCornerSampledImageFeaturesNV *>( this )
```

<a id="sym-1967763"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99681 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, cornerSampledImage . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99681–99684

```
99683 Возвращает std::tie( sType, pNext, cornerSampledImage )
```

<a id="sym-1967764"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99688 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator <=>(PhysicalDeviceCornerSampledImageFeaturesNV const &) const
```

Явное объявление · строки 99688–99688

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967765"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99690 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator ==(PhysicalDeviceCornerSampledImageFeaturesNV const & rhs) const
```

AST · строки 99690–99697

```
99692 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
99693   Возвращает this->reflect() == rhs.reflect()
99694   Ветка препроцессора — # else
99695     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( cornerSampledImage == rhs.cornerSampledImage )
```

<a id="sym-1967766"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99699 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV::operator !=(PhysicalDeviceCornerSampledImageFeaturesNV const & rhs) const
```

AST · строки 99699–99702

```
99701 Возвращает !operator==( rhs )
```

<a id="sym-1967767"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::PhysicalDeviceCoverageReductionModeFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99735 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::PhysicalDeviceCoverageReductionModeFeaturesNV(Bool32 coverageReductionMode_={},void * pNext_=nullptr)
```

Границы Ctags · строки 99735–99739

```
99738 Пустое тело функции.
```

<a id="sym-1967768"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::PhysicalDeviceCoverageReductionModeFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99742 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::PhysicalDeviceCoverageReductionModeFeaturesNV(PhysicalDeviceCoverageReductionModeFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967769"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::PhysicalDeviceCoverageReductionModeFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99744 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::PhysicalDeviceCoverageReductionModeFeaturesNV(VkPhysicalDeviceCoverageReductionModeFeaturesNV const & rhs)
```

AST · строки 99744–99747

```
99745 Инициализирует — : PhysicalDeviceCoverageReductionModeFeaturesNV( *reinterpret_cast<PhysicalDeviceCoverageReductionModeFeaturesNV const *>( &rhs ) )
99746 Пустое тело функции.
```

<a id="sym-1967770"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99749 · prototype

```
PhysicalDeviceCoverageReductionModeFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator =(PhysicalDeviceCoverageReductionModeFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967771"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99752 · function

```
PhysicalDeviceCoverageReductionModeFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator =(VkPhysicalDeviceCoverageReductionModeFeaturesNV const & rhs)
```

Границы Ctags · строки 99752–99756

```
99754 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCoverageReductionModeFeaturesNV const *>( &rhs )
99755 Возвращает *this
```

<a id="sym-1967772"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99759 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCoverageReductionModeFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 99759–99763

```
99761 Записывает в pNext значение pNext_
99762 Возвращает *this
```

<a id="sym-1967773"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99765 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCoverageReductionModeFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 99765–99769

```
99767 Записывает в pNext значение pNext_
99768 Возвращает std::move( *this )
```

<a id="sym-1967774"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::setCoverageReductionMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99771 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCoverageReductionModeFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::setCoverageReductionMode(Bool32 coverageReductionMode_)
```

Границы Ctags · строки 99771–99775

```
99773 Записывает в coverageReductionMode значение coverageReductionMode_
99774 Возвращает *this
```

<a id="sym-1967775"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::setCoverageReductionMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99777 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCoverageReductionModeFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::setCoverageReductionMode(Bool32 coverageReductionMode_)
```

Границы Ctags · строки 99777–99781

```
99779 Записывает в coverageReductionMode значение coverageReductionMode_
99780 Возвращает std::move( *this )
```

<a id="sym-1967776"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator VkPhysicalDeviceCoverageReductionModeFeaturesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99784 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator VkPhysicalDeviceCoverageReductionModeFeaturesNV const&() const
```

Границы Ctags · строки 99784–99787

```
99786 Возвращает *reinterpret_cast<const VkPhysicalDeviceCoverageReductionModeFeaturesNV *>( this )
```

<a id="sym-1967777"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator VkPhysicalDeviceCoverageReductionModeFeaturesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99789 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator VkPhysicalDeviceCoverageReductionModeFeaturesNV&()
```

Границы Ctags · строки 99789–99792

```
99791 Возвращает *reinterpret_cast<VkPhysicalDeviceCoverageReductionModeFeaturesNV *>( this )
```

<a id="sym-1967778"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator VkPhysicalDeviceCoverageReductionModeFeaturesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99794 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator VkPhysicalDeviceCoverageReductionModeFeaturesNV const*() const
```

Границы Ctags · строки 99794–99797

```
99796 Возвращает reinterpret_cast<const VkPhysicalDeviceCoverageReductionModeFeaturesNV *>( this )
```

<a id="sym-1967779"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator VkPhysicalDeviceCoverageReductionModeFeaturesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99799 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator VkPhysicalDeviceCoverageReductionModeFeaturesNV*()
```

Границы Ctags · строки 99799–99802

```
99801 Возвращает reinterpret_cast<VkPhysicalDeviceCoverageReductionModeFeaturesNV *>( this )
```

<a id="sym-1967780"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99805 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, coverageReductionMode . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99805–99808

```
99807 Возвращает std::tie( sType, pNext, coverageReductionMode )
```

<a id="sym-1967781"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99812 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator <=>(PhysicalDeviceCoverageReductionModeFeaturesNV const &) const
```

Явное объявление · строки 99812–99812

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967782"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99814 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator ==(PhysicalDeviceCoverageReductionModeFeaturesNV const & rhs) const
```

AST · строки 99814–99821

```
99816 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
99817   Возвращает this->reflect() == rhs.reflect()
99818   Ветка препроцессора — # else
99819     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( coverageReductionMode == rhs.coverageReductionMode )
```

<a id="sym-1967783"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99823 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV::operator !=(PhysicalDeviceCoverageReductionModeFeaturesNV const & rhs) const
```

AST · строки 99823–99826

```
99825 Возвращает !operator==( rhs )
```

<a id="sym-1967784"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::PhysicalDeviceCubicClampFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99859 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::PhysicalDeviceCubicClampFeaturesQCOM(Bool32 cubicRangeClamp_={},void * pNext_=nullptr)
```

Границы Ctags · строки 99859–99863

```
99862 Пустое тело функции.
```

<a id="sym-1967785"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::PhysicalDeviceCubicClampFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99865 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::PhysicalDeviceCubicClampFeaturesQCOM(PhysicalDeviceCubicClampFeaturesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967786"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::PhysicalDeviceCubicClampFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99867 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::PhysicalDeviceCubicClampFeaturesQCOM(VkPhysicalDeviceCubicClampFeaturesQCOM const & rhs)
```

AST · строки 99867–99870

```
99868 Инициализирует — : PhysicalDeviceCubicClampFeaturesQCOM( *reinterpret_cast<PhysicalDeviceCubicClampFeaturesQCOM const *>( &rhs ) )
99869 Пустое тело функции.
```

<a id="sym-1967787"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99872 · prototype

```
PhysicalDeviceCubicClampFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator =(PhysicalDeviceCubicClampFeaturesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967788"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99875 · function

```
PhysicalDeviceCubicClampFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator =(VkPhysicalDeviceCubicClampFeaturesQCOM const & rhs)
```

Границы Ctags · строки 99875–99879

```
99877 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCubicClampFeaturesQCOM const *>( &rhs )
99878 Возвращает *this
```

<a id="sym-1967789"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99882 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCubicClampFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 99882–99886

```
99884 Записывает в pNext значение pNext_
99885 Возвращает *this
```

<a id="sym-1967790"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99888 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCubicClampFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 99888–99892

```
99890 Записывает в pNext значение pNext_
99891 Возвращает std::move( *this )
```

<a id="sym-1967791"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::setCubicRangeClamp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99894 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCubicClampFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::setCubicRangeClamp(Bool32 cubicRangeClamp_)
```

Границы Ctags · строки 99894–99898

```
99896 Записывает в cubicRangeClamp значение cubicRangeClamp_
99897 Возвращает *this
```

<a id="sym-1967792"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::setCubicRangeClamp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99900 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCubicClampFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::setCubicRangeClamp(Bool32 cubicRangeClamp_)
```

Границы Ctags · строки 99900–99904

```
99902 Записывает в cubicRangeClamp значение cubicRangeClamp_
99903 Возвращает std::move( *this )
```

<a id="sym-1967793"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator VkPhysicalDeviceCubicClampFeaturesQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99907 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator VkPhysicalDeviceCubicClampFeaturesQCOM const&() const
```

Границы Ctags · строки 99907–99910

```
99909 Возвращает *reinterpret_cast<const VkPhysicalDeviceCubicClampFeaturesQCOM *>( this )
```

<a id="sym-1967794"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator VkPhysicalDeviceCubicClampFeaturesQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99912 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator VkPhysicalDeviceCubicClampFeaturesQCOM&()
```

Границы Ctags · строки 99912–99915

```
99914 Возвращает *reinterpret_cast<VkPhysicalDeviceCubicClampFeaturesQCOM *>( this )
```

<a id="sym-1967795"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator VkPhysicalDeviceCubicClampFeaturesQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99917 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator VkPhysicalDeviceCubicClampFeaturesQCOM const*() const
```

Границы Ctags · строки 99917–99920

```
99919 Возвращает reinterpret_cast<const VkPhysicalDeviceCubicClampFeaturesQCOM *>( this )
```

<a id="sym-1967796"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator VkPhysicalDeviceCubicClampFeaturesQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99922 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator VkPhysicalDeviceCubicClampFeaturesQCOM*()
```

Границы Ctags · строки 99922–99925

```
99924 Возвращает reinterpret_cast<VkPhysicalDeviceCubicClampFeaturesQCOM *>( this )
```

<a id="sym-1967797"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99928 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, cubicRangeClamp . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99928–99931

```
99930 Возвращает std::tie( sType, pNext, cubicRangeClamp )
```

<a id="sym-1967798"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99935 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator <=>(PhysicalDeviceCubicClampFeaturesQCOM const &) const
```

Явное объявление · строки 99935–99935

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967799"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99937 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator ==(PhysicalDeviceCubicClampFeaturesQCOM const & rhs) const
```

AST · строки 99937–99944

```
99939 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
99940   Возвращает this->reflect() == rhs.reflect()
99941   Ветка препроцессора — # else
99942     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( cubicRangeClamp == rhs.cubicRangeClamp )
```

<a id="sym-1967800"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99946 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM::operator !=(PhysicalDeviceCubicClampFeaturesQCOM const & rhs) const
```

AST · строки 99946–99949

```
99948 Возвращает !operator==( rhs )
```

<a id="sym-1967801"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::PhysicalDeviceCubicWeightsFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99982 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::PhysicalDeviceCubicWeightsFeaturesQCOM(Bool32 selectableCubicWeights_={},void * pNext_=nullptr)
```

Границы Ctags · строки 99982–99986

```
99985 Пустое тело функции.
```

<a id="sym-1967802"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::PhysicalDeviceCubicWeightsFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99988 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::PhysicalDeviceCubicWeightsFeaturesQCOM(PhysicalDeviceCubicWeightsFeaturesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967803"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::PhysicalDeviceCubicWeightsFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99990 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::PhysicalDeviceCubicWeightsFeaturesQCOM(VkPhysicalDeviceCubicWeightsFeaturesQCOM const & rhs)
```

AST · строки 99990–99993

```
99991 Инициализирует — : PhysicalDeviceCubicWeightsFeaturesQCOM( *reinterpret_cast<PhysicalDeviceCubicWeightsFeaturesQCOM const *>( &rhs ) )
99992 Пустое тело функции.
```

<a id="sym-1967804"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99995 · prototype

```
PhysicalDeviceCubicWeightsFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator =(PhysicalDeviceCubicWeightsFeaturesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967805"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 99998 · function

```
PhysicalDeviceCubicWeightsFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator =(VkPhysicalDeviceCubicWeightsFeaturesQCOM const & rhs)
```

Границы Ctags · строки 99998–100002

```
100000 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCubicWeightsFeaturesQCOM const *>( &rhs )
100001 Возвращает *this
```

<a id="sym-1967806"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100005 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCubicWeightsFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 100005–100009

```
100007 Записывает в pNext значение pNext_
100008 Возвращает *this
```

<a id="sym-1967807"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100011 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCubicWeightsFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 100011–100015

```
100013 Записывает в pNext значение pNext_
100014 Возвращает std::move( *this )
```

<a id="sym-1967808"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::setSelectableCubicWeights

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100017 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCubicWeightsFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::setSelectableCubicWeights(Bool32 selectableCubicWeights_)
```

Границы Ctags · строки 100017–100021

```
100019 Записывает в selectableCubicWeights значение selectableCubicWeights_
100020 Возвращает *this
```

<a id="sym-1967809"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::setSelectableCubicWeights

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100023 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCubicWeightsFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::setSelectableCubicWeights(Bool32 selectableCubicWeights_)
```

Границы Ctags · строки 100023–100027

```
100025 Записывает в selectableCubicWeights значение selectableCubicWeights_
100026 Возвращает std::move( *this )
```

<a id="sym-1967810"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator VkPhysicalDeviceCubicWeightsFeaturesQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100030 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator VkPhysicalDeviceCubicWeightsFeaturesQCOM const&() const
```

Границы Ctags · строки 100030–100033

```
100032 Возвращает *reinterpret_cast<const VkPhysicalDeviceCubicWeightsFeaturesQCOM *>( this )
```

<a id="sym-1967811"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator VkPhysicalDeviceCubicWeightsFeaturesQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100035 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator VkPhysicalDeviceCubicWeightsFeaturesQCOM&()
```

Границы Ctags · строки 100035–100038

```
100037 Возвращает *reinterpret_cast<VkPhysicalDeviceCubicWeightsFeaturesQCOM *>( this )
```

<a id="sym-1967812"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator VkPhysicalDeviceCubicWeightsFeaturesQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100040 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator VkPhysicalDeviceCubicWeightsFeaturesQCOM const*() const
```

Границы Ctags · строки 100040–100043

```
100042 Возвращает reinterpret_cast<const VkPhysicalDeviceCubicWeightsFeaturesQCOM *>( this )
```

<a id="sym-1967813"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator VkPhysicalDeviceCubicWeightsFeaturesQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100045 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator VkPhysicalDeviceCubicWeightsFeaturesQCOM*()
```

Границы Ctags · строки 100045–100048

```
100047 Возвращает reinterpret_cast<VkPhysicalDeviceCubicWeightsFeaturesQCOM *>( this )
```

<a id="sym-1967814"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100051 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, selectableCubicWeights . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 100051–100054

```
100053 Возвращает std::tie( sType, pNext, selectableCubicWeights )
```

<a id="sym-1967815"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100058 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator <=>(PhysicalDeviceCubicWeightsFeaturesQCOM const &) const
```

Явное объявление · строки 100058–100058

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967816"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100060 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator ==(PhysicalDeviceCubicWeightsFeaturesQCOM const & rhs) const
```

AST · строки 100060–100067

```
100062 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
100063   Возвращает this->reflect() == rhs.reflect()
100064   Ветка препроцессора — # else
100065     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( selectableCubicWeights == rhs.selectableCubicWeights )
```

<a id="sym-1967817"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100069 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM::operator !=(PhysicalDeviceCubicWeightsFeaturesQCOM const & rhs) const
```

AST · строки 100069–100072

```
100071 Возвращает !operator==( rhs )
```

<a id="sym-1967818"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::PhysicalDeviceCudaKernelLaunchFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100106 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::PhysicalDeviceCudaKernelLaunchFeaturesNV(Bool32 cudaKernelLaunchFeatures_={},void * pNext_=nullptr)
```

Границы Ctags · строки 100106–100110

```
100109 Пустое тело функции.
```

<a id="sym-1967819"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::PhysicalDeviceCudaKernelLaunchFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100112 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::PhysicalDeviceCudaKernelLaunchFeaturesNV(PhysicalDeviceCudaKernelLaunchFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967820"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::PhysicalDeviceCudaKernelLaunchFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100114 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::PhysicalDeviceCudaKernelLaunchFeaturesNV(VkPhysicalDeviceCudaKernelLaunchFeaturesNV const & rhs)
```

AST · строки 100114–100117

```
100115 Инициализирует — : PhysicalDeviceCudaKernelLaunchFeaturesNV( *reinterpret_cast<PhysicalDeviceCudaKernelLaunchFeaturesNV const *>( &rhs ) )
100116 Пустое тело функции.
```

<a id="sym-1967821"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100119 · prototype

```
PhysicalDeviceCudaKernelLaunchFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator =(PhysicalDeviceCudaKernelLaunchFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967822"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100122 · function

```
PhysicalDeviceCudaKernelLaunchFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator =(VkPhysicalDeviceCudaKernelLaunchFeaturesNV const & rhs)
```

Границы Ctags · строки 100122–100126

```
100124 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCudaKernelLaunchFeaturesNV const *>( &rhs )
100125 Возвращает *this
```

<a id="sym-1967823"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100129 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCudaKernelLaunchFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 100129–100133

```
100131 Записывает в pNext значение pNext_
100132 Возвращает *this
```

<a id="sym-1967824"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100135 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCudaKernelLaunchFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 100135–100139

```
100137 Записывает в pNext значение pNext_
100138 Возвращает std::move( *this )
```

<a id="sym-1967825"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::setCudaKernelLaunchFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100141 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCudaKernelLaunchFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::setCudaKernelLaunchFeatures(Bool32 cudaKernelLaunchFeatures_)
```

Границы Ctags · строки 100141–100145

```
100143 Записывает в cudaKernelLaunchFeatures значение cudaKernelLaunchFeatures_
100144 Возвращает *this
```

<a id="sym-1967826"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::setCudaKernelLaunchFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100147 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCudaKernelLaunchFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::setCudaKernelLaunchFeatures(Bool32 cudaKernelLaunchFeatures_)
```

Границы Ctags · строки 100147–100151

```
100149 Записывает в cudaKernelLaunchFeatures значение cudaKernelLaunchFeatures_
100150 Возвращает std::move( *this )
```

<a id="sym-1967827"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator VkPhysicalDeviceCudaKernelLaunchFeaturesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100154 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator VkPhysicalDeviceCudaKernelLaunchFeaturesNV const&() const
```

Границы Ctags · строки 100154–100157

```
100156 Возвращает *reinterpret_cast<const VkPhysicalDeviceCudaKernelLaunchFeaturesNV *>( this )
```

<a id="sym-1967828"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator VkPhysicalDeviceCudaKernelLaunchFeaturesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100159 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator VkPhysicalDeviceCudaKernelLaunchFeaturesNV&()
```

Границы Ctags · строки 100159–100162

```
100161 Возвращает *reinterpret_cast<VkPhysicalDeviceCudaKernelLaunchFeaturesNV *>( this )
```

<a id="sym-1967829"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator VkPhysicalDeviceCudaKernelLaunchFeaturesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100164 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator VkPhysicalDeviceCudaKernelLaunchFeaturesNV const*() const
```

Границы Ctags · строки 100164–100167

```
100166 Возвращает reinterpret_cast<const VkPhysicalDeviceCudaKernelLaunchFeaturesNV *>( this )
```

<a id="sym-1967830"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator VkPhysicalDeviceCudaKernelLaunchFeaturesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100169 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator VkPhysicalDeviceCudaKernelLaunchFeaturesNV*()
```

Границы Ctags · строки 100169–100172

```
100171 Возвращает reinterpret_cast<VkPhysicalDeviceCudaKernelLaunchFeaturesNV *>( this )
```

<a id="sym-1967831"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100175 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, cudaKernelLaunchFeatures . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 100175–100178

```
100177 Возвращает std::tie( sType, pNext, cudaKernelLaunchFeatures )
```

<a id="sym-1967832"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100182 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator <=>(PhysicalDeviceCudaKernelLaunchFeaturesNV const &) const
```

Явное объявление · строки 100182–100182

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967833"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100184 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator ==(PhysicalDeviceCudaKernelLaunchFeaturesNV const & rhs) const
```

AST · строки 100184–100191

```
100186 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
100187   Возвращает this->reflect() == rhs.reflect()
100188   Ветка препроцессора — # else
100189     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( cudaKernelLaunchFeatures == rhs.cudaKernelLaunchFeatures )
```

<a id="sym-1967834"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100193 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV::operator !=(PhysicalDeviceCudaKernelLaunchFeaturesNV const & rhs) const
```

AST · строки 100193–100196

```
100195 Возвращает !operator==( rhs )
```

<a id="sym-1967835"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::PhysicalDeviceCudaKernelLaunchPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100231 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::PhysicalDeviceCudaKernelLaunchPropertiesNV(uint32_t computeCapabilityMinor_={},uint32_t computeCapabilityMajor_={},void * pNext_=nullptr)
```

Границы Ctags · строки 100231–100238

```
100237 Пустое тело функции.
```

<a id="sym-1967836"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::PhysicalDeviceCudaKernelLaunchPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100240 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::PhysicalDeviceCudaKernelLaunchPropertiesNV(PhysicalDeviceCudaKernelLaunchPropertiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967837"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::PhysicalDeviceCudaKernelLaunchPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100242 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::PhysicalDeviceCudaKernelLaunchPropertiesNV(VkPhysicalDeviceCudaKernelLaunchPropertiesNV const & rhs)
```

AST · строки 100242–100245

```
100243 Инициализирует — : PhysicalDeviceCudaKernelLaunchPropertiesNV( *reinterpret_cast<PhysicalDeviceCudaKernelLaunchPropertiesNV const *>( &rhs ) )
100244 Пустое тело функции.
```

<a id="sym-1967838"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100247 · prototype

```
PhysicalDeviceCudaKernelLaunchPropertiesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator =(PhysicalDeviceCudaKernelLaunchPropertiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967839"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100250 · function

```
PhysicalDeviceCudaKernelLaunchPropertiesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator =(VkPhysicalDeviceCudaKernelLaunchPropertiesNV const & rhs)
```

Границы Ctags · строки 100250–100254

```
100252 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCudaKernelLaunchPropertiesNV const *>( &rhs )
100253 Возвращает *this
```

<a id="sym-1967840"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator VkPhysicalDeviceCudaKernelLaunchPropertiesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100256 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator VkPhysicalDeviceCudaKernelLaunchPropertiesNV const&() const
```

Границы Ctags · строки 100256–100259

```
100258 Возвращает *reinterpret_cast<const VkPhysicalDeviceCudaKernelLaunchPropertiesNV *>( this )
```

<a id="sym-1967841"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator VkPhysicalDeviceCudaKernelLaunchPropertiesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100261 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator VkPhysicalDeviceCudaKernelLaunchPropertiesNV&()
```

Границы Ctags · строки 100261–100264

```
100263 Возвращает *reinterpret_cast<VkPhysicalDeviceCudaKernelLaunchPropertiesNV *>( this )
```

<a id="sym-1967842"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator VkPhysicalDeviceCudaKernelLaunchPropertiesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100266 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator VkPhysicalDeviceCudaKernelLaunchPropertiesNV const*() const
```

Границы Ctags · строки 100266–100269

```
100268 Возвращает reinterpret_cast<const VkPhysicalDeviceCudaKernelLaunchPropertiesNV *>( this )
```

<a id="sym-1967843"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator VkPhysicalDeviceCudaKernelLaunchPropertiesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100271 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator VkPhysicalDeviceCudaKernelLaunchPropertiesNV*()
```

Границы Ctags · строки 100271–100274

```
100273 Возвращает reinterpret_cast<VkPhysicalDeviceCudaKernelLaunchPropertiesNV *>( this )
```

<a id="sym-1967844"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100277 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, computeCapabilityMinor, computeCapabilityMajor . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 100277–100280

```
100279 Возвращает std::tie( sType, pNext, computeCapabilityMinor, computeCapabilityMajor )
```

<a id="sym-1967845"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100284 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator <=>(PhysicalDeviceCudaKernelLaunchPropertiesNV const &) const
```

Явное объявление · строки 100284–100284

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967846"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100286 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator ==(PhysicalDeviceCudaKernelLaunchPropertiesNV const & rhs) const
```

AST · строки 100286–100294

```
100288 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
100289   Возвращает this->reflect() == rhs.reflect()
100290   Ветка препроцессора — # else
100291     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( computeCapabilityMinor == rhs.computeCapabilityMinor ) && ( computeCapabilityMajor == rhs.computeCapabilityMajor )
```

<a id="sym-1967847"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100296 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV::operator !=(PhysicalDeviceCudaKernelLaunchPropertiesNV const & rhs) const
```

AST · строки 100296–100299

```
100298 Возвращает !operator==( rhs )
```

<a id="sym-1967848"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::PhysicalDeviceCustomBorderColorFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100334 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::PhysicalDeviceCustomBorderColorFeaturesEXT(Bool32 customBorderColors_={},Bool32 customBorderColorWithoutFormat_={},void * pNext_=nullptr)
```

Границы Ctags · строки 100334–100341

```
100340 Пустое тело функции.
```

<a id="sym-1967849"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::PhysicalDeviceCustomBorderColorFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100343 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::PhysicalDeviceCustomBorderColorFeaturesEXT(PhysicalDeviceCustomBorderColorFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967850"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::PhysicalDeviceCustomBorderColorFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100345 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::PhysicalDeviceCustomBorderColorFeaturesEXT(VkPhysicalDeviceCustomBorderColorFeaturesEXT const & rhs)
```

AST · строки 100345–100348

```
100346 Инициализирует — : PhysicalDeviceCustomBorderColorFeaturesEXT( *reinterpret_cast<PhysicalDeviceCustomBorderColorFeaturesEXT const *>( &rhs ) )
100347 Пустое тело функции.
```

<a id="sym-1967851"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100350 · prototype

```
PhysicalDeviceCustomBorderColorFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator =(PhysicalDeviceCustomBorderColorFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967852"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100353 · function

```
PhysicalDeviceCustomBorderColorFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator =(VkPhysicalDeviceCustomBorderColorFeaturesEXT const & rhs)
```

Границы Ctags · строки 100353–100357

```
100355 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCustomBorderColorFeaturesEXT const *>( &rhs )
100356 Возвращает *this
```

<a id="sym-1967853"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100360 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCustomBorderColorFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 100360–100364

```
100362 Записывает в pNext значение pNext_
100363 Возвращает *this
```

<a id="sym-1967854"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100366 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCustomBorderColorFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 100366–100370

```
100368 Записывает в pNext значение pNext_
100369 Возвращает std::move( *this )
```

<a id="sym-1967855"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::setCustomBorderColors

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100372 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCustomBorderColorFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::setCustomBorderColors(Bool32 customBorderColors_)
```

Границы Ctags · строки 100372–100376

```
100374 Записывает в customBorderColors значение customBorderColors_
100375 Возвращает *this
```

<a id="sym-1967856"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::setCustomBorderColors

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100378 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCustomBorderColorFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::setCustomBorderColors(Bool32 customBorderColors_)
```

Границы Ctags · строки 100378–100382

```
100380 Записывает в customBorderColors значение customBorderColors_
100381 Возвращает std::move( *this )
```

<a id="sym-1967857"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::setCustomBorderColorWithoutFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100384 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCustomBorderColorFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::setCustomBorderColorWithoutFormat(Bool32 customBorderColorWithoutFormat_)
```

Границы Ctags · строки 100384–100389

```
100387 Записывает в customBorderColorWithoutFormat значение customBorderColorWithoutFormat_
100388 Возвращает *this
```

<a id="sym-1967858"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::setCustomBorderColorWithoutFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100391 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCustomBorderColorFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::setCustomBorderColorWithoutFormat(Bool32 customBorderColorWithoutFormat_)
```

Границы Ctags · строки 100391–100396

```
100394 Записывает в customBorderColorWithoutFormat значение customBorderColorWithoutFormat_
100395 Возвращает std::move( *this )
```

<a id="sym-1967859"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator VkPhysicalDeviceCustomBorderColorFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100399 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator VkPhysicalDeviceCustomBorderColorFeaturesEXT const&() const
```

Границы Ctags · строки 100399–100402

```
100401 Возвращает *reinterpret_cast<const VkPhysicalDeviceCustomBorderColorFeaturesEXT *>( this )
```

<a id="sym-1967860"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator VkPhysicalDeviceCustomBorderColorFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100404 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator VkPhysicalDeviceCustomBorderColorFeaturesEXT&()
```

Границы Ctags · строки 100404–100407

```
100406 Возвращает *reinterpret_cast<VkPhysicalDeviceCustomBorderColorFeaturesEXT *>( this )
```

<a id="sym-1967861"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator VkPhysicalDeviceCustomBorderColorFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100409 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator VkPhysicalDeviceCustomBorderColorFeaturesEXT const*() const
```

Границы Ctags · строки 100409–100412

```
100411 Возвращает reinterpret_cast<const VkPhysicalDeviceCustomBorderColorFeaturesEXT *>( this )
```

<a id="sym-1967862"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator VkPhysicalDeviceCustomBorderColorFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100414 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator VkPhysicalDeviceCustomBorderColorFeaturesEXT*()
```

Границы Ctags · строки 100414–100417

```
100416 Возвращает reinterpret_cast<VkPhysicalDeviceCustomBorderColorFeaturesEXT *>( this )
```

<a id="sym-1967863"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100420 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, customBorderColors, customBorderColorWithoutFormat . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 100420–100423

```
100422 Возвращает std::tie( sType, pNext, customBorderColors, customBorderColorWithoutFormat )
```

<a id="sym-1967864"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100427 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator <=>(PhysicalDeviceCustomBorderColorFeaturesEXT const &) const
```

Явное объявление · строки 100427–100427

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967865"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100429 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator ==(PhysicalDeviceCustomBorderColorFeaturesEXT const & rhs) const
```

AST · строки 100429–100437

```
100431 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
100432   Возвращает this->reflect() == rhs.reflect()
100433   Ветка препроцессора — # else
100434     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( customBorderColors == rhs.customBorderColors ) && ( customBorderColorWithoutFormat == rhs.customBorderColorWithoutFormat )
```

<a id="sym-1967866"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100439 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT::operator !=(PhysicalDeviceCustomBorderColorFeaturesEXT const & rhs) const
```

AST · строки 100439–100442

```
100441 Возвращает !operator==( rhs )
```

<a id="sym-1967867"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::PhysicalDeviceCustomBorderColorPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100476 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::PhysicalDeviceCustomBorderColorPropertiesEXT(uint32_t maxCustomBorderColorSamplers_={},void * pNext_=nullptr)
```

Границы Ctags · строки 100476–100481

```
100480 Пустое тело функции.
```

<a id="sym-1967868"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::PhysicalDeviceCustomBorderColorPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100483 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::PhysicalDeviceCustomBorderColorPropertiesEXT(PhysicalDeviceCustomBorderColorPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967869"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::PhysicalDeviceCustomBorderColorPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100485 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::PhysicalDeviceCustomBorderColorPropertiesEXT(VkPhysicalDeviceCustomBorderColorPropertiesEXT const & rhs)
```

AST · строки 100485–100488

```
100486 Инициализирует — : PhysicalDeviceCustomBorderColorPropertiesEXT( *reinterpret_cast<PhysicalDeviceCustomBorderColorPropertiesEXT const *>( &rhs ) )
100487 Пустое тело функции.
```

<a id="sym-1967870"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100490 · prototype

```
PhysicalDeviceCustomBorderColorPropertiesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator =(PhysicalDeviceCustomBorderColorPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967871"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100493 · function

```
PhysicalDeviceCustomBorderColorPropertiesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator =(VkPhysicalDeviceCustomBorderColorPropertiesEXT const & rhs)
```

Границы Ctags · строки 100493–100497

```
100495 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCustomBorderColorPropertiesEXT const *>( &rhs )
100496 Возвращает *this
```

<a id="sym-1967872"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator VkPhysicalDeviceCustomBorderColorPropertiesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100499 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator VkPhysicalDeviceCustomBorderColorPropertiesEXT const&() const
```

Границы Ctags · строки 100499–100502

```
100501 Возвращает *reinterpret_cast<const VkPhysicalDeviceCustomBorderColorPropertiesEXT *>( this )
```

<a id="sym-1967873"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator VkPhysicalDeviceCustomBorderColorPropertiesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100504 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator VkPhysicalDeviceCustomBorderColorPropertiesEXT&()
```

Границы Ctags · строки 100504–100507

```
100506 Возвращает *reinterpret_cast<VkPhysicalDeviceCustomBorderColorPropertiesEXT *>( this )
```

<a id="sym-1967874"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator VkPhysicalDeviceCustomBorderColorPropertiesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100509 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator VkPhysicalDeviceCustomBorderColorPropertiesEXT const*() const
```

Границы Ctags · строки 100509–100512

```
100511 Возвращает reinterpret_cast<const VkPhysicalDeviceCustomBorderColorPropertiesEXT *>( this )
```

<a id="sym-1967875"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator VkPhysicalDeviceCustomBorderColorPropertiesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100514 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator VkPhysicalDeviceCustomBorderColorPropertiesEXT*()
```

Границы Ctags · строки 100514–100517

```
100516 Возвращает reinterpret_cast<VkPhysicalDeviceCustomBorderColorPropertiesEXT *>( this )
```

<a id="sym-1967876"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100520 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxCustomBorderColorSamplers . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 100520–100523

```
100522 Возвращает std::tie( sType, pNext, maxCustomBorderColorSamplers )
```

<a id="sym-1967877"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100527 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator <=>(PhysicalDeviceCustomBorderColorPropertiesEXT const &) const
```

Явное объявление · строки 100527–100527

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967878"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100529 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator ==(PhysicalDeviceCustomBorderColorPropertiesEXT const & rhs) const
```

AST · строки 100529–100536

```
100531 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
100532   Возвращает this->reflect() == rhs.reflect()
100533   Ветка препроцессора — # else
100534     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( maxCustomBorderColorSamplers == rhs.maxCustomBorderColorSamplers )
```

<a id="sym-1967879"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100538 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT::operator !=(PhysicalDeviceCustomBorderColorPropertiesEXT const & rhs) const
```

AST · строки 100538–100541

```
100540 Возвращает !operator==( rhs )
```

<a id="sym-1967880"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::PhysicalDeviceCustomResolveFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100574 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::PhysicalDeviceCustomResolveFeaturesEXT(Bool32 customResolve_={},void * pNext_=nullptr)
```

Границы Ctags · строки 100574–100578

```
100577 Пустое тело функции.
```

<a id="sym-1967881"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::PhysicalDeviceCustomResolveFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100580 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::PhysicalDeviceCustomResolveFeaturesEXT(PhysicalDeviceCustomResolveFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967882"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::PhysicalDeviceCustomResolveFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100582 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::PhysicalDeviceCustomResolveFeaturesEXT(VkPhysicalDeviceCustomResolveFeaturesEXT const & rhs)
```

AST · строки 100582–100585

```
100583 Инициализирует — : PhysicalDeviceCustomResolveFeaturesEXT( *reinterpret_cast<PhysicalDeviceCustomResolveFeaturesEXT const *>( &rhs ) )
100584 Пустое тело функции.
```

<a id="sym-1967883"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100587 · prototype

```
PhysicalDeviceCustomResolveFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator =(PhysicalDeviceCustomResolveFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967884"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100590 · function

```
PhysicalDeviceCustomResolveFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator =(VkPhysicalDeviceCustomResolveFeaturesEXT const & rhs)
```

Границы Ctags · строки 100590–100594

```
100592 Записывает в *this значение *reinterpret_cast<PhysicalDeviceCustomResolveFeaturesEXT const *>( &rhs )
100593 Возвращает *this
```

<a id="sym-1967885"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100597 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCustomResolveFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 100597–100601

```
100599 Записывает в pNext значение pNext_
100600 Возвращает *this
```

<a id="sym-1967886"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100603 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCustomResolveFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 100603–100607

```
100605 Записывает в pNext значение pNext_
100606 Возвращает std::move( *this )
```

<a id="sym-1967887"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::setCustomResolve

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100609 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCustomResolveFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::setCustomResolve(Bool32 customResolve_)
```

Границы Ctags · строки 100609–100613

```
100611 Записывает в customResolve значение customResolve_
100612 Возвращает *this
```

<a id="sym-1967888"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::setCustomResolve

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100615 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceCustomResolveFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::setCustomResolve(Bool32 customResolve_)
```

Границы Ctags · строки 100615–100619

```
100617 Записывает в customResolve значение customResolve_
100618 Возвращает std::move( *this )
```

<a id="sym-1967889"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator VkPhysicalDeviceCustomResolveFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100622 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator VkPhysicalDeviceCustomResolveFeaturesEXT const&() const
```

Границы Ctags · строки 100622–100625

```
100624 Возвращает *reinterpret_cast<const VkPhysicalDeviceCustomResolveFeaturesEXT *>( this )
```

<a id="sym-1967890"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator VkPhysicalDeviceCustomResolveFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100627 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator VkPhysicalDeviceCustomResolveFeaturesEXT&()
```

Границы Ctags · строки 100627–100630

```
100629 Возвращает *reinterpret_cast<VkPhysicalDeviceCustomResolveFeaturesEXT *>( this )
```

<a id="sym-1967891"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator VkPhysicalDeviceCustomResolveFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100632 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator VkPhysicalDeviceCustomResolveFeaturesEXT const*() const
```

Границы Ctags · строки 100632–100635

```
100634 Возвращает reinterpret_cast<const VkPhysicalDeviceCustomResolveFeaturesEXT *>( this )
```

<a id="sym-1967892"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator VkPhysicalDeviceCustomResolveFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100637 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator VkPhysicalDeviceCustomResolveFeaturesEXT*()
```

Границы Ctags · строки 100637–100640

```
100639 Возвращает reinterpret_cast<VkPhysicalDeviceCustomResolveFeaturesEXT *>( this )
```

<a id="sym-1967893"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100643 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, customResolve . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 100643–100646

```
100645 Возвращает std::tie( sType, pNext, customResolve )
```

<a id="sym-1967894"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100650 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator <=>(PhysicalDeviceCustomResolveFeaturesEXT const &) const
```

Явное объявление · строки 100650–100650

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967895"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100652 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator ==(PhysicalDeviceCustomResolveFeaturesEXT const & rhs) const
```

AST · строки 100652–100659

```
100654 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
100655   Возвращает this->reflect() == rhs.reflect()
100656   Ветка препроцессора — # else
100657     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( customResolve == rhs.customResolve )
```

<a id="sym-1967896"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100661 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT::operator !=(PhysicalDeviceCustomResolveFeaturesEXT const & rhs) const
```

AST · строки 100661–100664

```
100663 Возвращает !operator==( rhs )
```

<a id="sym-1967897"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::PhysicalDeviceDataGraphFeaturesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100697 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::PhysicalDeviceDataGraphFeaturesARM(Bool32 dataGraph_={},Bool32 dataGraphUpdateAfterBind_={},Bool32 dataGraphSpecializationConstants_={},Bool32 dataGraphDescriptorBuffer_={},Bool32 dataGraphShaderModule_={},void * pNext_=nullptr)
```

Границы Ctags · строки 100697–100710

```
100709 Пустое тело функции.
```

<a id="sym-1967898"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::PhysicalDeviceDataGraphFeaturesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100712 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::PhysicalDeviceDataGraphFeaturesARM(PhysicalDeviceDataGraphFeaturesARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967899"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::PhysicalDeviceDataGraphFeaturesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100714 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::PhysicalDeviceDataGraphFeaturesARM(VkPhysicalDeviceDataGraphFeaturesARM const & rhs)
```

AST · строки 100714–100717

```
100715 Инициализирует — : PhysicalDeviceDataGraphFeaturesARM( *reinterpret_cast<PhysicalDeviceDataGraphFeaturesARM const *>( &rhs ) )
100716 Пустое тело функции.
```

<a id="sym-1967900"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100719 · prototype

```
PhysicalDeviceDataGraphFeaturesARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator =(PhysicalDeviceDataGraphFeaturesARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967901"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100722 · function

```
PhysicalDeviceDataGraphFeaturesARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator =(VkPhysicalDeviceDataGraphFeaturesARM const & rhs)
```

Границы Ctags · строки 100722–100726

```
100724 Записывает в *this значение *reinterpret_cast<PhysicalDeviceDataGraphFeaturesARM const *>( &rhs )
100725 Возвращает *this
```

<a id="sym-1967902"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100729 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphFeaturesARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setPNext(void * pNext_)
```

Границы Ctags · строки 100729–100733

```
100731 Записывает в pNext значение pNext_
100732 Возвращает *this
```

<a id="sym-1967903"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100735 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphFeaturesARM && VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setPNext(void * pNext_)
```

Границы Ctags · строки 100735–100739

```
100737 Записывает в pNext значение pNext_
100738 Возвращает std::move( *this )
```

<a id="sym-1967904"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraph

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100741 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphFeaturesARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraph(Bool32 dataGraph_)
```

Границы Ctags · строки 100741–100745

```
100743 Записывает в dataGraph значение dataGraph_
100744 Возвращает *this
```

<a id="sym-1967905"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraph

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100747 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphFeaturesARM && VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraph(Bool32 dataGraph_)
```

Границы Ctags · строки 100747–100751

```
100749 Записывает в dataGraph значение dataGraph_
100750 Возвращает std::move( *this )
```

<a id="sym-1967906"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraphUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100753 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphFeaturesARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraphUpdateAfterBind(Bool32 dataGraphUpdateAfterBind_)
```

Границы Ctags · строки 100753–100757

```
100755 Записывает в dataGraphUpdateAfterBind значение dataGraphUpdateAfterBind_
100756 Возвращает *this
```

<a id="sym-1967907"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraphUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100759 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphFeaturesARM && VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraphUpdateAfterBind(Bool32 dataGraphUpdateAfterBind_)
```

Границы Ctags · строки 100759–100763

```
100761 Записывает в dataGraphUpdateAfterBind значение dataGraphUpdateAfterBind_
100762 Возвращает std::move( *this )
```

<a id="sym-1967908"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraphSpecializationConstants

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100765 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphFeaturesARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraphSpecializationConstants(Bool32 dataGraphSpecializationConstants_)
```

Границы Ctags · строки 100765–100770

```
100768 Записывает в dataGraphSpecializationConstants значение dataGraphSpecializationConstants_
100769 Возвращает *this
```

<a id="sym-1967909"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraphSpecializationConstants

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100772 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphFeaturesARM && VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraphSpecializationConstants(Bool32 dataGraphSpecializationConstants_)
```

Границы Ctags · строки 100772–100777

```
100775 Записывает в dataGraphSpecializationConstants значение dataGraphSpecializationConstants_
100776 Возвращает std::move( *this )
```

<a id="sym-1967910"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraphDescriptorBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100779 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphFeaturesARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraphDescriptorBuffer(Bool32 dataGraphDescriptorBuffer_)
```

Границы Ctags · строки 100779–100783

```
100781 Записывает в dataGraphDescriptorBuffer значение dataGraphDescriptorBuffer_
100782 Возвращает *this
```

<a id="sym-1967911"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraphDescriptorBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100785 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphFeaturesARM && VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraphDescriptorBuffer(Bool32 dataGraphDescriptorBuffer_)
```

Границы Ctags · строки 100785–100789

```
100787 Записывает в dataGraphDescriptorBuffer значение dataGraphDescriptorBuffer_
100788 Возвращает std::move( *this )
```

<a id="sym-1967912"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraphShaderModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100791 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphFeaturesARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraphShaderModule(Bool32 dataGraphShaderModule_)
```

Границы Ctags · строки 100791–100795

```
100793 Записывает в dataGraphShaderModule значение dataGraphShaderModule_
100794 Возвращает *this
```

<a id="sym-1967913"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraphShaderModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100797 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphFeaturesARM && VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::setDataGraphShaderModule(Bool32 dataGraphShaderModule_)
```

Границы Ctags · строки 100797–100801

```
100799 Записывает в dataGraphShaderModule значение dataGraphShaderModule_
100800 Возвращает std::move( *this )
```

<a id="sym-1967914"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator VkPhysicalDeviceDataGraphFeaturesARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100804 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator VkPhysicalDeviceDataGraphFeaturesARM const&() const
```

Границы Ctags · строки 100804–100807

```
100806 Возвращает *reinterpret_cast<const VkPhysicalDeviceDataGraphFeaturesARM *>( this )
```

<a id="sym-1967915"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator VkPhysicalDeviceDataGraphFeaturesARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100809 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator VkPhysicalDeviceDataGraphFeaturesARM&()
```

Границы Ctags · строки 100809–100812

```
100811 Возвращает *reinterpret_cast<VkPhysicalDeviceDataGraphFeaturesARM *>( this )
```

<a id="sym-1967916"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator VkPhysicalDeviceDataGraphFeaturesARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100814 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator VkPhysicalDeviceDataGraphFeaturesARM const*() const
```

Границы Ctags · строки 100814–100817

```
100816 Возвращает reinterpret_cast<const VkPhysicalDeviceDataGraphFeaturesARM *>( this )
```

<a id="sym-1967917"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator VkPhysicalDeviceDataGraphFeaturesARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100819 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator VkPhysicalDeviceDataGraphFeaturesARM*()
```

Границы Ctags · строки 100819–100822

```
100821 Возвращает reinterpret_cast<VkPhysicalDeviceDataGraphFeaturesARM *>( this )
```

<a id="sym-1967918"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100826 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, dataGraph, dataGraphUpdateAfterBind, dataGraphSpecializationConstants, dataGraphDescriptorBuffer, dataGraphShaderModule . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100826–100829

```
100828 Возвращает std::tie( sType, pNext, dataGraph, dataGraphUpdateAfterBind, dataGraphSpecializationConstants, dataGraphDescriptorBuffer, dataGraphShaderModule )
```

<a id="sym-1967919"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100833 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator <=>(PhysicalDeviceDataGraphFeaturesARM const &) const
```

Явное объявление · строки 100833–100833

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967920"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100835 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator ==(PhysicalDeviceDataGraphFeaturesARM const & rhs) const
```

AST · строки 100835–100844

```
100837 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
100838   Возвращает this->reflect() == rhs.reflect()
100839   Ветка препроцессора — # else
100840     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( dataGraph == rhs.dataGraph ) && ( dataGraphUpdateAfterBind == rhs.dataGraphUpdateAfterBind ) && ( dataGraphSpecializationConstants == rhs.dataGraphSpecializationConstants ) && ( dataGraphDescriptorBuffer == rhs.dataGraphDescriptorBuffer ) && ( dataGraphShaderModule == rhs.dataGraphShaderModule )
```

<a id="sym-1967921"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100846 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM::operator !=(PhysicalDeviceDataGraphFeaturesARM const & rhs) const
```

AST · строки 100846–100849

```
100848 Возвращает !operator==( rhs )
```

<a id="sym-1967922"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::PhysicalDeviceDataGraphModelFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100886 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::PhysicalDeviceDataGraphModelFeaturesQCOM(Bool32 dataGraphModel_={},void * pNext_=nullptr)
```

Границы Ctags · строки 100886–100890

```
100889 Пустое тело функции.
```

<a id="sym-1967923"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::PhysicalDeviceDataGraphModelFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100892 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::PhysicalDeviceDataGraphModelFeaturesQCOM(PhysicalDeviceDataGraphModelFeaturesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967924"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::PhysicalDeviceDataGraphModelFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100894 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::PhysicalDeviceDataGraphModelFeaturesQCOM(VkPhysicalDeviceDataGraphModelFeaturesQCOM const & rhs)
```

AST · строки 100894–100897

```
100895 Инициализирует — : PhysicalDeviceDataGraphModelFeaturesQCOM( *reinterpret_cast<PhysicalDeviceDataGraphModelFeaturesQCOM const *>( &rhs ) )
100896 Пустое тело функции.
```

<a id="sym-1967925"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100899 · prototype

```
PhysicalDeviceDataGraphModelFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator =(PhysicalDeviceDataGraphModelFeaturesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967926"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100902 · function

```
PhysicalDeviceDataGraphModelFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator =(VkPhysicalDeviceDataGraphModelFeaturesQCOM const & rhs)
```

Границы Ctags · строки 100902–100906

```
100904 Записывает в *this значение *reinterpret_cast<PhysicalDeviceDataGraphModelFeaturesQCOM const *>( &rhs )
100905 Возвращает *this
```

<a id="sym-1967927"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100909 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphModelFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 100909–100913

```
100911 Записывает в pNext значение pNext_
100912 Возвращает *this
```

<a id="sym-1967928"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100915 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphModelFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 100915–100919

```
100917 Записывает в pNext значение pNext_
100918 Возвращает std::move( *this )
```

<a id="sym-1967929"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::setDataGraphModel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100921 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphModelFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::setDataGraphModel(Bool32 dataGraphModel_)
```

Границы Ctags · строки 100921–100925

```
100923 Записывает в dataGraphModel значение dataGraphModel_
100924 Возвращает *this
```

<a id="sym-1967930"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::setDataGraphModel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100927 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphModelFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::setDataGraphModel(Bool32 dataGraphModel_)
```

Границы Ctags · строки 100927–100931

```
100929 Записывает в dataGraphModel значение dataGraphModel_
100930 Возвращает std::move( *this )
```

<a id="sym-1967931"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator VkPhysicalDeviceDataGraphModelFeaturesQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100934 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator VkPhysicalDeviceDataGraphModelFeaturesQCOM const&() const
```

Границы Ctags · строки 100934–100937

```
100936 Возвращает *reinterpret_cast<const VkPhysicalDeviceDataGraphModelFeaturesQCOM *>( this )
```

<a id="sym-1967932"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator VkPhysicalDeviceDataGraphModelFeaturesQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100939 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator VkPhysicalDeviceDataGraphModelFeaturesQCOM&()
```

Границы Ctags · строки 100939–100942

```
100941 Возвращает *reinterpret_cast<VkPhysicalDeviceDataGraphModelFeaturesQCOM *>( this )
```

<a id="sym-1967933"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator VkPhysicalDeviceDataGraphModelFeaturesQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100944 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator VkPhysicalDeviceDataGraphModelFeaturesQCOM const*() const
```

Границы Ctags · строки 100944–100947

```
100946 Возвращает reinterpret_cast<const VkPhysicalDeviceDataGraphModelFeaturesQCOM *>( this )
```

<a id="sym-1967934"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator VkPhysicalDeviceDataGraphModelFeaturesQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100949 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator VkPhysicalDeviceDataGraphModelFeaturesQCOM*()
```

Границы Ctags · строки 100949–100952

```
100951 Возвращает reinterpret_cast<VkPhysicalDeviceDataGraphModelFeaturesQCOM *>( this )
```

<a id="sym-1967935"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100955 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, dataGraphModel . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 100955–100958

```
100957 Возвращает std::tie( sType, pNext, dataGraphModel )
```

<a id="sym-1967936"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100962 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator <=>(PhysicalDeviceDataGraphModelFeaturesQCOM const &) const
```

Явное объявление · строки 100962–100962

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967937"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100964 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator ==(PhysicalDeviceDataGraphModelFeaturesQCOM const & rhs) const
```

AST · строки 100964–100971

```
100966 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
100967   Возвращает this->reflect() == rhs.reflect()
100968   Ветка препроцессора — # else
100969     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( dataGraphModel == rhs.dataGraphModel )
```

<a id="sym-1967938"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 100973 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM::operator !=(PhysicalDeviceDataGraphModelFeaturesQCOM const & rhs) const
```

AST · строки 100973–100976

```
100975 Возвращает !operator==( rhs )
```

<a id="sym-1967939"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101009 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV(Bool32 dedicatedAllocationImageAliasing_={},void * pNext_=nullptr)
```

Границы Ctags · строки 101009–101014

```
101013 Пустое тело функции.
```

<a id="sym-1967940"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101016 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV(PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967941"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101019 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV(VkPhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV const & rhs)
```

AST · строки 101019–101022

```
101020 Инициализирует — : PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV( *reinterpret_cast<PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV const *>( &rhs ) )
101021 Пустое тело функции.
```

<a id="sym-1967942"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101025 · prototype

```
PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator =(PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967943"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101029 · function

```
PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator =(VkPhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV const & rhs)
```

AST · строки 101029–101033

```
101031 Записывает в *this значение *reinterpret_cast<PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV const *>( &rhs )
101032 Возвращает *this
```

<a id="sym-1967944"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101036 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 101036–101040

```
101038 Записывает в pNext значение pNext_
101039 Возвращает *this
```

<a id="sym-1967945"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101042 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::setPNext(void * pNext_)
```

Границы Ctags · строки 101042–101046

```
101044 Записывает в pNext значение pNext_
101045 Возвращает std::move( *this )
```

<a id="sym-1967946"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::setDedicatedAllocationImageAliasing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101049 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV & VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::setDedicatedAllocationImageAliasing(Bool32 dedicatedAllocationImageAliasing_)
```

AST · строки 101049–101054

```
101052 Записывает в dedicatedAllocationImageAliasing значение dedicatedAllocationImageAliasing_
101053 Возвращает *this
```

<a id="sym-1967947"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::setDedicatedAllocationImageAliasing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101057 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV && VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::setDedicatedAllocationImageAliasing(Bool32 dedicatedAllocationImageAliasing_)
```

AST · строки 101057–101062

```
101060 Записывает в dedicatedAllocationImageAliasing значение dedicatedAllocationImageAliasing_
101061 Возвращает std::move( *this )
```

<a id="sym-1967948"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator VkPhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101065 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator VkPhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV const&() const
```

Границы Ctags · строки 101065–101068

```
101067 Возвращает *reinterpret_cast<const VkPhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV *>( this )
```

<a id="sym-1967949"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator VkPhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101070 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator VkPhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV&()
```

Границы Ctags · строки 101070–101073

```
101072 Возвращает *reinterpret_cast<VkPhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV *>( this )
```

<a id="sym-1967950"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator VkPhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101075 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator VkPhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV const*() const
```

Границы Ctags · строки 101075–101078

```
101077 Возвращает reinterpret_cast<const VkPhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV *>( this )
```

<a id="sym-1967951"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator VkPhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101080 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator VkPhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV*()
```

Границы Ctags · строки 101080–101083

```
101082 Возвращает reinterpret_cast<VkPhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV *>( this )
```

<a id="sym-1967952"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101086 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, dedicatedAllocationImageAliasing . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101086–101089

```
101088 Возвращает std::tie( sType, pNext, dedicatedAllocationImageAliasing )
```

<a id="sym-1967953"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101093 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator <=>(PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV const &) const
```

Явное объявление · строки 101093–101093

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967954"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101095 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator ==(PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV const & rhs) const
```

AST · строки 101095–101102

```
101097 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
101098   Возвращает this->reflect() == rhs.reflect()
101099   Ветка препроцессора — # else
101100     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( dedicatedAllocationImageAliasing == rhs.dedicatedAllocationImageAliasing )
```

<a id="sym-1967955"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101104 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV::operator !=(PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV const & rhs) const
```

AST · строки 101104–101107

```
101106 Возвращает !operator==( rhs )
```

<a id="sym-1967956"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::PhysicalDeviceDenseGeometryFormatFeaturesAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101141 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::PhysicalDeviceDenseGeometryFormatFeaturesAMDX(Bool32 denseGeometryFormat_={},void * pNext_=nullptr)
```

Границы Ctags · строки 101141–101145

```
101144 Пустое тело функции.
```

<a id="sym-1967957"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::PhysicalDeviceDenseGeometryFormatFeaturesAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101148 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::PhysicalDeviceDenseGeometryFormatFeaturesAMDX(PhysicalDeviceDenseGeometryFormatFeaturesAMDX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967958"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::PhysicalDeviceDenseGeometryFormatFeaturesAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101150 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::PhysicalDeviceDenseGeometryFormatFeaturesAMDX(VkPhysicalDeviceDenseGeometryFormatFeaturesAMDX const & rhs)
```

AST · строки 101150–101153

```
101151 Инициализирует — : PhysicalDeviceDenseGeometryFormatFeaturesAMDX( *reinterpret_cast<PhysicalDeviceDenseGeometryFormatFeaturesAMDX const *>( &rhs ) )
101152 Пустое тело функции.
```

<a id="sym-1967959"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101155 · prototype

```
PhysicalDeviceDenseGeometryFormatFeaturesAMDX & VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator =(PhysicalDeviceDenseGeometryFormatFeaturesAMDX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967960"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101158 · function

```
PhysicalDeviceDenseGeometryFormatFeaturesAMDX & VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator =(VkPhysicalDeviceDenseGeometryFormatFeaturesAMDX const & rhs)
```

Границы Ctags · строки 101158–101162

```
101160 Записывает в *this значение *reinterpret_cast<PhysicalDeviceDenseGeometryFormatFeaturesAMDX const *>( &rhs )
101161 Возвращает *this
```

<a id="sym-1967961"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101165 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDenseGeometryFormatFeaturesAMDX & VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::setPNext(void * pNext_)
```

Границы Ctags · строки 101165–101169

```
101167 Записывает в pNext значение pNext_
101168 Возвращает *this
```

<a id="sym-1967962"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101171 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDenseGeometryFormatFeaturesAMDX && VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::setPNext(void * pNext_)
```

Границы Ctags · строки 101171–101175

```
101173 Записывает в pNext значение pNext_
101174 Возвращает std::move( *this )
```

<a id="sym-1967963"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::setDenseGeometryFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101177 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDenseGeometryFormatFeaturesAMDX & VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::setDenseGeometryFormat(Bool32 denseGeometryFormat_)
```

Границы Ctags · строки 101177–101181

```
101179 Записывает в denseGeometryFormat значение denseGeometryFormat_
101180 Возвращает *this
```

<a id="sym-1967964"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::setDenseGeometryFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101183 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDenseGeometryFormatFeaturesAMDX && VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::setDenseGeometryFormat(Bool32 denseGeometryFormat_)
```

Границы Ctags · строки 101183–101187

```
101185 Записывает в denseGeometryFormat значение denseGeometryFormat_
101186 Возвращает std::move( *this )
```

<a id="sym-1967965"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator VkPhysicalDeviceDenseGeometryFormatFeaturesAMDX const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101190 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator VkPhysicalDeviceDenseGeometryFormatFeaturesAMDX const&() const
```

Границы Ctags · строки 101190–101193

```
101192 Возвращает *reinterpret_cast<const VkPhysicalDeviceDenseGeometryFormatFeaturesAMDX *>( this )
```

<a id="sym-1967966"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator VkPhysicalDeviceDenseGeometryFormatFeaturesAMDX&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101195 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator VkPhysicalDeviceDenseGeometryFormatFeaturesAMDX&()
```

Границы Ctags · строки 101195–101198

```
101197 Возвращает *reinterpret_cast<VkPhysicalDeviceDenseGeometryFormatFeaturesAMDX *>( this )
```

<a id="sym-1967967"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator VkPhysicalDeviceDenseGeometryFormatFeaturesAMDX const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101200 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator VkPhysicalDeviceDenseGeometryFormatFeaturesAMDX const*() const
```

Границы Ctags · строки 101200–101203

```
101202 Возвращает reinterpret_cast<const VkPhysicalDeviceDenseGeometryFormatFeaturesAMDX *>( this )
```

<a id="sym-1967968"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator VkPhysicalDeviceDenseGeometryFormatFeaturesAMDX*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101205 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator VkPhysicalDeviceDenseGeometryFormatFeaturesAMDX*()
```

Границы Ctags · строки 101205–101208

```
101207 Возвращает reinterpret_cast<VkPhysicalDeviceDenseGeometryFormatFeaturesAMDX *>( this )
```

<a id="sym-1967969"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101211 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, denseGeometryFormat . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101211–101214

```
101213 Возвращает std::tie( sType, pNext, denseGeometryFormat )
```

<a id="sym-1967970"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101218 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator <=>(PhysicalDeviceDenseGeometryFormatFeaturesAMDX const &) const
```

Явное объявление · строки 101218–101218

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967971"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101220 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator ==(PhysicalDeviceDenseGeometryFormatFeaturesAMDX const & rhs) const
```

AST · строки 101220–101227

```
101222 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
101223   Возвращает this->reflect() == rhs.reflect()
101224   Ветка препроцессора — # else
101225     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( denseGeometryFormat == rhs.denseGeometryFormat )
```

<a id="sym-1967972"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101229 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX::operator !=(PhysicalDeviceDenseGeometryFormatFeaturesAMDX const & rhs) const
```

AST · строки 101229–101232

```
101231 Возвращает !operator==( rhs )
```

<a id="sym-1967973"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::PhysicalDeviceDepthBiasControlFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101266 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::PhysicalDeviceDepthBiasControlFeaturesEXT(Bool32 depthBiasControl_={},Bool32 leastRepresentableValueForceUnormRepresentation_={},Bool32 floatRepresentation_={},Bool32 depthBiasExact_={},void * pNext_=nullptr)
```

Границы Ctags · строки 101266–101277

```
101276 Пустое тело функции.
```

<a id="sym-1967974"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::PhysicalDeviceDepthBiasControlFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101279 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::PhysicalDeviceDepthBiasControlFeaturesEXT(PhysicalDeviceDepthBiasControlFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967975"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::PhysicalDeviceDepthBiasControlFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101281 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::PhysicalDeviceDepthBiasControlFeaturesEXT(VkPhysicalDeviceDepthBiasControlFeaturesEXT const & rhs)
```

AST · строки 101281–101284

```
101282 Инициализирует — : PhysicalDeviceDepthBiasControlFeaturesEXT( *reinterpret_cast<PhysicalDeviceDepthBiasControlFeaturesEXT const *>( &rhs ) )
101283 Пустое тело функции.
```

<a id="sym-1967976"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101286 · prototype

```
PhysicalDeviceDepthBiasControlFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator =(PhysicalDeviceDepthBiasControlFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967977"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101289 · function

```
PhysicalDeviceDepthBiasControlFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator =(VkPhysicalDeviceDepthBiasControlFeaturesEXT const & rhs)
```

Границы Ctags · строки 101289–101293

```
101291 Записывает в *this значение *reinterpret_cast<PhysicalDeviceDepthBiasControlFeaturesEXT const *>( &rhs )
101292 Возвращает *this
```

<a id="sym-1967978"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101296 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDepthBiasControlFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 101296–101300

```
101298 Записывает в pNext значение pNext_
101299 Возвращает *this
```

<a id="sym-1967979"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101302 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDepthBiasControlFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 101302–101306

```
101304 Записывает в pNext значение pNext_
101305 Возвращает std::move( *this )
```

<a id="sym-1967980"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setDepthBiasControl

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101308 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDepthBiasControlFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setDepthBiasControl(Bool32 depthBiasControl_)
```

Границы Ctags · строки 101308–101312

```
101310 Записывает в depthBiasControl значение depthBiasControl_
101311 Возвращает *this
```

<a id="sym-1967981"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setDepthBiasControl

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101314 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDepthBiasControlFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setDepthBiasControl(Bool32 depthBiasControl_)
```

Границы Ctags · строки 101314–101318

```
101316 Записывает в depthBiasControl значение depthBiasControl_
101317 Возвращает std::move( *this )
```

<a id="sym-1967982"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setLeastRepresentableValueForceUnormRepresentation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101321 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDepthBiasControlFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setLeastRepresentableValueForceUnormRepresentation(Bool32 leastRepresentableValueForceUnormRepresentation_)
```

AST · строки 101321–101326

```
101324 Записывает в leastRepresentableValueForceUnormRepresentation значение leastRepresentableValueForceUnormRepresentation_
101325 Возвращает *this
```

<a id="sym-1967983"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setLeastRepresentableValueForceUnormRepresentation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101329 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDepthBiasControlFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setLeastRepresentableValueForceUnormRepresentation(Bool32 leastRepresentableValueForceUnormRepresentation_)
```

AST · строки 101329–101334

```
101332 Записывает в leastRepresentableValueForceUnormRepresentation значение leastRepresentableValueForceUnormRepresentation_
101333 Возвращает std::move( *this )
```

<a id="sym-1967984"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setFloatRepresentation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101336 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDepthBiasControlFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setFloatRepresentation(Bool32 floatRepresentation_)
```

Границы Ctags · строки 101336–101340

```
101338 Записывает в floatRepresentation значение floatRepresentation_
101339 Возвращает *this
```

<a id="sym-1967985"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setFloatRepresentation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101342 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDepthBiasControlFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setFloatRepresentation(Bool32 floatRepresentation_)
```

Границы Ctags · строки 101342–101346

```
101344 Записывает в floatRepresentation значение floatRepresentation_
101345 Возвращает std::move( *this )
```

<a id="sym-1967986"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setDepthBiasExact

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101348 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDepthBiasControlFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setDepthBiasExact(Bool32 depthBiasExact_)
```

Границы Ctags · строки 101348–101352

```
101350 Записывает в depthBiasExact значение depthBiasExact_
101351 Возвращает *this
```

<a id="sym-1967987"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setDepthBiasExact

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101354 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDepthBiasControlFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::setDepthBiasExact(Bool32 depthBiasExact_)
```

Границы Ctags · строки 101354–101358

```
101356 Записывает в depthBiasExact значение depthBiasExact_
101357 Возвращает std::move( *this )
```

<a id="sym-1967988"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator VkPhysicalDeviceDepthBiasControlFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101361 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator VkPhysicalDeviceDepthBiasControlFeaturesEXT const&() const
```

Границы Ctags · строки 101361–101364

```
101363 Возвращает *reinterpret_cast<const VkPhysicalDeviceDepthBiasControlFeaturesEXT *>( this )
```

<a id="sym-1967989"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator VkPhysicalDeviceDepthBiasControlFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101366 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator VkPhysicalDeviceDepthBiasControlFeaturesEXT&()
```

Границы Ctags · строки 101366–101369

```
101368 Возвращает *reinterpret_cast<VkPhysicalDeviceDepthBiasControlFeaturesEXT *>( this )
```

<a id="sym-1967990"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator VkPhysicalDeviceDepthBiasControlFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101371 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator VkPhysicalDeviceDepthBiasControlFeaturesEXT const*() const
```

Границы Ctags · строки 101371–101374

```
101373 Возвращает reinterpret_cast<const VkPhysicalDeviceDepthBiasControlFeaturesEXT *>( this )
```

<a id="sym-1967991"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator VkPhysicalDeviceDepthBiasControlFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101376 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator VkPhysicalDeviceDepthBiasControlFeaturesEXT*()
```

Границы Ctags · строки 101376–101379

```
101378 Возвращает reinterpret_cast<VkPhysicalDeviceDepthBiasControlFeaturesEXT *>( this )
```

<a id="sym-1967992"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101382 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, depthBiasControl, leastRepresentableValueForceUnormRepresentation, floatRepresentation, depthBiasExact . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101382–101385

```
101384 Возвращает std::tie( sType, pNext, depthBiasControl, leastRepresentableValueForceUnormRepresentation, floatRepresentation, depthBiasExact )
```

<a id="sym-1967993"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101389 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator <=>(PhysicalDeviceDepthBiasControlFeaturesEXT const &) const
```

Явное объявление · строки 101389–101389

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1967994"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101391 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator ==(PhysicalDeviceDepthBiasControlFeaturesEXT const & rhs) const
```

AST · строки 101391–101400

```
101393 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
101394   Возвращает this->reflect() == rhs.reflect()
101395   Ветка препроцессора — # else
101396     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( depthBiasControl == rhs.depthBiasControl ) && ( leastRepresentableValueForceUnormRepresentation == rhs.leastRepresentableValueForceUnormRepresentation ) && ( floatRepresentation == rhs.floatRepresentation ) && ( depthBiasExact == rhs.depthBiasExact )
```

<a id="sym-1967995"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101402 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT::operator !=(PhysicalDeviceDepthBiasControlFeaturesEXT const & rhs) const
```

AST · строки 101402–101405

```
101404 Возвращает !operator==( rhs )
```

<a id="sym-1967996"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthClampControlFeaturesEXT::PhysicalDeviceDepthClampControlFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101441 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthClampControlFeaturesEXT::PhysicalDeviceDepthClampControlFeaturesEXT(Bool32 depthClampControl_={},void * pNext_=nullptr)
```

Границы Ctags · строки 101441–101445

```
101444 Пустое тело функции.
```

<a id="sym-1967997"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthClampControlFeaturesEXT::PhysicalDeviceDepthClampControlFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101447 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthClampControlFeaturesEXT::PhysicalDeviceDepthClampControlFeaturesEXT(PhysicalDeviceDepthClampControlFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967998"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthClampControlFeaturesEXT::PhysicalDeviceDepthClampControlFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101449 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthClampControlFeaturesEXT::PhysicalDeviceDepthClampControlFeaturesEXT(VkPhysicalDeviceDepthClampControlFeaturesEXT const & rhs)
```

AST · строки 101449–101452

```
101450 Инициализирует — : PhysicalDeviceDepthClampControlFeaturesEXT( *reinterpret_cast<PhysicalDeviceDepthClampControlFeaturesEXT const *>( &rhs ) )
101451 Пустое тело функции.
```

<a id="sym-1967999"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthClampControlFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101454 · prototype

```
PhysicalDeviceDepthClampControlFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthClampControlFeaturesEXT::operator =(PhysicalDeviceDepthClampControlFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1968000"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthClampControlFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 101457 · function

```
PhysicalDeviceDepthClampControlFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthClampControlFeaturesEXT::operator =(VkPhysicalDeviceDepthClampControlFeaturesEXT const & rhs)
```

Границы Ctags · строки 101457–101461

```
101459 Записывает в *this значение *reinterpret_cast<PhysicalDeviceDepthClampControlFeaturesEXT const *>( &rhs )
101460 Возвращает *this
```

