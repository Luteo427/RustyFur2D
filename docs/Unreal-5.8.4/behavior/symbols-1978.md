# Записи 1977001–1978000

[По модулям](README.md) · [Предыдущий том](symbols-1977.md) · [Следующий том](symbols-1979.md)

<a id="sym-1977001"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator VkSamplerCustomBorderColorIndexCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174048 · function

```
VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator VkSamplerCustomBorderColorIndexCreateInfoEXT&()
```

Границы Ctags · строки 174048–174051

```
174050 Возвращает *reinterpret_cast<VkSamplerCustomBorderColorIndexCreateInfoEXT *>( this )
```

<a id="sym-1977002"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator VkSamplerCustomBorderColorIndexCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174053 · function

```
VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator VkSamplerCustomBorderColorIndexCreateInfoEXT const*() const
```

Границы Ctags · строки 174053–174056

```
174055 Возвращает reinterpret_cast<const VkSamplerCustomBorderColorIndexCreateInfoEXT *>( this )
```

<a id="sym-1977003"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator VkSamplerCustomBorderColorIndexCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174058 · function

```
VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator VkSamplerCustomBorderColorIndexCreateInfoEXT*()
```

Границы Ctags · строки 174058–174061

```
174060 Возвращает reinterpret_cast<VkSamplerCustomBorderColorIndexCreateInfoEXT *>( this )
```

<a id="sym-1977004"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174064 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, index . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 174064–174067

```
174066 Возвращает std::tie( sType, pNext, index )
```

<a id="sym-1977005"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174071 · prototype

```
auto VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator <=>(SamplerCustomBorderColorIndexCreateInfoEXT const &) const
```

Явное объявление · строки 174071–174071

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977006"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174073 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator ==(SamplerCustomBorderColorIndexCreateInfoEXT const & rhs) const
```

AST · строки 174073–174080

```
174075 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
174076   Возвращает this->reflect() == rhs.reflect()
174077   Ветка препроцессора — # else
174078     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( index == rhs.index )
```

<a id="sym-1977007"></a>

## VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174082 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT::operator !=(SamplerCustomBorderColorIndexCreateInfoEXT const & rhs) const
```

AST · строки 174082–174085

```
174084 Возвращает !operator==( rhs )
```

<a id="sym-1977008"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::SamplerReductionModeCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174118 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::SamplerReductionModeCreateInfo(SamplerReductionMode reductionMode_=SamplerReductionMode::eWeightedAverage,const void * pNext_=nullptr)
```

Границы Ctags · строки 174118–174123

```
174122 Пустое тело функции.
```

<a id="sym-1977009"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::SamplerReductionModeCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174125 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::SamplerReductionModeCreateInfo(SamplerReductionModeCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977010"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::SamplerReductionModeCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174127 · function

```
VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::SamplerReductionModeCreateInfo(VkSamplerReductionModeCreateInfo const & rhs)
```

AST · строки 174127–174130

```
174128 Инициализирует — : SamplerReductionModeCreateInfo( *reinterpret_cast<SamplerReductionModeCreateInfo const *>( &rhs ) )
174129 Пустое тело функции.
```

<a id="sym-1977011"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174132 · prototype

```
SamplerReductionModeCreateInfo & VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator =(SamplerReductionModeCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977012"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174135 · function

```
SamplerReductionModeCreateInfo & VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator =(VkSamplerReductionModeCreateInfo const & rhs)
```

Границы Ctags · строки 174135–174139

```
174137 Записывает в *this значение *reinterpret_cast<SamplerReductionModeCreateInfo const *>( &rhs )
174138 Возвращает *this
```

<a id="sym-1977013"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174142 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerReductionModeCreateInfo & VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 174142–174146

```
174144 Записывает в pNext значение pNext_
174145 Возвращает *this
```

<a id="sym-1977014"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174148 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerReductionModeCreateInfo && VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 174148–174152

```
174150 Записывает в pNext значение pNext_
174151 Возвращает std::move( *this )
```

<a id="sym-1977015"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::setReductionMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174154 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerReductionModeCreateInfo & VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::setReductionMode(SamplerReductionMode reductionMode_)
```

Границы Ctags · строки 174154–174158

```
174156 Записывает в reductionMode значение reductionMode_
174157 Возвращает *this
```

<a id="sym-1977016"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::setReductionMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174160 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerReductionModeCreateInfo && VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::setReductionMode(SamplerReductionMode reductionMode_)
```

Границы Ctags · строки 174160–174164

```
174162 Записывает в reductionMode значение reductionMode_
174163 Возвращает std::move( *this )
```

<a id="sym-1977017"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator VkSamplerReductionModeCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174167 · function

```
VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator VkSamplerReductionModeCreateInfo const&() const
```

Границы Ctags · строки 174167–174170

```
174169 Возвращает *reinterpret_cast<const VkSamplerReductionModeCreateInfo *>( this )
```

<a id="sym-1977018"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator VkSamplerReductionModeCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174172 · function

```
VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator VkSamplerReductionModeCreateInfo&()
```

Границы Ctags · строки 174172–174175

```
174174 Возвращает *reinterpret_cast<VkSamplerReductionModeCreateInfo *>( this )
```

<a id="sym-1977019"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator VkSamplerReductionModeCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174177 · function

```
VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator VkSamplerReductionModeCreateInfo const*() const
```

Границы Ctags · строки 174177–174180

```
174179 Возвращает reinterpret_cast<const VkSamplerReductionModeCreateInfo *>( this )
```

<a id="sym-1977020"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator VkSamplerReductionModeCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174182 · function

```
VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator VkSamplerReductionModeCreateInfo*()
```

Границы Ctags · строки 174182–174185

```
174184 Возвращает reinterpret_cast<VkSamplerReductionModeCreateInfo *>( this )
```

<a id="sym-1977021"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174188 · function

```
std::tuple<StructureType const &,const void * const &,SamplerReductionMode const &> VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, reductionMode . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 174188–174191

```
174190 Возвращает std::tie( sType, pNext, reductionMode )
```

<a id="sym-1977022"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174195 · prototype

```
auto VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator <=>(SamplerReductionModeCreateInfo const &) const
```

Явное объявление · строки 174195–174195

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977023"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174197 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator ==(SamplerReductionModeCreateInfo const & rhs) const
```

AST · строки 174197–174204

```
174199 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
174200   Возвращает this->reflect() == rhs.reflect()
174201   Ветка препроцессора — # else
174202     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( reductionMode == rhs.reductionMode )
```

<a id="sym-1977024"></a>

## VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174206 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo::operator !=(SamplerReductionModeCreateInfo const & rhs) const
```

AST · строки 174206–174209

```
174208 Возвращает !operator==( rhs )
```

<a id="sym-1977025"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::SamplerYcbcrConversionCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174244 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::SamplerYcbcrConversionCreateInfo(Format format_=Format::eUndefined,SamplerYcbcrModelConversion ycbcrModel_=SamplerYcbcrModelConversion::eRgbIdentity,SamplerYcbcrRange ycbcrRange_=SamplerYcbcrRange::eItuFull,ComponentMapping components_={},ChromaLocation xChromaOffset_=ChromaLocation::eCositedEven,ChromaLocation yChromaOffset_=ChromaLocation::eCositedEven,Filter chromaFilter_=Filter::eNearest,Bool32 forceExplicitReconstruction_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 174244–174263

```
174262 Пустое тело функции.
```

<a id="sym-1977026"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::SamplerYcbcrConversionCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174265 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::SamplerYcbcrConversionCreateInfo(SamplerYcbcrConversionCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977027"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::SamplerYcbcrConversionCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174267 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::SamplerYcbcrConversionCreateInfo(VkSamplerYcbcrConversionCreateInfo const & rhs)
```

AST · строки 174267–174270

```
174268 Инициализирует — : SamplerYcbcrConversionCreateInfo( *reinterpret_cast<SamplerYcbcrConversionCreateInfo const *>( &rhs ) )
174269 Пустое тело функции.
```

<a id="sym-1977028"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174272 · prototype

```
SamplerYcbcrConversionCreateInfo & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator =(SamplerYcbcrConversionCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977029"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174275 · function

```
SamplerYcbcrConversionCreateInfo & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator =(VkSamplerYcbcrConversionCreateInfo const & rhs)
```

Границы Ctags · строки 174275–174279

```
174277 Записывает в *this значение *reinterpret_cast<SamplerYcbcrConversionCreateInfo const *>( &rhs )
174278 Возвращает *this
```

<a id="sym-1977030"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174282 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 174282–174286

```
174284 Записывает в pNext значение pNext_
174285 Возвращает *this
```

<a id="sym-1977031"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174288 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo && VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 174288–174292

```
174290 Записывает в pNext значение pNext_
174291 Возвращает std::move( *this )
```

<a id="sym-1977032"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174294 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setFormat(Format format_)
```

Границы Ctags · строки 174294–174298

```
174296 Записывает в format значение format_
174297 Возвращает *this
```

<a id="sym-1977033"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174300 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo && VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setFormat(Format format_)
```

Границы Ctags · строки 174300–174304

```
174302 Записывает в format значение format_
174303 Возвращает std::move( *this )
```

<a id="sym-1977034"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setYcbcrModel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174306 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setYcbcrModel(SamplerYcbcrModelConversion ycbcrModel_)
```

Границы Ctags · строки 174306–174310

```
174308 Записывает в ycbcrModel значение ycbcrModel_
174309 Возвращает *this
```

<a id="sym-1977035"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setYcbcrModel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174312 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo && VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setYcbcrModel(SamplerYcbcrModelConversion ycbcrModel_)
```

Границы Ctags · строки 174312–174316

```
174314 Записывает в ycbcrModel значение ycbcrModel_
174315 Возвращает std::move( *this )
```

<a id="sym-1977036"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setYcbcrRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174318 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setYcbcrRange(SamplerYcbcrRange ycbcrRange_)
```

Границы Ctags · строки 174318–174322

```
174320 Записывает в ycbcrRange значение ycbcrRange_
174321 Возвращает *this
```

<a id="sym-1977037"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setYcbcrRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174324 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo && VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setYcbcrRange(SamplerYcbcrRange ycbcrRange_)
```

Границы Ctags · строки 174324–174328

```
174326 Записывает в ycbcrRange значение ycbcrRange_
174327 Возвращает std::move( *this )
```

<a id="sym-1977038"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setComponents

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174330 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setComponents(ComponentMapping const & components_)
```

Границы Ctags · строки 174330–174334

```
174332 Записывает в components значение components_
174333 Возвращает *this
```

<a id="sym-1977039"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setComponents

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174336 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo && VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setComponents(ComponentMapping const & components_)
```

Границы Ctags · строки 174336–174340

```
174338 Записывает в components значение components_
174339 Возвращает std::move( *this )
```

<a id="sym-1977040"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setXChromaOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174342 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setXChromaOffset(ChromaLocation xChromaOffset_)
```

Границы Ctags · строки 174342–174346

```
174344 Записывает в xChromaOffset значение xChromaOffset_
174345 Возвращает *this
```

<a id="sym-1977041"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setXChromaOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174348 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo && VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setXChromaOffset(ChromaLocation xChromaOffset_)
```

Границы Ctags · строки 174348–174352

```
174350 Записывает в xChromaOffset значение xChromaOffset_
174351 Возвращает std::move( *this )
```

<a id="sym-1977042"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setYChromaOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174354 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setYChromaOffset(ChromaLocation yChromaOffset_)
```

Границы Ctags · строки 174354–174358

```
174356 Записывает в yChromaOffset значение yChromaOffset_
174357 Возвращает *this
```

<a id="sym-1977043"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setYChromaOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174360 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo && VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setYChromaOffset(ChromaLocation yChromaOffset_)
```

Границы Ctags · строки 174360–174364

```
174362 Записывает в yChromaOffset значение yChromaOffset_
174363 Возвращает std::move( *this )
```

<a id="sym-1977044"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setChromaFilter

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174366 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setChromaFilter(Filter chromaFilter_)
```

Границы Ctags · строки 174366–174370

```
174368 Записывает в chromaFilter значение chromaFilter_
174369 Возвращает *this
```

<a id="sym-1977045"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setChromaFilter

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174372 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo && VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setChromaFilter(Filter chromaFilter_)
```

Границы Ctags · строки 174372–174376

```
174374 Записывает в chromaFilter значение chromaFilter_
174375 Возвращает std::move( *this )
```

<a id="sym-1977046"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setForceExplicitReconstruction

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174378 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setForceExplicitReconstruction(Bool32 forceExplicitReconstruction_)
```

Границы Ctags · строки 174378–174382

```
174380 Записывает в forceExplicitReconstruction значение forceExplicitReconstruction_
174381 Возвращает *this
```

<a id="sym-1977047"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setForceExplicitReconstruction

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174384 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionCreateInfo && VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::setForceExplicitReconstruction(Bool32 forceExplicitReconstruction_)
```

Границы Ctags · строки 174384–174388

```
174386 Записывает в forceExplicitReconstruction значение forceExplicitReconstruction_
174387 Возвращает std::move( *this )
```

<a id="sym-1977048"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator VkSamplerYcbcrConversionCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174391 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator VkSamplerYcbcrConversionCreateInfo const&() const
```

Границы Ctags · строки 174391–174394

```
174393 Возвращает *reinterpret_cast<const VkSamplerYcbcrConversionCreateInfo *>( this )
```

<a id="sym-1977049"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator VkSamplerYcbcrConversionCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174396 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator VkSamplerYcbcrConversionCreateInfo&()
```

Границы Ctags · строки 174396–174399

```
174398 Возвращает *reinterpret_cast<VkSamplerYcbcrConversionCreateInfo *>( this )
```

<a id="sym-1977050"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator VkSamplerYcbcrConversionCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174401 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator VkSamplerYcbcrConversionCreateInfo const*() const
```

Границы Ctags · строки 174401–174404

```
174403 Возвращает reinterpret_cast<const VkSamplerYcbcrConversionCreateInfo *>( this )
```

<a id="sym-1977051"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator VkSamplerYcbcrConversionCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174406 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator VkSamplerYcbcrConversionCreateInfo*()
```

Границы Ctags · строки 174406–174409

```
174408 Возвращает reinterpret_cast<VkSamplerYcbcrConversionCreateInfo *>( this )
```

<a id="sym-1977052"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174422 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, format, ycbcrModel, ycbcrRange, components, xChromaOffset, yChromaOffset, chromaFilter, forceExplicitReconstruction . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174422–174425

```
174424 Возвращает std::tie( sType, pNext, format, ycbcrModel, ycbcrRange, components, xChromaOffset, yChromaOffset, chromaFilter, forceExplicitReconstruction )
```

<a id="sym-1977053"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174429 · prototype

```
auto VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator <=>(SamplerYcbcrConversionCreateInfo const &) const
```

Явное объявление · строки 174429–174429

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977054"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174431 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator ==(SamplerYcbcrConversionCreateInfo const & rhs) const
```

AST · строки 174431–174441

```
174433 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
174434   Возвращает this->reflect() == rhs.reflect()
174435   Ветка препроцессора — # else
174436     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( format == rhs.format ) && ( ycbcrModel == rhs.ycbcrModel ) && ( ycbcrRange == rhs.ycbcrRange ) && ( components == rhs.components ) && ( xChromaOffset == rhs.xChromaOffset ) && ( yChromaOffset == rhs.yChromaOffset ) && ( chromaFilter == rhs.chromaFilter ) && ( forceExplicitReconstruction == rhs.forceExplicitReconstruction )
```

<a id="sym-1977055"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174443 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo::operator !=(SamplerYcbcrConversionCreateInfo const & rhs) const
```

AST · строки 174443–174446

```
174445 Возвращает !operator==( rhs )
```

<a id="sym-1977056"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::SamplerYcbcrConversionImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174488 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::SamplerYcbcrConversionImageFormatProperties(uint32_t combinedImageSamplerDescriptorCount_={},void * pNext_=nullptr)
```

Границы Ctags · строки 174488–174493

```
174492 Пустое тело функции.
```

<a id="sym-1977057"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::SamplerYcbcrConversionImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174495 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::SamplerYcbcrConversionImageFormatProperties(SamplerYcbcrConversionImageFormatProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977058"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::SamplerYcbcrConversionImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174497 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::SamplerYcbcrConversionImageFormatProperties(VkSamplerYcbcrConversionImageFormatProperties const & rhs)
```

AST · строки 174497–174500

```
174498 Инициализирует — : SamplerYcbcrConversionImageFormatProperties( *reinterpret_cast<SamplerYcbcrConversionImageFormatProperties const *>( &rhs ) )
174499 Пустое тело функции.
```

<a id="sym-1977059"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174502 · prototype

```
SamplerYcbcrConversionImageFormatProperties & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator =(SamplerYcbcrConversionImageFormatProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977060"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174505 · function

```
SamplerYcbcrConversionImageFormatProperties & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator =(VkSamplerYcbcrConversionImageFormatProperties const & rhs)
```

Границы Ctags · строки 174505–174509

```
174507 Записывает в *this значение *reinterpret_cast<SamplerYcbcrConversionImageFormatProperties const *>( &rhs )
174508 Возвращает *this
```

<a id="sym-1977061"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator VkSamplerYcbcrConversionImageFormatProperties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174511 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator VkSamplerYcbcrConversionImageFormatProperties const&() const
```

Границы Ctags · строки 174511–174514

```
174513 Возвращает *reinterpret_cast<const VkSamplerYcbcrConversionImageFormatProperties *>( this )
```

<a id="sym-1977062"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator VkSamplerYcbcrConversionImageFormatProperties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174516 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator VkSamplerYcbcrConversionImageFormatProperties&()
```

Границы Ctags · строки 174516–174519

```
174518 Возвращает *reinterpret_cast<VkSamplerYcbcrConversionImageFormatProperties *>( this )
```

<a id="sym-1977063"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator VkSamplerYcbcrConversionImageFormatProperties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174521 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator VkSamplerYcbcrConversionImageFormatProperties const*() const
```

Границы Ctags · строки 174521–174524

```
174523 Возвращает reinterpret_cast<const VkSamplerYcbcrConversionImageFormatProperties *>( this )
```

<a id="sym-1977064"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator VkSamplerYcbcrConversionImageFormatProperties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174526 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator VkSamplerYcbcrConversionImageFormatProperties*()
```

Границы Ctags · строки 174526–174529

```
174528 Возвращает reinterpret_cast<VkSamplerYcbcrConversionImageFormatProperties *>( this )
```

<a id="sym-1977065"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174532 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, combinedImageSamplerDescriptorCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 174532–174535

```
174534 Возвращает std::tie( sType, pNext, combinedImageSamplerDescriptorCount )
```

<a id="sym-1977066"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174539 · prototype

```
auto VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator <=>(SamplerYcbcrConversionImageFormatProperties const &) const
```

Явное объявление · строки 174539–174539

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977067"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174541 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator ==(SamplerYcbcrConversionImageFormatProperties const & rhs) const
```

AST · строки 174541–174548

```
174543 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
174544   Возвращает this->reflect() == rhs.reflect()
174545   Ветка препроцессора — # else
174546     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( combinedImageSamplerDescriptorCount == rhs.combinedImageSamplerDescriptorCount )
```

<a id="sym-1977068"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174550 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties::operator !=(SamplerYcbcrConversionImageFormatProperties const & rhs) const
```

AST · строки 174550–174553

```
174552 Возвращает !operator==( rhs )
```

<a id="sym-1977069"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::SamplerYcbcrConversionInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174587 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::SamplerYcbcrConversionInfo(SamplerYcbcrConversion conversion_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 174587–174591

```
174590 Пустое тело функции.
```

<a id="sym-1977070"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::SamplerYcbcrConversionInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174593 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::SamplerYcbcrConversionInfo(SamplerYcbcrConversionInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977071"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::SamplerYcbcrConversionInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174595 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::SamplerYcbcrConversionInfo(VkSamplerYcbcrConversionInfo const & rhs)
```

AST · строки 174595–174598

```
174596 Инициализирует — : SamplerYcbcrConversionInfo( *reinterpret_cast<SamplerYcbcrConversionInfo const *>( &rhs ) )
174597 Пустое тело функции.
```

<a id="sym-1977072"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174600 · prototype

```
SamplerYcbcrConversionInfo & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator =(SamplerYcbcrConversionInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977073"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174603 · function

```
SamplerYcbcrConversionInfo & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator =(VkSamplerYcbcrConversionInfo const & rhs)
```

Границы Ctags · строки 174603–174607

```
174605 Записывает в *this значение *reinterpret_cast<SamplerYcbcrConversionInfo const *>( &rhs )
174606 Возвращает *this
```

<a id="sym-1977074"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174610 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionInfo & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 174610–174614

```
174612 Записывает в pNext значение pNext_
174613 Возвращает *this
```

<a id="sym-1977075"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174616 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionInfo && VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 174616–174620

```
174618 Записывает в pNext значение pNext_
174619 Возвращает std::move( *this )
```

<a id="sym-1977076"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::setConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174622 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionInfo & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::setConversion(SamplerYcbcrConversion conversion_)
```

Границы Ctags · строки 174622–174626

```
174624 Записывает в conversion значение conversion_
174625 Возвращает *this
```

<a id="sym-1977077"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::setConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174628 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionInfo && VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::setConversion(SamplerYcbcrConversion conversion_)
```

Границы Ctags · строки 174628–174632

```
174630 Записывает в conversion значение conversion_
174631 Возвращает std::move( *this )
```

<a id="sym-1977078"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator VkSamplerYcbcrConversionInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174635 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator VkSamplerYcbcrConversionInfo const&() const
```

Границы Ctags · строки 174635–174638

```
174637 Возвращает *reinterpret_cast<const VkSamplerYcbcrConversionInfo *>( this )
```

<a id="sym-1977079"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator VkSamplerYcbcrConversionInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174640 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator VkSamplerYcbcrConversionInfo&()
```

Границы Ctags · строки 174640–174643

```
174642 Возвращает *reinterpret_cast<VkSamplerYcbcrConversionInfo *>( this )
```

<a id="sym-1977080"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator VkSamplerYcbcrConversionInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174645 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator VkSamplerYcbcrConversionInfo const*() const
```

Границы Ctags · строки 174645–174648

```
174647 Возвращает reinterpret_cast<const VkSamplerYcbcrConversionInfo *>( this )
```

<a id="sym-1977081"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator VkSamplerYcbcrConversionInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174650 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator VkSamplerYcbcrConversionInfo*()
```

Границы Ctags · строки 174650–174653

```
174652 Возвращает reinterpret_cast<VkSamplerYcbcrConversionInfo *>( this )
```

<a id="sym-1977082"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174656 · function

```
std::tuple<StructureType const &,const void * const &,SamplerYcbcrConversion const &> VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, conversion . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 174656–174659

```
174658 Возвращает std::tie( sType, pNext, conversion )
```

<a id="sym-1977083"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174663 · prototype

```
auto VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator <=>(SamplerYcbcrConversionInfo const &) const
```

Явное объявление · строки 174663–174663

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977084"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174665 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator ==(SamplerYcbcrConversionInfo const & rhs) const
```

AST · строки 174665–174672

```
174667 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
174668   Возвращает this->reflect() == rhs.reflect()
174669   Ветка препроцессора — # else
174670     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( conversion == rhs.conversion )
```

<a id="sym-1977085"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174674 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo::operator !=(SamplerYcbcrConversionInfo const & rhs) const
```

AST · строки 174674–174677

```
174676 Возвращает !operator==( rhs )
```

<a id="sym-1977086"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174712 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM(Bool32 enableYDegamma_={},Bool32 enableCbCrDegamma_={},void * pNext_=nullptr)
```

Границы Ctags · строки 174712–174719

```
174718 Пустое тело функции.
```

<a id="sym-1977087"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174722 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM(SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977088"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174724 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM(VkSamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM const & rhs)
```

AST · строки 174724–174727

```
174725 Инициализирует — : SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM( *reinterpret_cast<SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM const *>( &rhs ) )
174726 Пустое тело функции.
```

<a id="sym-1977089"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174729 · prototype

```
SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator =(SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977090"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174732 · function

```
SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator =(VkSamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM const & rhs)
```

Границы Ctags · строки 174732–174736

```
174734 Записывает в *this значение *reinterpret_cast<SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM const *>( &rhs )
174735 Возвращает *this
```

<a id="sym-1977091"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174739 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 174739–174743

```
174741 Записывает в pNext значение pNext_
174742 Возвращает *this
```

<a id="sym-1977092"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174745 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM && VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 174745–174749

```
174747 Записывает в pNext значение pNext_
174748 Возвращает std::move( *this )
```

<a id="sym-1977093"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::setEnableYDegamma

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174751 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::setEnableYDegamma(Bool32 enableYDegamma_)
```

Границы Ctags · строки 174751–174755

```
174753 Записывает в enableYDegamma значение enableYDegamma_
174754 Возвращает *this
```

<a id="sym-1977094"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::setEnableYDegamma

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174757 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM && VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::setEnableYDegamma(Bool32 enableYDegamma_)
```

Границы Ctags · строки 174757–174761

```
174759 Записывает в enableYDegamma значение enableYDegamma_
174760 Возвращает std::move( *this )
```

<a id="sym-1977095"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::setEnableCbCrDegamma

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174763 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM & VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::setEnableCbCrDegamma(Bool32 enableCbCrDegamma_)
```

Границы Ctags · строки 174763–174767

```
174765 Записывает в enableCbCrDegamma значение enableCbCrDegamma_
174766 Возвращает *this
```

<a id="sym-1977096"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::setEnableCbCrDegamma

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174769 · function

```
VULKAN_HPP_CONSTEXPR_14 SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM && VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::setEnableCbCrDegamma(Bool32 enableCbCrDegamma_)
```

Границы Ctags · строки 174769–174773

```
174771 Записывает в enableCbCrDegamma значение enableCbCrDegamma_
174772 Возвращает std::move( *this )
```

<a id="sym-1977097"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator VkSamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174776 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator VkSamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM const&() const
```

Границы Ctags · строки 174776–174779

```
174778 Возвращает *reinterpret_cast<const VkSamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM *>( this )
```

<a id="sym-1977098"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator VkSamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174781 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator VkSamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM&()
```

Границы Ctags · строки 174781–174784

```
174783 Возвращает *reinterpret_cast<VkSamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM *>( this )
```

<a id="sym-1977099"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator VkSamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174786 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator VkSamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM const*() const
```

Границы Ctags · строки 174786–174789

```
174788 Возвращает reinterpret_cast<const VkSamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM *>( this )
```

<a id="sym-1977100"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator VkSamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174791 · function

```
VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator VkSamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM*()
```

Границы Ctags · строки 174791–174794

```
174793 Возвращает reinterpret_cast<VkSamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM *>( this )
```

<a id="sym-1977101"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174797 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, enableYDegamma, enableCbCrDegamma . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 174797–174800

```
174799 Возвращает std::tie( sType, pNext, enableYDegamma, enableCbCrDegamma )
```

<a id="sym-1977102"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174804 · prototype

```
auto VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator <=>(SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM const &) const
```

Явное объявление · строки 174804–174804

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977103"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174806 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator ==(SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM const & rhs) const
```

AST · строки 174806–174813

```
174808 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
174809   Возвращает this->reflect() == rhs.reflect()
174810   Ветка препроцессора — # else
174811     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( enableYDegamma == rhs.enableYDegamma ) && ( enableCbCrDegamma == rhs.enableCbCrDegamma )
```

<a id="sym-1977104"></a>

## VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174815 · function

```
bool VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM::operator !=(SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM const & rhs) const
```

AST · строки 174815–174818

```
174817 Возвращает !operator==( rhs )
```

<a id="sym-1977105"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::ScreenBufferFormatPropertiesQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174853 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::ScreenBufferFormatPropertiesQNX(Format format_=Format::eUndefined,uint64_t externalFormat_={},uint64_t screenUsage_={},FormatFeatureFlags formatFeatures_={},ComponentMapping samplerYcbcrConversionComponents_={},SamplerYcbcrModelConversion suggestedYcbcrModel_=SamplerYcbcrModelConversion::eRgbIdentity,SamplerYcbcrRange suggestedYcbcrRange_=SamplerYcbcrRange::eItuFull,ChromaLocation suggestedXChromaOffset_=ChromaLocation::eCositedEven,ChromaLocation suggestedYChromaOffset_=ChromaLocation::eCositedEven,void * pNext_=nullptr)
```

Границы Ctags · строки 174853–174874

```
174873 Пустое тело функции.
```

<a id="sym-1977106"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::ScreenBufferFormatPropertiesQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174876 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::ScreenBufferFormatPropertiesQNX(ScreenBufferFormatPropertiesQNX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977107"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::ScreenBufferFormatPropertiesQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174878 · function

```
VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::ScreenBufferFormatPropertiesQNX(VkScreenBufferFormatPropertiesQNX const & rhs)
```

AST · строки 174878–174881

```
174879 Инициализирует — : ScreenBufferFormatPropertiesQNX( *reinterpret_cast<ScreenBufferFormatPropertiesQNX const *>( &rhs ) )
174880 Пустое тело функции.
```

<a id="sym-1977108"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174883 · prototype

```
ScreenBufferFormatPropertiesQNX & VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator =(ScreenBufferFormatPropertiesQNX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977109"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174886 · function

```
ScreenBufferFormatPropertiesQNX & VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator =(VkScreenBufferFormatPropertiesQNX const & rhs)
```

Границы Ctags · строки 174886–174890

```
174888 Записывает в *this значение *reinterpret_cast<ScreenBufferFormatPropertiesQNX const *>( &rhs )
174889 Возвращает *this
```

<a id="sym-1977110"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator VkScreenBufferFormatPropertiesQNX const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174892 · function

```
VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator VkScreenBufferFormatPropertiesQNX const&() const
```

Границы Ctags · строки 174892–174895

```
174894 Возвращает *reinterpret_cast<const VkScreenBufferFormatPropertiesQNX *>( this )
```

<a id="sym-1977111"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator VkScreenBufferFormatPropertiesQNX&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174897 · function

```
VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator VkScreenBufferFormatPropertiesQNX&()
```

Границы Ctags · строки 174897–174900

```
174899 Возвращает *reinterpret_cast<VkScreenBufferFormatPropertiesQNX *>( this )
```

<a id="sym-1977112"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator VkScreenBufferFormatPropertiesQNX const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174902 · function

```
VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator VkScreenBufferFormatPropertiesQNX const*() const
```

Границы Ctags · строки 174902–174905

```
174904 Возвращает reinterpret_cast<const VkScreenBufferFormatPropertiesQNX *>( this )
```

<a id="sym-1977113"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator VkScreenBufferFormatPropertiesQNX*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174907 · function

```
VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator VkScreenBufferFormatPropertiesQNX*()
```

Границы Ctags · строки 174907–174910

```
174909 Возвращает reinterpret_cast<VkScreenBufferFormatPropertiesQNX *>( this )
```

<a id="sym-1977114"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174924 · function

```
VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, format, externalFormat, screenUsage, formatFeatures, samplerYcbcrConversionComponents, suggestedYcbcrModel, suggestedYcbcrRange, suggestedXChromaOffset, suggestedYChromaOffset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174924–174937

```
174926 Возвращает std::tie( sType, pNext, format, externalFormat, screenUsage, formatFeatures, samplerYcbcrConversionComponents, suggestedYcbcrModel, suggestedYcbcrRange, suggestedXChromaOffset, suggestedYChromaOffset )
```

<a id="sym-1977115"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174941 · prototype

```
auto VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator <=>(ScreenBufferFormatPropertiesQNX const &) const
```

Явное объявление · строки 174941–174941

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977116"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174943 · function

```
bool VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator ==(ScreenBufferFormatPropertiesQNX const & rhs) const
```

AST · строки 174943–174954

```
174945 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
174946   Возвращает this->reflect() == rhs.reflect()
174947   Ветка препроцессора — # else
174948     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( format == rhs.format ) && ( externalFormat == rhs.externalFormat ) && ( screenUsage == rhs.screenUsage ) && ( formatFeatures == rhs.formatFeatures ) && ( samplerYcbcrConversionComponents == rhs.samplerYcbcrConversionComponents ) && ( suggestedYcbcrModel == rhs.suggestedYcbcrModel ) && ( suggestedYcbcrRange == rhs.suggestedYcbcrRange ) && ( suggestedXChromaOffset == rhs.suggestedXChromaOffset ) && ( suggestedYChromaOffset == rhs.suggestedYChromaOffset )
```

<a id="sym-1977117"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 174956 · function

```
bool VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX::operator !=(ScreenBufferFormatPropertiesQNX const & rhs) const
```

AST · строки 174956–174959

```
174958 Возвращает !operator==( rhs )
```

<a id="sym-1977118"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::ScreenBufferPropertiesQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175002 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::ScreenBufferPropertiesQNX(DeviceSize allocationSize_={},uint32_t memoryTypeBits_={},void * pNext_=nullptr)
```

AST · строки 175002–175007

```
175003 Инициализирует — : pNext{ pNext_ } , allocationSize{ allocationSize_ } , memoryTypeBits{ memoryTypeBits_ }
175006 Пустое тело функции.
```

<a id="sym-1977119"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::ScreenBufferPropertiesQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175009 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::ScreenBufferPropertiesQNX(ScreenBufferPropertiesQNX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977120"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::ScreenBufferPropertiesQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175011 · function

```
VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::ScreenBufferPropertiesQNX(VkScreenBufferPropertiesQNX const & rhs)
```

AST · строки 175011–175014

```
175012 Инициализирует — : ScreenBufferPropertiesQNX( *reinterpret_cast<ScreenBufferPropertiesQNX const *>( &rhs ) )
175013 Пустое тело функции.
```

<a id="sym-1977121"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175016 · prototype

```
ScreenBufferPropertiesQNX & VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator =(ScreenBufferPropertiesQNX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977122"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175019 · function

```
ScreenBufferPropertiesQNX & VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator =(VkScreenBufferPropertiesQNX const & rhs)
```

Границы Ctags · строки 175019–175023

```
175021 Записывает в *this значение *reinterpret_cast<ScreenBufferPropertiesQNX const *>( &rhs )
175022 Возвращает *this
```

<a id="sym-1977123"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator VkScreenBufferPropertiesQNX const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175025 · function

```
VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator VkScreenBufferPropertiesQNX const&() const
```

Границы Ctags · строки 175025–175028

```
175027 Возвращает *reinterpret_cast<const VkScreenBufferPropertiesQNX *>( this )
```

<a id="sym-1977124"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator VkScreenBufferPropertiesQNX&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175030 · function

```
VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator VkScreenBufferPropertiesQNX&()
```

Границы Ctags · строки 175030–175033

```
175032 Возвращает *reinterpret_cast<VkScreenBufferPropertiesQNX *>( this )
```

<a id="sym-1977125"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator VkScreenBufferPropertiesQNX const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175035 · function

```
VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator VkScreenBufferPropertiesQNX const*() const
```

Границы Ctags · строки 175035–175038

```
175037 Возвращает reinterpret_cast<const VkScreenBufferPropertiesQNX *>( this )
```

<a id="sym-1977126"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator VkScreenBufferPropertiesQNX*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175040 · function

```
VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator VkScreenBufferPropertiesQNX*()
```

Границы Ctags · строки 175040–175043

```
175042 Возвращает reinterpret_cast<VkScreenBufferPropertiesQNX *>( this )
```

<a id="sym-1977127"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175046 · function

```
std::tuple<StructureType const &,void * const &,DeviceSize const &,uint32_t const &> VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, allocationSize, memoryTypeBits . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 175046–175049

```
175048 Возвращает std::tie( sType, pNext, allocationSize, memoryTypeBits )
```

<a id="sym-1977128"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175053 · prototype

```
auto VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator <=>(ScreenBufferPropertiesQNX const &) const
```

Явное объявление · строки 175053–175053

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977129"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175055 · function

```
bool VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator ==(ScreenBufferPropertiesQNX const & rhs) const
```

AST · строки 175055–175062

```
175057 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
175058   Возвращает this->reflect() == rhs.reflect()
175059   Ветка препроцессора — # else
175060     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( allocationSize == rhs.allocationSize ) && ( memoryTypeBits == rhs.memoryTypeBits )
```

<a id="sym-1977130"></a>

## VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175064 · function

```
bool VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX::operator !=(ScreenBufferPropertiesQNX const & rhs) const
```

AST · строки 175064–175067

```
175066 Возвращает !operator==( rhs )
```

<a id="sym-1977131"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::ScreenSurfaceCreateInfoQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175102 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::ScreenSurfaceCreateInfoQNX(ScreenSurfaceCreateFlagsQNX flags_={},struct _screen_context * context_={},struct _screen_window * window_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 175102–175111

```
175110 Пустое тело функции.
```

<a id="sym-1977132"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::ScreenSurfaceCreateInfoQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175113 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::ScreenSurfaceCreateInfoQNX(ScreenSurfaceCreateInfoQNX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977133"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::ScreenSurfaceCreateInfoQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175115 · function

```
VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::ScreenSurfaceCreateInfoQNX(VkScreenSurfaceCreateInfoQNX const & rhs)
```

AST · строки 175115–175118

```
175116 Инициализирует — : ScreenSurfaceCreateInfoQNX( *reinterpret_cast<ScreenSurfaceCreateInfoQNX const *>( &rhs ) )
175117 Пустое тело функции.
```

<a id="sym-1977134"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175120 · prototype

```
ScreenSurfaceCreateInfoQNX & VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator =(ScreenSurfaceCreateInfoQNX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977135"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175123 · function

```
ScreenSurfaceCreateInfoQNX & VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator =(VkScreenSurfaceCreateInfoQNX const & rhs)
```

Границы Ctags · строки 175123–175127

```
175125 Записывает в *this значение *reinterpret_cast<ScreenSurfaceCreateInfoQNX const *>( &rhs )
175126 Возвращает *this
```

<a id="sym-1977136"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175130 · function

```
VULKAN_HPP_CONSTEXPR_14 ScreenSurfaceCreateInfoQNX & VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::setPNext(const void * pNext_)
```

Границы Ctags · строки 175130–175134

```
175132 Записывает в pNext значение pNext_
175133 Возвращает *this
```

<a id="sym-1977137"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175136 · function

```
VULKAN_HPP_CONSTEXPR_14 ScreenSurfaceCreateInfoQNX && VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::setPNext(const void * pNext_)
```

Границы Ctags · строки 175136–175140

```
175138 Записывает в pNext значение pNext_
175139 Возвращает std::move( *this )
```

<a id="sym-1977138"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175142 · function

```
VULKAN_HPP_CONSTEXPR_14 ScreenSurfaceCreateInfoQNX & VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::setFlags(ScreenSurfaceCreateFlagsQNX flags_)
```

Границы Ctags · строки 175142–175146

```
175144 Записывает в flags значение flags_
175145 Возвращает *this
```

<a id="sym-1977139"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175148 · function

```
VULKAN_HPP_CONSTEXPR_14 ScreenSurfaceCreateInfoQNX && VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::setFlags(ScreenSurfaceCreateFlagsQNX flags_)
```

Границы Ctags · строки 175148–175152

```
175150 Записывает в flags значение flags_
175151 Возвращает std::move( *this )
```

<a id="sym-1977140"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::setContext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175154 · function

```
VULKAN_HPP_CONSTEXPR_14 ScreenSurfaceCreateInfoQNX & VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::setContext(struct _screen_context * context_)
```

Границы Ctags · строки 175154–175158

```
175156 Записывает в context значение context_
175157 Возвращает *this
```

<a id="sym-1977141"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::setContext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175160 · function

```
VULKAN_HPP_CONSTEXPR_14 ScreenSurfaceCreateInfoQNX && VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::setContext(struct _screen_context * context_)
```

Границы Ctags · строки 175160–175164

```
175162 Записывает в context значение context_
175163 Возвращает std::move( *this )
```

<a id="sym-1977142"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::setWindow

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175166 · function

```
VULKAN_HPP_CONSTEXPR_14 ScreenSurfaceCreateInfoQNX & VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::setWindow(struct _screen_window * window_)
```

Границы Ctags · строки 175166–175170

```
175168 Записывает в window значение window_
175169 Возвращает *this
```

<a id="sym-1977143"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::setWindow

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175172 · function

```
VULKAN_HPP_CONSTEXPR_14 ScreenSurfaceCreateInfoQNX && VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::setWindow(struct _screen_window * window_)
```

Границы Ctags · строки 175172–175176

```
175174 Записывает в window значение window_
175175 Возвращает std::move( *this )
```

<a id="sym-1977144"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator VkScreenSurfaceCreateInfoQNX const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175179 · function

```
VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator VkScreenSurfaceCreateInfoQNX const&() const
```

Границы Ctags · строки 175179–175182

```
175181 Возвращает *reinterpret_cast<const VkScreenSurfaceCreateInfoQNX *>( this )
```

<a id="sym-1977145"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator VkScreenSurfaceCreateInfoQNX&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175184 · function

```
VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator VkScreenSurfaceCreateInfoQNX&()
```

Границы Ctags · строки 175184–175187

```
175186 Возвращает *reinterpret_cast<VkScreenSurfaceCreateInfoQNX *>( this )
```

<a id="sym-1977146"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator VkScreenSurfaceCreateInfoQNX const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175189 · function

```
VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator VkScreenSurfaceCreateInfoQNX const*() const
```

Границы Ctags · строки 175189–175192

```
175191 Возвращает reinterpret_cast<const VkScreenSurfaceCreateInfoQNX *>( this )
```

<a id="sym-1977147"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator VkScreenSurfaceCreateInfoQNX*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175194 · function

```
VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator VkScreenSurfaceCreateInfoQNX*()
```

Границы Ctags · строки 175194–175197

```
175196 Возвращает reinterpret_cast<VkScreenSurfaceCreateInfoQNX *>( this )
```

<a id="sym-1977148"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175202 · function

```
std::tuple<StructureType const &,const void * const &,ScreenSurfaceCreateFlagsQNX const &,struct _screen_context * const &,struct _screen_window * const &> VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, context, window . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175202–175205

```
175204 Возвращает std::tie( sType, pNext, flags, context, window )
```

<a id="sym-1977149"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175209 · prototype

```
auto VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator <=>(ScreenSurfaceCreateInfoQNX const &) const
```

Явное объявление · строки 175209–175209

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977150"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175211 · function

```
bool VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator ==(ScreenSurfaceCreateInfoQNX const & rhs) const
```

AST · строки 175211–175218

```
175213 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
175214   Возвращает this->reflect() == rhs.reflect()
175215   Ветка препроцессора — # else
175216     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( context == rhs.context ) && ( window == rhs.window )
```

<a id="sym-1977151"></a>

## VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175220 · function

```
bool VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX::operator !=(ScreenSurfaceCreateInfoQNX const & rhs) const
```

AST · строки 175220–175223

```
175222 Возвращает !operator==( rhs )
```

<a id="sym-1977152"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::SemaphoreCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175258 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::SemaphoreCreateInfo(SemaphoreCreateFlags flags_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 175258–175262

```
175261 Пустое тело функции.
```

<a id="sym-1977153"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::SemaphoreCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175264 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::SemaphoreCreateInfo(SemaphoreCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977154"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::SemaphoreCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175266 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::SemaphoreCreateInfo(VkSemaphoreCreateInfo const & rhs)
```

AST · строки 175266–175268

```
175266 Инициализирует — : SemaphoreCreateInfo( *reinterpret_cast<SemaphoreCreateInfo const *>( &rhs ) )
175267 Пустое тело функции.
```

<a id="sym-1977155"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175270 · prototype

```
SemaphoreCreateInfo & VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator =(SemaphoreCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977156"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175273 · function

```
SemaphoreCreateInfo & VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator =(VkSemaphoreCreateInfo const & rhs)
```

Границы Ctags · строки 175273–175277

```
175275 Записывает в *this значение *reinterpret_cast<SemaphoreCreateInfo const *>( &rhs )
175276 Возвращает *this
```

<a id="sym-1977157"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175280 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreCreateInfo & VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 175280–175284

```
175282 Записывает в pNext значение pNext_
175283 Возвращает *this
```

<a id="sym-1977158"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175286 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreCreateInfo && VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 175286–175290

```
175288 Записывает в pNext значение pNext_
175289 Возвращает std::move( *this )
```

<a id="sym-1977159"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175292 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreCreateInfo & VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::setFlags(SemaphoreCreateFlags flags_)
```

Границы Ctags · строки 175292–175296

```
175294 Записывает в flags значение flags_
175295 Возвращает *this
```

<a id="sym-1977160"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175298 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreCreateInfo && VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::setFlags(SemaphoreCreateFlags flags_)
```

Границы Ctags · строки 175298–175302

```
175300 Записывает в flags значение flags_
175301 Возвращает std::move( *this )
```

<a id="sym-1977161"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator VkSemaphoreCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175305 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator VkSemaphoreCreateInfo const&() const
```

Границы Ctags · строки 175305–175308

```
175307 Возвращает *reinterpret_cast<const VkSemaphoreCreateInfo *>( this )
```

<a id="sym-1977162"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator VkSemaphoreCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175310 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator VkSemaphoreCreateInfo&()
```

Границы Ctags · строки 175310–175313

```
175312 Возвращает *reinterpret_cast<VkSemaphoreCreateInfo *>( this )
```

<a id="sym-1977163"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator VkSemaphoreCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175315 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator VkSemaphoreCreateInfo const*() const
```

Границы Ctags · строки 175315–175318

```
175317 Возвращает reinterpret_cast<const VkSemaphoreCreateInfo *>( this )
```

<a id="sym-1977164"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator VkSemaphoreCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175320 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator VkSemaphoreCreateInfo*()
```

Границы Ctags · строки 175320–175323

```
175322 Возвращает reinterpret_cast<VkSemaphoreCreateInfo *>( this )
```

<a id="sym-1977165"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175326 · function

```
std::tuple<StructureType const &,const void * const &,SemaphoreCreateFlags const &> VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 175326–175329

```
175328 Возвращает std::tie( sType, pNext, flags )
```

<a id="sym-1977166"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175333 · prototype

```
auto VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator <=>(SemaphoreCreateInfo const &) const
```

Явное объявление · строки 175333–175333

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977167"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175335 · function

```
bool VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator ==(SemaphoreCreateInfo const & rhs) const
```

AST · строки 175335–175342

```
175337 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
175338   Возвращает this->reflect() == rhs.reflect()
175339   Ветка препроцессора — # else
175340     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags )
```

<a id="sym-1977168"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175344 · function

```
bool VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo::operator !=(SemaphoreCreateInfo const & rhs) const
```

AST · строки 175344–175347

```
175346 Возвращает !operator==( rhs )
```

<a id="sym-1977169"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::SemaphoreGetFdInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175379 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::SemaphoreGetFdInfoKHR(Semaphore semaphore_={},ExternalSemaphoreHandleTypeFlagBits handleType_=ExternalSemaphoreHandleTypeFlagBits::eOpaqueFd,const void * pNext_=nullptr)
```

Границы Ctags · строки 175379–175386

```
175385 Пустое тело функции.
```

<a id="sym-1977170"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::SemaphoreGetFdInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175388 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::SemaphoreGetFdInfoKHR(SemaphoreGetFdInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977171"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::SemaphoreGetFdInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175390 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::SemaphoreGetFdInfoKHR(VkSemaphoreGetFdInfoKHR const & rhs)
```

AST · строки 175390–175393

```
175391 Инициализирует — : SemaphoreGetFdInfoKHR( *reinterpret_cast<SemaphoreGetFdInfoKHR const *>( &rhs ) )
175392 Пустое тело функции.
```

<a id="sym-1977172"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175395 · prototype

```
SemaphoreGetFdInfoKHR & VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator =(SemaphoreGetFdInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977173"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175398 · function

```
SemaphoreGetFdInfoKHR & VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator =(VkSemaphoreGetFdInfoKHR const & rhs)
```

Границы Ctags · строки 175398–175402

```
175400 Записывает в *this значение *reinterpret_cast<SemaphoreGetFdInfoKHR const *>( &rhs )
175401 Возвращает *this
```

<a id="sym-1977174"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175405 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetFdInfoKHR & VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 175405–175409

```
175407 Записывает в pNext значение pNext_
175408 Возвращает *this
```

<a id="sym-1977175"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175411 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetFdInfoKHR && VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 175411–175415

```
175413 Записывает в pNext значение pNext_
175414 Возвращает std::move( *this )
```

<a id="sym-1977176"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175417 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetFdInfoKHR & VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 175417–175421

```
175419 Записывает в semaphore значение semaphore_
175420 Возвращает *this
```

<a id="sym-1977177"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175423 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetFdInfoKHR && VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 175423–175427

```
175425 Записывает в semaphore значение semaphore_
175426 Возвращает std::move( *this )
```

<a id="sym-1977178"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175429 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetFdInfoKHR & VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::setHandleType(ExternalSemaphoreHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 175429–175433

```
175431 Записывает в handleType значение handleType_
175432 Возвращает *this
```

<a id="sym-1977179"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175435 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetFdInfoKHR && VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::setHandleType(ExternalSemaphoreHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 175435–175439

```
175437 Записывает в handleType значение handleType_
175438 Возвращает std::move( *this )
```

<a id="sym-1977180"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator VkSemaphoreGetFdInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175442 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator VkSemaphoreGetFdInfoKHR const&() const
```

Границы Ctags · строки 175442–175445

```
175444 Возвращает *reinterpret_cast<const VkSemaphoreGetFdInfoKHR *>( this )
```

<a id="sym-1977181"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator VkSemaphoreGetFdInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175447 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator VkSemaphoreGetFdInfoKHR&()
```

Границы Ctags · строки 175447–175450

```
175449 Возвращает *reinterpret_cast<VkSemaphoreGetFdInfoKHR *>( this )
```

<a id="sym-1977182"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator VkSemaphoreGetFdInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175452 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator VkSemaphoreGetFdInfoKHR const*() const
```

Границы Ctags · строки 175452–175455

```
175454 Возвращает reinterpret_cast<const VkSemaphoreGetFdInfoKHR *>( this )
```

<a id="sym-1977183"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator VkSemaphoreGetFdInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175457 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator VkSemaphoreGetFdInfoKHR*()
```

Границы Ctags · строки 175457–175460

```
175459 Возвращает reinterpret_cast<VkSemaphoreGetFdInfoKHR *>( this )
```

<a id="sym-1977184"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175463 · function

```
std::tuple<StructureType const &,const void * const &,Semaphore const &,ExternalSemaphoreHandleTypeFlagBits const &> VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, semaphore, handleType . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 175463–175466

```
175465 Возвращает std::tie( sType, pNext, semaphore, handleType )
```

<a id="sym-1977185"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175470 · prototype

```
auto VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator <=>(SemaphoreGetFdInfoKHR const &) const
```

Явное объявление · строки 175470–175470

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977186"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175472 · function

```
bool VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator ==(SemaphoreGetFdInfoKHR const & rhs) const
```

AST · строки 175472–175479

```
175474 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
175475   Возвращает this->reflect() == rhs.reflect()
175476   Ветка препроцессора — # else
175477     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( semaphore == rhs.semaphore ) && ( handleType == rhs.handleType )
```

<a id="sym-1977187"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175481 · function

```
bool VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR::operator !=(SemaphoreGetFdInfoKHR const & rhs) const
```

AST · строки 175481–175484

```
175483 Возвращает !operator==( rhs )
```

<a id="sym-1977188"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::SemaphoreGetWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175519 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::SemaphoreGetWin32HandleInfoKHR(Semaphore semaphore_={},ExternalSemaphoreHandleTypeFlagBits handleType_=ExternalSemaphoreHandleTypeFlagBits::eOpaqueFd,const void * pNext_=nullptr)
```

Границы Ctags · строки 175519–175526

```
175525 Пустое тело функции.
```

<a id="sym-1977189"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::SemaphoreGetWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175528 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::SemaphoreGetWin32HandleInfoKHR(SemaphoreGetWin32HandleInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977190"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::SemaphoreGetWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175530 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::SemaphoreGetWin32HandleInfoKHR(VkSemaphoreGetWin32HandleInfoKHR const & rhs)
```

AST · строки 175530–175533

```
175531 Инициализирует — : SemaphoreGetWin32HandleInfoKHR( *reinterpret_cast<SemaphoreGetWin32HandleInfoKHR const *>( &rhs ) )
175532 Пустое тело функции.
```

<a id="sym-1977191"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175535 · prototype

```
SemaphoreGetWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator =(SemaphoreGetWin32HandleInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977192"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175538 · function

```
SemaphoreGetWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator =(VkSemaphoreGetWin32HandleInfoKHR const & rhs)
```

Границы Ctags · строки 175538–175542

```
175540 Записывает в *this значение *reinterpret_cast<SemaphoreGetWin32HandleInfoKHR const *>( &rhs )
175541 Возвращает *this
```

<a id="sym-1977193"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175545 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 175545–175549

```
175547 Записывает в pNext значение pNext_
175548 Возвращает *this
```

<a id="sym-1977194"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175551 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 175551–175555

```
175553 Записывает в pNext значение pNext_
175554 Возвращает std::move( *this )
```

<a id="sym-1977195"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175557 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 175557–175561

```
175559 Записывает в semaphore значение semaphore_
175560 Возвращает *this
```

<a id="sym-1977196"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175563 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 175563–175567

```
175565 Записывает в semaphore значение semaphore_
175566 Возвращает std::move( *this )
```

<a id="sym-1977197"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175569 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::setHandleType(ExternalSemaphoreHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 175569–175573

```
175571 Записывает в handleType значение handleType_
175572 Возвращает *this
```

<a id="sym-1977198"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175575 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::setHandleType(ExternalSemaphoreHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 175575–175579

```
175577 Записывает в handleType значение handleType_
175578 Возвращает std::move( *this )
```

<a id="sym-1977199"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator VkSemaphoreGetWin32HandleInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175582 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator VkSemaphoreGetWin32HandleInfoKHR const&() const
```

Границы Ctags · строки 175582–175585

```
175584 Возвращает *reinterpret_cast<const VkSemaphoreGetWin32HandleInfoKHR *>( this )
```

<a id="sym-1977200"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator VkSemaphoreGetWin32HandleInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175587 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator VkSemaphoreGetWin32HandleInfoKHR&()
```

Границы Ctags · строки 175587–175590

```
175589 Возвращает *reinterpret_cast<VkSemaphoreGetWin32HandleInfoKHR *>( this )
```

<a id="sym-1977201"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator VkSemaphoreGetWin32HandleInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175592 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator VkSemaphoreGetWin32HandleInfoKHR const*() const
```

Границы Ctags · строки 175592–175595

```
175594 Возвращает reinterpret_cast<const VkSemaphoreGetWin32HandleInfoKHR *>( this )
```

<a id="sym-1977202"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator VkSemaphoreGetWin32HandleInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175597 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator VkSemaphoreGetWin32HandleInfoKHR*()
```

Границы Ctags · строки 175597–175600

```
175599 Возвращает reinterpret_cast<VkSemaphoreGetWin32HandleInfoKHR *>( this )
```

<a id="sym-1977203"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175603 · function

```
std::tuple<StructureType const &,const void * const &,Semaphore const &,ExternalSemaphoreHandleTypeFlagBits const &> VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, semaphore, handleType . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 175603–175606

```
175605 Возвращает std::tie( sType, pNext, semaphore, handleType )
```

<a id="sym-1977204"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175610 · prototype

```
auto VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator <=>(SemaphoreGetWin32HandleInfoKHR const &) const
```

Явное объявление · строки 175610–175610

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977205"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175612 · function

```
bool VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator ==(SemaphoreGetWin32HandleInfoKHR const & rhs) const
```

AST · строки 175612–175619

```
175614 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
175615   Возвращает this->reflect() == rhs.reflect()
175616   Ветка препроцессора — # else
175617     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( semaphore == rhs.semaphore ) && ( handleType == rhs.handleType )
```

<a id="sym-1977206"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175621 · function

```
bool VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR::operator !=(SemaphoreGetWin32HandleInfoKHR const & rhs) const
```

AST · строки 175621–175624

```
175623 Возвращает !operator==( rhs )
```

<a id="sym-1977207"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::SemaphoreGetZirconHandleInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175660 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::SemaphoreGetZirconHandleInfoFUCHSIA(Semaphore semaphore_={},ExternalSemaphoreHandleTypeFlagBits handleType_=ExternalSemaphoreHandleTypeFlagBits::eOpaqueFd,const void * pNext_=nullptr)
```

Границы Ctags · строки 175660–175667

```
175666 Пустое тело функции.
```

<a id="sym-1977208"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::SemaphoreGetZirconHandleInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175669 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::SemaphoreGetZirconHandleInfoFUCHSIA(SemaphoreGetZirconHandleInfoFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977209"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::SemaphoreGetZirconHandleInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175671 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::SemaphoreGetZirconHandleInfoFUCHSIA(VkSemaphoreGetZirconHandleInfoFUCHSIA const & rhs)
```

AST · строки 175671–175674

```
175672 Инициализирует — : SemaphoreGetZirconHandleInfoFUCHSIA( *reinterpret_cast<SemaphoreGetZirconHandleInfoFUCHSIA const *>( &rhs ) )
175673 Пустое тело функции.
```

<a id="sym-1977210"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175676 · prototype

```
SemaphoreGetZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator =(SemaphoreGetZirconHandleInfoFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977211"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175679 · function

```
SemaphoreGetZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator =(VkSemaphoreGetZirconHandleInfoFUCHSIA const & rhs)
```

Границы Ctags · строки 175679–175683

```
175681 Записывает в *this значение *reinterpret_cast<SemaphoreGetZirconHandleInfoFUCHSIA const *>( &rhs )
175682 Возвращает *this
```

<a id="sym-1977212"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175686 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 175686–175690

```
175688 Записывает в pNext значение pNext_
175689 Возвращает *this
```

<a id="sym-1977213"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175692 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetZirconHandleInfoFUCHSIA && VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 175692–175696

```
175694 Записывает в pNext значение pNext_
175695 Возвращает std::move( *this )
```

<a id="sym-1977214"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175698 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 175698–175702

```
175700 Записывает в semaphore значение semaphore_
175701 Возвращает *this
```

<a id="sym-1977215"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175704 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetZirconHandleInfoFUCHSIA && VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 175704–175708

```
175706 Записывает в semaphore значение semaphore_
175707 Возвращает std::move( *this )
```

<a id="sym-1977216"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175710 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetZirconHandleInfoFUCHSIA & VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::setHandleType(ExternalSemaphoreHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 175710–175714

```
175712 Записывает в handleType значение handleType_
175713 Возвращает *this
```

<a id="sym-1977217"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::setHandleType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175716 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreGetZirconHandleInfoFUCHSIA && VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::setHandleType(ExternalSemaphoreHandleTypeFlagBits handleType_)
```

Границы Ctags · строки 175716–175720

```
175718 Записывает в handleType значение handleType_
175719 Возвращает std::move( *this )
```

<a id="sym-1977218"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator VkSemaphoreGetZirconHandleInfoFUCHSIA const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175723 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator VkSemaphoreGetZirconHandleInfoFUCHSIA const&() const
```

Границы Ctags · строки 175723–175726

```
175725 Возвращает *reinterpret_cast<const VkSemaphoreGetZirconHandleInfoFUCHSIA *>( this )
```

<a id="sym-1977219"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator VkSemaphoreGetZirconHandleInfoFUCHSIA&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175728 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator VkSemaphoreGetZirconHandleInfoFUCHSIA&()
```

Границы Ctags · строки 175728–175731

```
175730 Возвращает *reinterpret_cast<VkSemaphoreGetZirconHandleInfoFUCHSIA *>( this )
```

<a id="sym-1977220"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator VkSemaphoreGetZirconHandleInfoFUCHSIA const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175733 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator VkSemaphoreGetZirconHandleInfoFUCHSIA const*() const
```

Границы Ctags · строки 175733–175736

```
175735 Возвращает reinterpret_cast<const VkSemaphoreGetZirconHandleInfoFUCHSIA *>( this )
```

<a id="sym-1977221"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator VkSemaphoreGetZirconHandleInfoFUCHSIA*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175738 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator VkSemaphoreGetZirconHandleInfoFUCHSIA*()
```

Границы Ctags · строки 175738–175741

```
175740 Возвращает reinterpret_cast<VkSemaphoreGetZirconHandleInfoFUCHSIA *>( this )
```

<a id="sym-1977222"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175744 · function

```
std::tuple<StructureType const &,const void * const &,Semaphore const &,ExternalSemaphoreHandleTypeFlagBits const &> VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, semaphore, handleType . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 175744–175747

```
175746 Возвращает std::tie( sType, pNext, semaphore, handleType )
```

<a id="sym-1977223"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175751 · prototype

```
auto VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator <=>(SemaphoreGetZirconHandleInfoFUCHSIA const &) const
```

Явное объявление · строки 175751–175751

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977224"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175753 · function

```
bool VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator ==(SemaphoreGetZirconHandleInfoFUCHSIA const & rhs) const
```

AST · строки 175753–175760

```
175755 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
175756   Возвращает this->reflect() == rhs.reflect()
175757   Ветка препроцессора — # else
175758     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( semaphore == rhs.semaphore ) && ( handleType == rhs.handleType )
```

<a id="sym-1977225"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175762 · function

```
bool VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA::operator !=(SemaphoreGetZirconHandleInfoFUCHSIA const & rhs) const
```

AST · строки 175762–175765

```
175764 Возвращает !operator==( rhs )
```

<a id="sym-1977226"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::SemaphoreSignalInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175799 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::SemaphoreSignalInfo(Semaphore semaphore_={},uint64_t value_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 175799–175804

```
175803 Пустое тело функции.
```

<a id="sym-1977227"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::SemaphoreSignalInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175806 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::SemaphoreSignalInfo(SemaphoreSignalInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977228"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::SemaphoreSignalInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175808 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::SemaphoreSignalInfo(VkSemaphoreSignalInfo const & rhs)
```

AST · строки 175808–175810

```
175808 Инициализирует — : SemaphoreSignalInfo( *reinterpret_cast<SemaphoreSignalInfo const *>( &rhs ) )
175809 Пустое тело функции.
```

<a id="sym-1977229"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175812 · prototype

```
SemaphoreSignalInfo & VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator =(SemaphoreSignalInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977230"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175815 · function

```
SemaphoreSignalInfo & VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator =(VkSemaphoreSignalInfo const & rhs)
```

Границы Ctags · строки 175815–175819

```
175817 Записывает в *this значение *reinterpret_cast<SemaphoreSignalInfo const *>( &rhs )
175818 Возвращает *this
```

<a id="sym-1977231"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175822 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreSignalInfo & VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 175822–175826

```
175824 Записывает в pNext значение pNext_
175825 Возвращает *this
```

<a id="sym-1977232"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175828 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreSignalInfo && VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 175828–175832

```
175830 Записывает в pNext значение pNext_
175831 Возвращает std::move( *this )
```

<a id="sym-1977233"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175834 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreSignalInfo & VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 175834–175838

```
175836 Записывает в semaphore значение semaphore_
175837 Возвращает *this
```

<a id="sym-1977234"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175840 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreSignalInfo && VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 175840–175844

```
175842 Записывает в semaphore значение semaphore_
175843 Возвращает std::move( *this )
```

<a id="sym-1977235"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::setValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175846 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreSignalInfo & VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::setValue(uint64_t value_)
```

Границы Ctags · строки 175846–175850

```
175848 Записывает в value значение value_
175849 Возвращает *this
```

<a id="sym-1977236"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::setValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175852 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreSignalInfo && VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::setValue(uint64_t value_)
```

Границы Ctags · строки 175852–175856

```
175854 Записывает в value значение value_
175855 Возвращает std::move( *this )
```

<a id="sym-1977237"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator VkSemaphoreSignalInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175859 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator VkSemaphoreSignalInfo const&() const
```

Границы Ctags · строки 175859–175862

```
175861 Возвращает *reinterpret_cast<const VkSemaphoreSignalInfo *>( this )
```

<a id="sym-1977238"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator VkSemaphoreSignalInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175864 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator VkSemaphoreSignalInfo&()
```

Границы Ctags · строки 175864–175867

```
175866 Возвращает *reinterpret_cast<VkSemaphoreSignalInfo *>( this )
```

<a id="sym-1977239"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator VkSemaphoreSignalInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175869 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator VkSemaphoreSignalInfo const*() const
```

Границы Ctags · строки 175869–175872

```
175871 Возвращает reinterpret_cast<const VkSemaphoreSignalInfo *>( this )
```

<a id="sym-1977240"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator VkSemaphoreSignalInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175874 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator VkSemaphoreSignalInfo*()
```

Границы Ctags · строки 175874–175877

```
175876 Возвращает reinterpret_cast<VkSemaphoreSignalInfo *>( this )
```

<a id="sym-1977241"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175880 · function

```
std::tuple<StructureType const &,const void * const &,Semaphore const &,uint64_t const &> VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, semaphore, value . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 175880–175883

```
175882 Возвращает std::tie( sType, pNext, semaphore, value )
```

<a id="sym-1977242"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175887 · prototype

```
auto VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator <=>(SemaphoreSignalInfo const &) const
```

Явное объявление · строки 175887–175887

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977243"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175889 · function

```
bool VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator ==(SemaphoreSignalInfo const & rhs) const
```

AST · строки 175889–175896

```
175891 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
175892   Возвращает this->reflect() == rhs.reflect()
175893   Ветка препроцессора — # else
175894     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( semaphore == rhs.semaphore ) && ( value == rhs.value )
```

<a id="sym-1977244"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175898 · function

```
bool VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo::operator !=(SemaphoreSignalInfo const & rhs) const
```

AST · строки 175898–175901

```
175900 Возвращает !operator==( rhs )
```

<a id="sym-1977245"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::SemaphoreTypeCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175936 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::SemaphoreTypeCreateInfo(SemaphoreType semaphoreType_=SemaphoreType::eBinary,uint64_t initialValue_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 175936–175943

```
175942 Пустое тело функции.
```

<a id="sym-1977246"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::SemaphoreTypeCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175945 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::SemaphoreTypeCreateInfo(SemaphoreTypeCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977247"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::SemaphoreTypeCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175947 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::SemaphoreTypeCreateInfo(VkSemaphoreTypeCreateInfo const & rhs)
```

AST · строки 175947–175950

```
175948 Инициализирует — : SemaphoreTypeCreateInfo( *reinterpret_cast<SemaphoreTypeCreateInfo const *>( &rhs ) )
175949 Пустое тело функции.
```

<a id="sym-1977248"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175952 · prototype

```
SemaphoreTypeCreateInfo & VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator =(SemaphoreTypeCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977249"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175955 · function

```
SemaphoreTypeCreateInfo & VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator =(VkSemaphoreTypeCreateInfo const & rhs)
```

Границы Ctags · строки 175955–175959

```
175957 Записывает в *this значение *reinterpret_cast<SemaphoreTypeCreateInfo const *>( &rhs )
175958 Возвращает *this
```

<a id="sym-1977250"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175962 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreTypeCreateInfo & VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 175962–175966

```
175964 Записывает в pNext значение pNext_
175965 Возвращает *this
```

<a id="sym-1977251"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175968 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreTypeCreateInfo && VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 175968–175972

```
175970 Записывает в pNext значение pNext_
175971 Возвращает std::move( *this )
```

<a id="sym-1977252"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::setSemaphoreType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175974 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreTypeCreateInfo & VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::setSemaphoreType(SemaphoreType semaphoreType_)
```

Границы Ctags · строки 175974–175978

```
175976 Записывает в semaphoreType значение semaphoreType_
175977 Возвращает *this
```

<a id="sym-1977253"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::setSemaphoreType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175980 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreTypeCreateInfo && VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::setSemaphoreType(SemaphoreType semaphoreType_)
```

Границы Ctags · строки 175980–175984

```
175982 Записывает в semaphoreType значение semaphoreType_
175983 Возвращает std::move( *this )
```

<a id="sym-1977254"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::setInitialValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175986 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreTypeCreateInfo & VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::setInitialValue(uint64_t initialValue_)
```

Границы Ctags · строки 175986–175990

```
175988 Записывает в initialValue значение initialValue_
175989 Возвращает *this
```

<a id="sym-1977255"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::setInitialValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175992 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreTypeCreateInfo && VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::setInitialValue(uint64_t initialValue_)
```

Границы Ctags · строки 175992–175996

```
175994 Записывает в initialValue значение initialValue_
175995 Возвращает std::move( *this )
```

<a id="sym-1977256"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator VkSemaphoreTypeCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 175999 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator VkSemaphoreTypeCreateInfo const&() const
```

Границы Ctags · строки 175999–176002

```
176001 Возвращает *reinterpret_cast<const VkSemaphoreTypeCreateInfo *>( this )
```

<a id="sym-1977257"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator VkSemaphoreTypeCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176004 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator VkSemaphoreTypeCreateInfo&()
```

Границы Ctags · строки 176004–176007

```
176006 Возвращает *reinterpret_cast<VkSemaphoreTypeCreateInfo *>( this )
```

<a id="sym-1977258"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator VkSemaphoreTypeCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176009 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator VkSemaphoreTypeCreateInfo const*() const
```

Границы Ctags · строки 176009–176012

```
176011 Возвращает reinterpret_cast<const VkSemaphoreTypeCreateInfo *>( this )
```

<a id="sym-1977259"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator VkSemaphoreTypeCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176014 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator VkSemaphoreTypeCreateInfo*()
```

Границы Ctags · строки 176014–176017

```
176016 Возвращает reinterpret_cast<VkSemaphoreTypeCreateInfo *>( this )
```

<a id="sym-1977260"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176020 · function

```
std::tuple<StructureType const &,const void * const &,SemaphoreType const &,uint64_t const &> VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, semaphoreType, initialValue . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 176020–176023

```
176022 Возвращает std::tie( sType, pNext, semaphoreType, initialValue )
```

<a id="sym-1977261"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176027 · prototype

```
auto VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator <=>(SemaphoreTypeCreateInfo const &) const
```

Явное объявление · строки 176027–176027

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977262"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176029 · function

```
bool VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator ==(SemaphoreTypeCreateInfo const & rhs) const
```

AST · строки 176029–176036

```
176031 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
176032   Возвращает this->reflect() == rhs.reflect()
176033   Ветка препроцессора — # else
176034     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( semaphoreType == rhs.semaphoreType ) && ( initialValue == rhs.initialValue )
```

<a id="sym-1977263"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176038 · function

```
bool VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo::operator !=(SemaphoreTypeCreateInfo const & rhs) const
```

AST · строки 176038–176041

```
176040 Возвращает !operator==( rhs )
```

<a id="sym-1977264"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::SemaphoreWaitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176076 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::SemaphoreWaitInfo(SemaphoreWaitFlags flags_={},uint32_t semaphoreCount_={},const Semaphore * pSemaphores_={},const uint64_t * pValues_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 176076–176087

```
176086 Пустое тело функции.
```

<a id="sym-1977265"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::SemaphoreWaitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176089 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::SemaphoreWaitInfo(SemaphoreWaitInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977266"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::SemaphoreWaitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176091 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::SemaphoreWaitInfo(VkSemaphoreWaitInfo const & rhs)
```

AST · строки 176091–176091

```
176091 Инициализирует — : SemaphoreWaitInfo( *reinterpret_cast<SemaphoreWaitInfo const *>( &rhs ) )
176091 Пустое тело функции.
```

<a id="sym-1977267"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::SemaphoreWaitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176094 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::SemaphoreWaitInfo(SemaphoreWaitFlags flags_,ArrayProxyNoTemporaries<const Semaphore> const & semaphores_,ArrayProxyNoTemporaries<const uint64_t> const & values_={},const void * pNext_=nullptr)
```

AST · строки 176094–176112

```
176098 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , semaphoreCount( static_cast<uint32_t>( semaphores_.size() ) ) , pSemaphores( semaphores_.data() ) , pValues( values_.data() )
176104 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
176105   Вызывает VULKAN_HPP_ASSERT( semaphores_.size() == values_.size() )
176106   Ветка препроцессора — # else
176107     Если ( semaphores_.size() != values_.size() )
176109       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::SemaphoreWaitInfo::SemaphoreWaitInfo: semaphores_.size() != values_.size()" );
```

<a id="sym-1977268"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176115 · prototype

```
SemaphoreWaitInfo & VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator =(SemaphoreWaitInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977269"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176118 · function

```
SemaphoreWaitInfo & VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator =(VkSemaphoreWaitInfo const & rhs)
```

Границы Ctags · строки 176118–176122

```
176120 Записывает в *this значение *reinterpret_cast<SemaphoreWaitInfo const *>( &rhs )
176121 Возвращает *this
```

<a id="sym-1977270"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176125 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreWaitInfo & VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 176125–176129

```
176127 Записывает в pNext значение pNext_
176128 Возвращает *this
```

<a id="sym-1977271"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176131 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreWaitInfo && VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 176131–176135

```
176133 Записывает в pNext значение pNext_
176134 Возвращает std::move( *this )
```

<a id="sym-1977272"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176137 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreWaitInfo & VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setFlags(SemaphoreWaitFlags flags_)
```

Границы Ctags · строки 176137–176141

```
176139 Записывает в flags значение flags_
176140 Возвращает *this
```

<a id="sym-1977273"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176143 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreWaitInfo && VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setFlags(SemaphoreWaitFlags flags_)
```

Границы Ctags · строки 176143–176147

```
176145 Записывает в flags значение flags_
176146 Возвращает std::move( *this )
```

<a id="sym-1977274"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setSemaphoreCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176149 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreWaitInfo & VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setSemaphoreCount(uint32_t semaphoreCount_)
```

Границы Ctags · строки 176149–176153

```
176151 Записывает в semaphoreCount значение semaphoreCount_
176152 Возвращает *this
```

<a id="sym-1977275"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setSemaphoreCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176155 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreWaitInfo && VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setSemaphoreCount(uint32_t semaphoreCount_)
```

Границы Ctags · строки 176155–176159

```
176157 Записывает в semaphoreCount значение semaphoreCount_
176158 Возвращает std::move( *this )
```

<a id="sym-1977276"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setPSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176161 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreWaitInfo & VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setPSemaphores(const Semaphore * pSemaphores_)
```

Границы Ctags · строки 176161–176165

```
176163 Записывает в pSemaphores значение pSemaphores_
176164 Возвращает *this
```

<a id="sym-1977277"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setPSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176167 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreWaitInfo && VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setPSemaphores(const Semaphore * pSemaphores_)
```

Границы Ctags · строки 176167–176171

```
176169 Записывает в pSemaphores значение pSemaphores_
176170 Возвращает std::move( *this )
```

<a id="sym-1977278"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176174 · function

```
SemaphoreWaitInfo & VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setSemaphores(ArrayProxyNoTemporaries<const Semaphore> const & semaphores_)
```

Границы Ctags · строки 176174–176179

```
176176 Записывает в semaphoreCount значение static_cast<uint32_t>( semaphores_.size() )
176177 Записывает в pSemaphores значение semaphores_.data()
176178 Возвращает *this
```

<a id="sym-1977279"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setPValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176182 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreWaitInfo & VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setPValues(const uint64_t * pValues_)
```

Границы Ctags · строки 176182–176186

```
176184 Записывает в pValues значение pValues_
176185 Возвращает *this
```

<a id="sym-1977280"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setPValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176188 · function

```
VULKAN_HPP_CONSTEXPR_14 SemaphoreWaitInfo && VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setPValues(const uint64_t * pValues_)
```

Границы Ctags · строки 176188–176192

```
176190 Записывает в pValues значение pValues_
176191 Возвращает std::move( *this )
```

<a id="sym-1977281"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176195 · function

```
SemaphoreWaitInfo & VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::setValues(ArrayProxyNoTemporaries<const uint64_t> const & values_)
```

Границы Ctags · строки 176195–176200

```
176197 Записывает в semaphoreCount значение static_cast<uint32_t>( values_.size() )
176198 Записывает в pValues значение values_.data()
176199 Возвращает *this
```

<a id="sym-1977282"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator VkSemaphoreWaitInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176204 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator VkSemaphoreWaitInfo const&() const
```

Границы Ctags · строки 176204–176207

```
176206 Возвращает *reinterpret_cast<const VkSemaphoreWaitInfo *>( this )
```

<a id="sym-1977283"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator VkSemaphoreWaitInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176209 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator VkSemaphoreWaitInfo&()
```

Границы Ctags · строки 176209–176212

```
176211 Возвращает *reinterpret_cast<VkSemaphoreWaitInfo *>( this )
```

<a id="sym-1977284"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator VkSemaphoreWaitInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176214 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator VkSemaphoreWaitInfo const*() const
```

Границы Ctags · строки 176214–176217

```
176216 Возвращает reinterpret_cast<const VkSemaphoreWaitInfo *>( this )
```

<a id="sym-1977285"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator VkSemaphoreWaitInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176219 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator VkSemaphoreWaitInfo*()
```

Границы Ctags · строки 176219–176222

```
176221 Возвращает reinterpret_cast<VkSemaphoreWaitInfo *>( this )
```

<a id="sym-1977286"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176226 · function

```
VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, semaphoreCount, pSemaphores, pValues . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176226–176229

```
176228 Возвращает std::tie( sType, pNext, flags, semaphoreCount, pSemaphores, pValues )
```

<a id="sym-1977287"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176233 · prototype

```
auto VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator <=>(SemaphoreWaitInfo const &) const
```

Явное объявление · строки 176233–176233

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977288"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176235 · function

```
bool VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator ==(SemaphoreWaitInfo const & rhs) const
```

AST · строки 176235–176243

```
176237 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
176238   Возвращает this->reflect() == rhs.reflect()
176239   Ветка препроцессора — # else
176240     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( semaphoreCount == rhs.semaphoreCount ) && ( pSemaphores == rhs.pSemaphores ) && ( pValues == rhs.pValues )
```

<a id="sym-1977289"></a>

## VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176245 · function

```
bool VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo::operator !=(SemaphoreWaitInfo const & rhs) const
```

AST · строки 176245–176248

```
176247 Возвращает !operator==( rhs )
```

<a id="sym-1977290"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::SetDescriptorBufferOffsetsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176286 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::SetDescriptorBufferOffsetsInfoEXT(ShaderStageFlags stageFlags_={},PipelineLayout layout_={},uint32_t firstSet_={},uint32_t setCount_={},const uint32_t * pBufferIndices_={},const DeviceSize * pOffsets_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 176286–176301

```
176300 Пустое тело функции.
```

<a id="sym-1977291"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::SetDescriptorBufferOffsetsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176303 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::SetDescriptorBufferOffsetsInfoEXT(SetDescriptorBufferOffsetsInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977292"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::SetDescriptorBufferOffsetsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176305 · function

```
VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::SetDescriptorBufferOffsetsInfoEXT(VkSetDescriptorBufferOffsetsInfoEXT const & rhs)
```

AST · строки 176305–176308

```
176306 Инициализирует — : SetDescriptorBufferOffsetsInfoEXT( *reinterpret_cast<SetDescriptorBufferOffsetsInfoEXT const *>( &rhs ) )
176307 Пустое тело функции.
```

<a id="sym-1977293"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::SetDescriptorBufferOffsetsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176311 · function

```
VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::SetDescriptorBufferOffsetsInfoEXT(ShaderStageFlags stageFlags_,PipelineLayout layout_,uint32_t firstSet_,ArrayProxyNoTemporaries<const uint32_t> const & bufferIndices_,ArrayProxyNoTemporaries<const DeviceSize> const & offsets_={},const void * pNext_=nullptr)
```

AST · строки 176311–176334

```
176317 Инициализирует — : pNext( pNext_ ) , stageFlags( stageFlags_ ) , layout( layout_ ) , firstSet( firstSet_ ) , setCount( static_cast<uint32_t>( bufferIndices_.size() ) ) , pBufferIndices( bufferIndices_.data() ) , pOffsets( offsets_.data() )
176325 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
176326   Вызывает VULKAN_HPP_ASSERT( bufferIndices_.size() == offsets_.size() )
176327   Ветка препроцессора — # else
176328     Если ( bufferIndices_.size() != offsets_.size() )
176330       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::SetDescriptorBufferOffsetsInfoEXT::SetDescriptorBufferOffsetsInfoEXT: bufferIndices_.size() != offsets_.size()" );
```

<a id="sym-1977294"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176337 · prototype

```
SetDescriptorBufferOffsetsInfoEXT & VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator =(SetDescriptorBufferOffsetsInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977295"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176340 · function

```
SetDescriptorBufferOffsetsInfoEXT & VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator =(VkSetDescriptorBufferOffsetsInfoEXT const & rhs)
```

Границы Ctags · строки 176340–176344

```
176342 Записывает в *this значение *reinterpret_cast<SetDescriptorBufferOffsetsInfoEXT const *>( &rhs )
176343 Возвращает *this
```

<a id="sym-1977296"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176347 · function

```
VULKAN_HPP_CONSTEXPR_14 SetDescriptorBufferOffsetsInfoEXT & VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 176347–176351

```
176349 Записывает в pNext значение pNext_
176350 Возвращает *this
```

<a id="sym-1977297"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176353 · function

```
VULKAN_HPP_CONSTEXPR_14 SetDescriptorBufferOffsetsInfoEXT && VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 176353–176357

```
176355 Записывает в pNext значение pNext_
176356 Возвращает std::move( *this )
```

<a id="sym-1977298"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setStageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176359 · function

```
VULKAN_HPP_CONSTEXPR_14 SetDescriptorBufferOffsetsInfoEXT & VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setStageFlags(ShaderStageFlags stageFlags_)
```

Границы Ctags · строки 176359–176363

```
176361 Записывает в stageFlags значение stageFlags_
176362 Возвращает *this
```

<a id="sym-1977299"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setStageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176365 · function

```
VULKAN_HPP_CONSTEXPR_14 SetDescriptorBufferOffsetsInfoEXT && VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setStageFlags(ShaderStageFlags stageFlags_)
```

Границы Ctags · строки 176365–176369

```
176367 Записывает в stageFlags значение stageFlags_
176368 Возвращает std::move( *this )
```

<a id="sym-1977300"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176371 · function

```
VULKAN_HPP_CONSTEXPR_14 SetDescriptorBufferOffsetsInfoEXT & VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 176371–176375

```
176373 Записывает в layout значение layout_
176374 Возвращает *this
```

<a id="sym-1977301"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176377 · function

```
VULKAN_HPP_CONSTEXPR_14 SetDescriptorBufferOffsetsInfoEXT && VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 176377–176381

```
176379 Записывает в layout значение layout_
176380 Возвращает std::move( *this )
```

<a id="sym-1977302"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setFirstSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176383 · function

```
VULKAN_HPP_CONSTEXPR_14 SetDescriptorBufferOffsetsInfoEXT & VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setFirstSet(uint32_t firstSet_)
```

Границы Ctags · строки 176383–176387

```
176385 Записывает в firstSet значение firstSet_
176386 Возвращает *this
```

<a id="sym-1977303"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setFirstSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176389 · function

```
VULKAN_HPP_CONSTEXPR_14 SetDescriptorBufferOffsetsInfoEXT && VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setFirstSet(uint32_t firstSet_)
```

Границы Ctags · строки 176389–176393

```
176391 Записывает в firstSet значение firstSet_
176392 Возвращает std::move( *this )
```

<a id="sym-1977304"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setSetCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176395 · function

```
VULKAN_HPP_CONSTEXPR_14 SetDescriptorBufferOffsetsInfoEXT & VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setSetCount(uint32_t setCount_)
```

Границы Ctags · строки 176395–176399

```
176397 Записывает в setCount значение setCount_
176398 Возвращает *this
```

<a id="sym-1977305"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setSetCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176401 · function

```
VULKAN_HPP_CONSTEXPR_14 SetDescriptorBufferOffsetsInfoEXT && VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setSetCount(uint32_t setCount_)
```

Границы Ctags · строки 176401–176405

```
176403 Записывает в setCount значение setCount_
176404 Возвращает std::move( *this )
```

<a id="sym-1977306"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setPBufferIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176407 · function

```
VULKAN_HPP_CONSTEXPR_14 SetDescriptorBufferOffsetsInfoEXT & VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setPBufferIndices(const uint32_t * pBufferIndices_)
```

Границы Ctags · строки 176407–176411

```
176409 Записывает в pBufferIndices значение pBufferIndices_
176410 Возвращает *this
```

<a id="sym-1977307"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setPBufferIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176413 · function

```
VULKAN_HPP_CONSTEXPR_14 SetDescriptorBufferOffsetsInfoEXT && VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setPBufferIndices(const uint32_t * pBufferIndices_)
```

Границы Ctags · строки 176413–176417

```
176415 Записывает в pBufferIndices значение pBufferIndices_
176416 Возвращает std::move( *this )
```

<a id="sym-1977308"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setBufferIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176420 · function

```
SetDescriptorBufferOffsetsInfoEXT & VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setBufferIndices(ArrayProxyNoTemporaries<const uint32_t> const & bufferIndices_)
```

Границы Ctags · строки 176420–176425

```
176422 Записывает в setCount значение static_cast<uint32_t>( bufferIndices_.size() )
176423 Записывает в pBufferIndices значение bufferIndices_.data()
176424 Возвращает *this
```

<a id="sym-1977309"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setPOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176428 · function

```
VULKAN_HPP_CONSTEXPR_14 SetDescriptorBufferOffsetsInfoEXT & VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setPOffsets(const DeviceSize * pOffsets_)
```

Границы Ctags · строки 176428–176432

```
176430 Записывает в pOffsets значение pOffsets_
176431 Возвращает *this
```

<a id="sym-1977310"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setPOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176434 · function

```
VULKAN_HPP_CONSTEXPR_14 SetDescriptorBufferOffsetsInfoEXT && VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setPOffsets(const DeviceSize * pOffsets_)
```

Границы Ctags · строки 176434–176438

```
176436 Записывает в pOffsets значение pOffsets_
176437 Возвращает std::move( *this )
```

<a id="sym-1977311"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176441 · function

```
SetDescriptorBufferOffsetsInfoEXT & VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::setOffsets(ArrayProxyNoTemporaries<const DeviceSize> const & offsets_)
```

Границы Ctags · строки 176441–176446

```
176443 Записывает в setCount значение static_cast<uint32_t>( offsets_.size() )
176444 Записывает в pOffsets значение offsets_.data()
176445 Возвращает *this
```

<a id="sym-1977312"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator VkSetDescriptorBufferOffsetsInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176450 · function

```
VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator VkSetDescriptorBufferOffsetsInfoEXT const&() const
```

Границы Ctags · строки 176450–176453

```
176452 Возвращает *reinterpret_cast<const VkSetDescriptorBufferOffsetsInfoEXT *>( this )
```

<a id="sym-1977313"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator VkSetDescriptorBufferOffsetsInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176455 · function

```
VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator VkSetDescriptorBufferOffsetsInfoEXT&()
```

Границы Ctags · строки 176455–176458

```
176457 Возвращает *reinterpret_cast<VkSetDescriptorBufferOffsetsInfoEXT *>( this )
```

<a id="sym-1977314"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator VkSetDescriptorBufferOffsetsInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176460 · function

```
VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator VkSetDescriptorBufferOffsetsInfoEXT const*() const
```

Границы Ctags · строки 176460–176463

```
176462 Возвращает reinterpret_cast<const VkSetDescriptorBufferOffsetsInfoEXT *>( this )
```

<a id="sym-1977315"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator VkSetDescriptorBufferOffsetsInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176465 · function

```
VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator VkSetDescriptorBufferOffsetsInfoEXT*()
```

Границы Ctags · строки 176465–176468

```
176467 Возвращает reinterpret_cast<VkSetDescriptorBufferOffsetsInfoEXT *>( this )
```

<a id="sym-1977316"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176479 · function

```
VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stageFlags, layout, firstSet, setCount, pBufferIndices, pOffsets . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176479–176482

```
176481 Возвращает std::tie( sType, pNext, stageFlags, layout, firstSet, setCount, pBufferIndices, pOffsets )
```

<a id="sym-1977317"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176486 · prototype

```
auto VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator <=>(SetDescriptorBufferOffsetsInfoEXT const &) const
```

Явное объявление · строки 176486–176486

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977318"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176488 · function

```
bool VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator ==(SetDescriptorBufferOffsetsInfoEXT const & rhs) const
```

AST · строки 176488–176496

```
176490 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
176491   Возвращает this->reflect() == rhs.reflect()
176492   Ветка препроцессора — # else
176493     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( stageFlags == rhs.stageFlags ) && ( layout == rhs.layout ) && ( firstSet == rhs.firstSet ) && ( setCount == rhs.setCount ) && ( pBufferIndices == rhs.pBufferIndices ) && ( pOffsets == rhs.pOffsets )
```

<a id="sym-1977319"></a>

## VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176498 · function

```
bool VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT::operator !=(SetDescriptorBufferOffsetsInfoEXT const & rhs) const
```

AST · строки 176498–176501

```
176500 Возвращает !operator==( rhs )
```

<a id="sym-1977320"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::SetLatencyMarkerInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176538 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::SetLatencyMarkerInfoNV(uint64_t presentID_={},LatencyMarkerNV marker_=LatencyMarkerNV::eSimulationStart,const void * pNext_=nullptr)
```

Границы Ctags · строки 176538–176545

```
176544 Пустое тело функции.
```

<a id="sym-1977321"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::SetLatencyMarkerInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176547 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::SetLatencyMarkerInfoNV(SetLatencyMarkerInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977322"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::SetLatencyMarkerInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176549 · function

```
VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::SetLatencyMarkerInfoNV(VkSetLatencyMarkerInfoNV const & rhs)
```

AST · строки 176549–176552

```
176550 Инициализирует — : SetLatencyMarkerInfoNV( *reinterpret_cast<SetLatencyMarkerInfoNV const *>( &rhs ) )
176551 Пустое тело функции.
```

<a id="sym-1977323"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176554 · prototype

```
SetLatencyMarkerInfoNV & VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator =(SetLatencyMarkerInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977324"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176557 · function

```
SetLatencyMarkerInfoNV & VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator =(VkSetLatencyMarkerInfoNV const & rhs)
```

Границы Ctags · строки 176557–176561

```
176559 Записывает в *this значение *reinterpret_cast<SetLatencyMarkerInfoNV const *>( &rhs )
176560 Возвращает *this
```

<a id="sym-1977325"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176564 · function

```
VULKAN_HPP_CONSTEXPR_14 SetLatencyMarkerInfoNV & VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 176564–176568

```
176566 Записывает в pNext значение pNext_
176567 Возвращает *this
```

<a id="sym-1977326"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176570 · function

```
VULKAN_HPP_CONSTEXPR_14 SetLatencyMarkerInfoNV && VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 176570–176574

```
176572 Записывает в pNext значение pNext_
176573 Возвращает std::move( *this )
```

<a id="sym-1977327"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::setPresentID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176576 · function

```
VULKAN_HPP_CONSTEXPR_14 SetLatencyMarkerInfoNV & VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::setPresentID(uint64_t presentID_)
```

Границы Ctags · строки 176576–176580

```
176578 Записывает в presentID значение presentID_
176579 Возвращает *this
```

<a id="sym-1977328"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::setPresentID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176582 · function

```
VULKAN_HPP_CONSTEXPR_14 SetLatencyMarkerInfoNV && VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::setPresentID(uint64_t presentID_)
```

Границы Ctags · строки 176582–176586

```
176584 Записывает в presentID значение presentID_
176585 Возвращает std::move( *this )
```

<a id="sym-1977329"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::setMarker

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176588 · function

```
VULKAN_HPP_CONSTEXPR_14 SetLatencyMarkerInfoNV & VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::setMarker(LatencyMarkerNV marker_)
```

Границы Ctags · строки 176588–176592

```
176590 Записывает в marker значение marker_
176591 Возвращает *this
```

<a id="sym-1977330"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::setMarker

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176594 · function

```
VULKAN_HPP_CONSTEXPR_14 SetLatencyMarkerInfoNV && VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::setMarker(LatencyMarkerNV marker_)
```

Границы Ctags · строки 176594–176598

```
176596 Записывает в marker значение marker_
176597 Возвращает std::move( *this )
```

<a id="sym-1977331"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator VkSetLatencyMarkerInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176601 · function

```
VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator VkSetLatencyMarkerInfoNV const&() const
```

Границы Ctags · строки 176601–176604

```
176603 Возвращает *reinterpret_cast<const VkSetLatencyMarkerInfoNV *>( this )
```

<a id="sym-1977332"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator VkSetLatencyMarkerInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176606 · function

```
VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator VkSetLatencyMarkerInfoNV&()
```

Границы Ctags · строки 176606–176609

```
176608 Возвращает *reinterpret_cast<VkSetLatencyMarkerInfoNV *>( this )
```

<a id="sym-1977333"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator VkSetLatencyMarkerInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176611 · function

```
VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator VkSetLatencyMarkerInfoNV const*() const
```

Границы Ctags · строки 176611–176614

```
176613 Возвращает reinterpret_cast<const VkSetLatencyMarkerInfoNV *>( this )
```

<a id="sym-1977334"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator VkSetLatencyMarkerInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176616 · function

```
VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator VkSetLatencyMarkerInfoNV*()
```

Границы Ctags · строки 176616–176619

```
176618 Возвращает reinterpret_cast<VkSetLatencyMarkerInfoNV *>( this )
```

<a id="sym-1977335"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176622 · function

```
std::tuple<StructureType const &,const void * const &,uint64_t const &,LatencyMarkerNV const &> VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, presentID, marker . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 176622–176625

```
176624 Возвращает std::tie( sType, pNext, presentID, marker )
```

<a id="sym-1977336"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176629 · prototype

```
auto VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator <=>(SetLatencyMarkerInfoNV const &) const
```

Явное объявление · строки 176629–176629

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977337"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176631 · function

```
bool VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator ==(SetLatencyMarkerInfoNV const & rhs) const
```

AST · строки 176631–176638

```
176633 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
176634   Возвращает this->reflect() == rhs.reflect()
176635   Ветка препроцессора — # else
176636     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( presentID == rhs.presentID ) && ( marker == rhs.marker )
```

<a id="sym-1977338"></a>

## VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176640 · function

```
bool VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV::operator !=(SetLatencyMarkerInfoNV const & rhs) const
```

AST · строки 176640–176643

```
176642 Возвращает !operator==( rhs )
```

<a id="sym-1977339"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::SetPresentConfigNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176678 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SetPresentConfigNV::SetPresentConfigNV(uint32_t numFramesPerBatch_={},uint32_t presentConfigFeedback_={},const void * pNext_=nullptr)
```

AST · строки 176678–176683

```
176679 Инициализирует — : pNext{ pNext_ } , numFramesPerBatch{ numFramesPerBatch_ } , presentConfigFeedback{ presentConfigFeedback_ }
176682 Пустое тело функции.
```

<a id="sym-1977340"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::SetPresentConfigNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176685 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SetPresentConfigNV::SetPresentConfigNV(SetPresentConfigNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977341"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::SetPresentConfigNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176687 · function

```
VULKAN_HPP_NAMESPACE::SetPresentConfigNV::SetPresentConfigNV(VkSetPresentConfigNV const & rhs)
```

AST · строки 176687–176687

```
176687 Инициализирует — : SetPresentConfigNV( *reinterpret_cast<SetPresentConfigNV const *>( &rhs ) )
176687 Пустое тело функции.
```

<a id="sym-1977342"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176689 · prototype

```
SetPresentConfigNV & VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator =(SetPresentConfigNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977343"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176692 · function

```
SetPresentConfigNV & VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator =(VkSetPresentConfigNV const & rhs)
```

Границы Ctags · строки 176692–176696

```
176694 Записывает в *this значение *reinterpret_cast<SetPresentConfigNV const *>( &rhs )
176695 Возвращает *this
```

<a id="sym-1977344"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176699 · function

```
VULKAN_HPP_CONSTEXPR_14 SetPresentConfigNV & VULKAN_HPP_NAMESPACE::SetPresentConfigNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 176699–176703

```
176701 Записывает в pNext значение pNext_
176702 Возвращает *this
```

<a id="sym-1977345"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176705 · function

```
VULKAN_HPP_CONSTEXPR_14 SetPresentConfigNV && VULKAN_HPP_NAMESPACE::SetPresentConfigNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 176705–176709

```
176707 Записывает в pNext значение pNext_
176708 Возвращает std::move( *this )
```

<a id="sym-1977346"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::setNumFramesPerBatch

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176711 · function

```
VULKAN_HPP_CONSTEXPR_14 SetPresentConfigNV & VULKAN_HPP_NAMESPACE::SetPresentConfigNV::setNumFramesPerBatch(uint32_t numFramesPerBatch_)
```

Границы Ctags · строки 176711–176715

```
176713 Записывает в numFramesPerBatch значение numFramesPerBatch_
176714 Возвращает *this
```

<a id="sym-1977347"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::setNumFramesPerBatch

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176717 · function

```
VULKAN_HPP_CONSTEXPR_14 SetPresentConfigNV && VULKAN_HPP_NAMESPACE::SetPresentConfigNV::setNumFramesPerBatch(uint32_t numFramesPerBatch_)
```

Границы Ctags · строки 176717–176721

```
176719 Записывает в numFramesPerBatch значение numFramesPerBatch_
176720 Возвращает std::move( *this )
```

<a id="sym-1977348"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::setPresentConfigFeedback

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176723 · function

```
VULKAN_HPP_CONSTEXPR_14 SetPresentConfigNV & VULKAN_HPP_NAMESPACE::SetPresentConfigNV::setPresentConfigFeedback(uint32_t presentConfigFeedback_)
```

Границы Ctags · строки 176723–176727

```
176725 Записывает в presentConfigFeedback значение presentConfigFeedback_
176726 Возвращает *this
```

<a id="sym-1977349"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::setPresentConfigFeedback

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176729 · function

```
VULKAN_HPP_CONSTEXPR_14 SetPresentConfigNV && VULKAN_HPP_NAMESPACE::SetPresentConfigNV::setPresentConfigFeedback(uint32_t presentConfigFeedback_)
```

Границы Ctags · строки 176729–176733

```
176731 Записывает в presentConfigFeedback значение presentConfigFeedback_
176732 Возвращает std::move( *this )
```

<a id="sym-1977350"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator VkSetPresentConfigNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176736 · function

```
VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator VkSetPresentConfigNV const&() const
```

Границы Ctags · строки 176736–176739

```
176738 Возвращает *reinterpret_cast<const VkSetPresentConfigNV *>( this )
```

<a id="sym-1977351"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator VkSetPresentConfigNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176741 · function

```
VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator VkSetPresentConfigNV&()
```

Границы Ctags · строки 176741–176744

```
176743 Возвращает *reinterpret_cast<VkSetPresentConfigNV *>( this )
```

<a id="sym-1977352"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator VkSetPresentConfigNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176746 · function

```
VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator VkSetPresentConfigNV const*() const
```

Границы Ctags · строки 176746–176749

```
176748 Возвращает reinterpret_cast<const VkSetPresentConfigNV *>( this )
```

<a id="sym-1977353"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator VkSetPresentConfigNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176751 · function

```
VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator VkSetPresentConfigNV*()
```

Границы Ctags · строки 176751–176754

```
176753 Возвращает reinterpret_cast<VkSetPresentConfigNV *>( this )
```

<a id="sym-1977354"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176757 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::SetPresentConfigNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, numFramesPerBatch, presentConfigFeedback . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 176757–176760

```
176759 Возвращает std::tie( sType, pNext, numFramesPerBatch, presentConfigFeedback )
```

<a id="sym-1977355"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176764 · prototype

```
auto VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator <=>(SetPresentConfigNV const &) const
```

Явное объявление · строки 176764–176764

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977356"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176766 · function

```
bool VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator ==(SetPresentConfigNV const & rhs) const
```

AST · строки 176766–176774

```
176768 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
176769   Возвращает this->reflect() == rhs.reflect()
176770   Ветка препроцессора — # else
176771     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( numFramesPerBatch == rhs.numFramesPerBatch ) && ( presentConfigFeedback == rhs.presentConfigFeedback )
```

<a id="sym-1977357"></a>

## VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176776 · function

```
bool VULKAN_HPP_NAMESPACE::SetPresentConfigNV::operator !=(SetPresentConfigNV const & rhs) const
```

AST · строки 176776–176779

```
176778 Возвращает !operator==( rhs )
```

<a id="sym-1977358"></a>

## VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::SetStateFlagsIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176811 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::SetStateFlagsIndirectCommandNV(uint32_t data_={} )
```

Границы Ctags · строки 176811–176811

```
176811 Пустое тело функции.
```

<a id="sym-1977359"></a>

## VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::SetStateFlagsIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176813 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::SetStateFlagsIndirectCommandNV(SetStateFlagsIndirectCommandNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977360"></a>

## VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::SetStateFlagsIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176815 · function

```
VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::SetStateFlagsIndirectCommandNV(VkSetStateFlagsIndirectCommandNV const & rhs)
```

AST · строки 176815–176818

```
176816 Инициализирует — : SetStateFlagsIndirectCommandNV( *reinterpret_cast<SetStateFlagsIndirectCommandNV const *>( &rhs ) )
176817 Пустое тело функции.
```

<a id="sym-1977361"></a>

## VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176820 · prototype

```
SetStateFlagsIndirectCommandNV & VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator =(SetStateFlagsIndirectCommandNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977362"></a>

## VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176823 · function

```
SetStateFlagsIndirectCommandNV & VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator =(VkSetStateFlagsIndirectCommandNV const & rhs)
```

Границы Ctags · строки 176823–176827

```
176825 Записывает в *this значение *reinterpret_cast<SetStateFlagsIndirectCommandNV const *>( &rhs )
176826 Возвращает *this
```

<a id="sym-1977363"></a>

## VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176830 · function

```
VULKAN_HPP_CONSTEXPR_14 SetStateFlagsIndirectCommandNV & VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::setData(uint32_t data_)
```

Границы Ctags · строки 176830–176834

```
176832 Записывает в data значение data_
176833 Возвращает *this
```

<a id="sym-1977364"></a>

## VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176836 · function

```
VULKAN_HPP_CONSTEXPR_14 SetStateFlagsIndirectCommandNV && VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::setData(uint32_t data_)
```

Границы Ctags · строки 176836–176840

```
176838 Записывает в data значение data_
176839 Возвращает std::move( *this )
```

<a id="sym-1977365"></a>

## VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator VkSetStateFlagsIndirectCommandNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176843 · function

```
VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator VkSetStateFlagsIndirectCommandNV const&() const
```

Границы Ctags · строки 176843–176846

```
176845 Возвращает *reinterpret_cast<const VkSetStateFlagsIndirectCommandNV *>( this )
```

<a id="sym-1977366"></a>

## VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator VkSetStateFlagsIndirectCommandNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176848 · function

```
VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator VkSetStateFlagsIndirectCommandNV&()
```

Границы Ctags · строки 176848–176851

```
176850 Возвращает *reinterpret_cast<VkSetStateFlagsIndirectCommandNV *>( this )
```

<a id="sym-1977367"></a>

## VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator VkSetStateFlagsIndirectCommandNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176853 · function

```
VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator VkSetStateFlagsIndirectCommandNV const*() const
```

Границы Ctags · строки 176853–176856

```
176855 Возвращает reinterpret_cast<const VkSetStateFlagsIndirectCommandNV *>( this )
```

<a id="sym-1977368"></a>

## VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator VkSetStateFlagsIndirectCommandNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176858 · function

```
VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator VkSetStateFlagsIndirectCommandNV*()
```

Границы Ctags · строки 176858–176861

```
176860 Возвращает reinterpret_cast<VkSetStateFlagsIndirectCommandNV *>( this )
```

<a id="sym-1977369"></a>

## VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176864 · function

```
std::tuple<uint32_t const &> VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::reflect() const
```

Возвращает результат std::tie с аргументами  data . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 176864–176867

```
176866 Возвращает std::tie( data )
```

<a id="sym-1977370"></a>

## VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176871 · prototype

```
auto VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator <=>(SetStateFlagsIndirectCommandNV const &) const
```

Явное объявление · строки 176871–176871

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977371"></a>

## VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176873 · function

```
bool VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator ==(SetStateFlagsIndirectCommandNV const & rhs) const
```

AST · строки 176873–176880

```
176875 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
176876   Возвращает this->reflect() == rhs.reflect()
176877   Ветка препроцессора — # else
176878     Возвращает ( data == rhs.data )
```

<a id="sym-1977372"></a>

## VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176882 · function

```
bool VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV::operator !=(SetStateFlagsIndirectCommandNV const & rhs) const
```

AST · строки 176882–176885

```
176884 Возвращает !operator==( rhs )
```

<a id="sym-1977373"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::ShaderCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176909 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::ShaderCreateInfoEXT(ShaderCreateFlagsEXT flags_={},ShaderStageFlagBits stage_=ShaderStageFlagBits::eVertex,ShaderStageFlags nextStage_={},ShaderCodeTypeEXT codeType_=ShaderCodeTypeEXT::eBinary,size_t codeSize_={},const void * pCode_={},const char * pName_={},uint32_t setLayoutCount_={},const DescriptorSetLayout * pSetLayouts_={},uint32_t pushConstantRangeCount_={},const PushConstantRange * pPushConstantRanges_={},const SpecializationInfo * pSpecializationInfo_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 176909–176936

```
176935 Пустое тело функции.
```

<a id="sym-1977374"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::ShaderCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176938 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::ShaderCreateInfoEXT(ShaderCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977375"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::ShaderCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176940 · function

```
VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::ShaderCreateInfoEXT(VkShaderCreateInfoEXT const & rhs)
```

AST · строки 176940–176942

```
176940 Инициализирует — : ShaderCreateInfoEXT( *reinterpret_cast<ShaderCreateInfoEXT const *>( &rhs ) )
176941 Пустое тело функции.
```

<a id="sym-1977376"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::ShaderCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176946 · function

```
VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::ShaderCreateInfoEXT(ShaderCreateFlagsEXT flags_,ShaderStageFlagBits stage_,ShaderStageFlags nextStage_,ShaderCodeTypeEXT codeType_,ArrayProxyNoTemporaries<const T> const & code_,const char * pName_={},ArrayProxyNoTemporaries<const DescriptorSetLayout> const & setLayouts_={},ArrayProxyNoTemporaries<const PushConstantRange> const & pushConstantRanges_={},const SpecializationInfo * pSpecializationInfo_={},const void * pNext_=nullptr)
```

AST · строки 176946–176970

```
176956 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , stage( stage_ ) , nextStage( nextStage_ ) , codeType( codeType_ ) , codeSize( code_.size() * sizeof( T ) ) , pCode( code_.data() ) , pName( pName_ ) , setLayoutCount( static_cast<uint32_t>( setLayouts_.size() ) ) , pSetLayouts( setLayouts_.data() ) , pushConstantRangeCount( static_cast<uint32_t>( pushConstantRanges_.size() ) ) , pPushConstantRanges( pushConstantRanges_.data() ) , pSpecializationInfo( pSpecializationInfo_ )
176969 Пустое тело функции.
```

<a id="sym-1977377"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176973 · prototype

```
ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator =(ShaderCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977378"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176976 · function

```
ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator =(VkShaderCreateInfoEXT const & rhs)
```

Границы Ctags · строки 176976–176980

```
176978 Записывает в *this значение *reinterpret_cast<ShaderCreateInfoEXT const *>( &rhs )
176979 Возвращает *this
```

<a id="sym-1977379"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176983 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 176983–176987

```
176985 Записывает в pNext значение pNext_
176986 Возвращает *this
```

<a id="sym-1977380"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176989 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT && VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 176989–176993

```
176991 Записывает в pNext значение pNext_
176992 Возвращает std::move( *this )
```

<a id="sym-1977381"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 176995 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setFlags(ShaderCreateFlagsEXT flags_)
```

Границы Ctags · строки 176995–176999

```
176997 Записывает в flags значение flags_
176998 Возвращает *this
```

<a id="sym-1977382"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177001 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT && VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setFlags(ShaderCreateFlagsEXT flags_)
```

Границы Ctags · строки 177001–177005

```
177003 Записывает в flags значение flags_
177004 Возвращает std::move( *this )
```

<a id="sym-1977383"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setStage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177007 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setStage(ShaderStageFlagBits stage_)
```

Границы Ctags · строки 177007–177011

```
177009 Записывает в stage значение stage_
177010 Возвращает *this
```

<a id="sym-1977384"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setStage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177013 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT && VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setStage(ShaderStageFlagBits stage_)
```

Границы Ctags · строки 177013–177017

```
177015 Записывает в stage значение stage_
177016 Возвращает std::move( *this )
```

<a id="sym-1977385"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setNextStage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177019 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setNextStage(ShaderStageFlags nextStage_)
```

Границы Ctags · строки 177019–177023

```
177021 Записывает в nextStage значение nextStage_
177022 Возвращает *this
```

<a id="sym-1977386"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setNextStage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177025 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT && VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setNextStage(ShaderStageFlags nextStage_)
```

Границы Ctags · строки 177025–177029

```
177027 Записывает в nextStage значение nextStage_
177028 Возвращает std::move( *this )
```

<a id="sym-1977387"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setCodeType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177031 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setCodeType(ShaderCodeTypeEXT codeType_)
```

Границы Ctags · строки 177031–177035

```
177033 Записывает в codeType значение codeType_
177034 Возвращает *this
```

<a id="sym-1977388"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setCodeType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177037 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT && VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setCodeType(ShaderCodeTypeEXT codeType_)
```

Границы Ctags · строки 177037–177041

```
177039 Записывает в codeType значение codeType_
177040 Возвращает std::move( *this )
```

<a id="sym-1977389"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setCodeSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177043 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setCodeSize(size_t codeSize_)
```

Границы Ctags · строки 177043–177047

```
177045 Записывает в codeSize значение codeSize_
177046 Возвращает *this
```

<a id="sym-1977390"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setCodeSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177049 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT && VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setCodeSize(size_t codeSize_)
```

Границы Ctags · строки 177049–177053

```
177051 Записывает в codeSize значение codeSize_
177052 Возвращает std::move( *this )
```

<a id="sym-1977391"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPCode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177055 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPCode(const void * pCode_)
```

Границы Ctags · строки 177055–177059

```
177057 Записывает в pCode значение pCode_
177058 Возвращает *this
```

<a id="sym-1977392"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPCode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177061 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT && VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPCode(const void * pCode_)
```

Границы Ctags · строки 177061–177065

```
177063 Записывает в pCode значение pCode_
177064 Возвращает std::move( *this )
```

<a id="sym-1977393"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setCode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177069 · function

```
ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setCode(ArrayProxyNoTemporaries<const T> const & code_)
```

Границы Ctags · строки 177069–177074

```
177071 Записывает в codeSize значение code_.size() * sizeof( T )
177072 Записывает в pCode значение code_.data()
177073 Возвращает *this
```

<a id="sym-1977394"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177077 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPName(const char * pName_)
```

Границы Ctags · строки 177077–177081

```
177079 Записывает в pName значение pName_
177080 Возвращает *this
```

<a id="sym-1977395"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177083 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT && VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPName(const char * pName_)
```

Границы Ctags · строки 177083–177087

```
177085 Записывает в pName значение pName_
177086 Возвращает std::move( *this )
```

<a id="sym-1977396"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setSetLayoutCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177089 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setSetLayoutCount(uint32_t setLayoutCount_)
```

Границы Ctags · строки 177089–177093

```
177091 Записывает в setLayoutCount значение setLayoutCount_
177092 Возвращает *this
```

<a id="sym-1977397"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setSetLayoutCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177095 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT && VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setSetLayoutCount(uint32_t setLayoutCount_)
```

Границы Ctags · строки 177095–177099

```
177097 Записывает в setLayoutCount значение setLayoutCount_
177098 Возвращает std::move( *this )
```

<a id="sym-1977398"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPSetLayouts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177101 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPSetLayouts(const DescriptorSetLayout * pSetLayouts_)
```

Границы Ctags · строки 177101–177105

```
177103 Записывает в pSetLayouts значение pSetLayouts_
177104 Возвращает *this
```

<a id="sym-1977399"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPSetLayouts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177107 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT && VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPSetLayouts(const DescriptorSetLayout * pSetLayouts_)
```

Границы Ctags · строки 177107–177111

```
177109 Записывает в pSetLayouts значение pSetLayouts_
177110 Возвращает std::move( *this )
```

<a id="sym-1977400"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setSetLayouts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177114 · function

```
ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setSetLayouts(ArrayProxyNoTemporaries<const DescriptorSetLayout> const & setLayouts_)
```

Границы Ctags · строки 177114–177119

```
177116 Записывает в setLayoutCount значение static_cast<uint32_t>( setLayouts_.size() )
177117 Записывает в pSetLayouts значение setLayouts_.data()
177118 Возвращает *this
```

<a id="sym-1977401"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPushConstantRangeCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177122 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPushConstantRangeCount(uint32_t pushConstantRangeCount_)
```

Границы Ctags · строки 177122–177126

```
177124 Записывает в pushConstantRangeCount значение pushConstantRangeCount_
177125 Возвращает *this
```

<a id="sym-1977402"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPushConstantRangeCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177128 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT && VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPushConstantRangeCount(uint32_t pushConstantRangeCount_)
```

Границы Ctags · строки 177128–177132

```
177130 Записывает в pushConstantRangeCount значение pushConstantRangeCount_
177131 Возвращает std::move( *this )
```

<a id="sym-1977403"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPPushConstantRanges

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177134 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPPushConstantRanges(const PushConstantRange * pPushConstantRanges_)
```

Границы Ctags · строки 177134–177138

```
177136 Записывает в pPushConstantRanges значение pPushConstantRanges_
177137 Возвращает *this
```

<a id="sym-1977404"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPPushConstantRanges

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177140 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT && VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPPushConstantRanges(const PushConstantRange * pPushConstantRanges_)
```

Границы Ctags · строки 177140–177144

```
177142 Записывает в pPushConstantRanges значение pPushConstantRanges_
177143 Возвращает std::move( *this )
```

<a id="sym-1977405"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPushConstantRanges

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177147 · function

```
ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPushConstantRanges(ArrayProxyNoTemporaries<const PushConstantRange> const & pushConstantRanges_)
```

Границы Ctags · строки 177147–177152

```
177149 Записывает в pushConstantRangeCount значение static_cast<uint32_t>( pushConstantRanges_.size() )
177150 Записывает в pPushConstantRanges значение pushConstantRanges_.data()
177151 Возвращает *this
```

<a id="sym-1977406"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPSpecializationInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177155 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPSpecializationInfo(const SpecializationInfo * pSpecializationInfo_)
```

Границы Ctags · строки 177155–177159

```
177157 Записывает в pSpecializationInfo значение pSpecializationInfo_
177158 Возвращает *this
```

<a id="sym-1977407"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPSpecializationInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177161 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderCreateInfoEXT && VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::setPSpecializationInfo(const SpecializationInfo * pSpecializationInfo_)
```

Границы Ctags · строки 177161–177165

```
177163 Записывает в pSpecializationInfo значение pSpecializationInfo_
177164 Возвращает std::move( *this )
```

<a id="sym-1977408"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator VkShaderCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177168 · function

```
VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator VkShaderCreateInfoEXT const&() const
```

Границы Ctags · строки 177168–177171

```
177170 Возвращает *reinterpret_cast<const VkShaderCreateInfoEXT *>( this )
```

<a id="sym-1977409"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator VkShaderCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177173 · function

```
VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator VkShaderCreateInfoEXT&()
```

Границы Ctags · строки 177173–177176

```
177175 Возвращает *reinterpret_cast<VkShaderCreateInfoEXT *>( this )
```

<a id="sym-1977410"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator VkShaderCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177178 · function

```
VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator VkShaderCreateInfoEXT const*() const
```

Границы Ctags · строки 177178–177181

```
177180 Возвращает reinterpret_cast<const VkShaderCreateInfoEXT *>( this )
```

<a id="sym-1977411"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator VkShaderCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177183 · function

```
VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator VkShaderCreateInfoEXT*()
```

Границы Ctags · строки 177183–177186

```
177185 Возвращает reinterpret_cast<VkShaderCreateInfoEXT *>( this )
```

<a id="sym-1977412"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177203 · function

```
VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, stage, nextStage, codeType, codeSize, pCode, pName, setLayoutCount, pSetLayouts, pushConstantRangeCount, pPushConstantRanges, pSpecializationInfo . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177203–177219

```
177205 Возвращает std::tie( sType, pNext, flags, stage, nextStage, codeType, codeSize, pCode, pName, setLayoutCount, pSetLayouts, pushConstantRangeCount, pPushConstantRanges, pSpecializationInfo )
```

<a id="sym-1977413"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177223 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator <=>(ShaderCreateInfoEXT const & rhs) const
```

AST · строки 177223–177256

```
177225 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
177226   Возвращает cmp
177227 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
177228   Возвращает cmp
177229 Если ( auto cmp = flags <=> rhs.flags; cmp != 0 )
177230   Возвращает cmp
177231 Если ( auto cmp = stage <=> rhs.stage; cmp != 0 )
177232   Возвращает cmp
177233 Если ( auto cmp = nextStage <=> rhs.nextStage; cmp != 0 )
177234   Возвращает cmp
177235 Если ( auto cmp = codeType <=> rhs.codeType; cmp != 0 )
177236   Возвращает cmp
177237 Если ( auto cmp = codeSize <=> rhs.codeSize; cmp != 0 )
177238   Возвращает cmp
177239 Если ( auto cmp = pCode <=> rhs.pCode; cmp != 0 )
177240   Возвращает cmp
177241 Если ( pName != rhs.pName )
177242   Если ( auto cmp = strcmp( pName, rhs.pName ); cmp != 0 )
177243     Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
177244 Если ( auto cmp = setLayoutCount <=> rhs.setLayoutCount; cmp != 0 )
177245   Возвращает cmp
177246 Если ( auto cmp = pSetLayouts <=> rhs.pSetLayouts; cmp != 0 )
177247   Возвращает cmp
177248 Если ( auto cmp = pushConstantRangeCount <=> rhs.pushConstantRangeCount; cmp != 0 )
177249   Возвращает cmp
177250 Если ( auto cmp = pPushConstantRanges <=> rhs.pPushConstantRanges; cmp != 0 )
177251   Возвращает cmp
177252 Если ( auto cmp = pSpecializationInfo <=> rhs.pSpecializationInfo; cmp != 0 )
177253   Возвращает cmp
177255 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1977414"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177259 · function

```
bool VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator ==(ShaderCreateInfoEXT const & rhs) const
```

AST · строки 177259–177266

```
177261 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( stage == rhs.stage ) && ( nextStage == rhs.nextStage ) && ( codeType == rhs.codeType ) && ( codeSize == rhs.codeSize ) && ( pCode == rhs.pCode ) && ( ( pName == rhs.pName ) || ( strcmp( pName, rhs.pName ) == 0 ) ) && ( setLayoutCount == rhs.setLayoutCount ) && ( pSetLayouts == rhs.pSetLayouts ) && ( pushConstantRangeCount == rhs.pushConstantRangeCount ) && ( pPushConstantRanges == rhs.pPushConstantRanges ) && ( pSpecializationInfo == rhs.pSpecializationInfo )
```

<a id="sym-1977415"></a>

## VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177268 · function

```
bool VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT::operator !=(ShaderCreateInfoEXT const & rhs) const
```

AST · строки 177268–177271

```
177270 Возвращает !operator==( rhs )
```

<a id="sym-1977416"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::ShaderDescriptorSetAndBindingMappingInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177314 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::ShaderDescriptorSetAndBindingMappingInfoEXT(uint32_t mappingCount_={},const DescriptorSetAndBindingMappingEXT * pMappings_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 177314–177321

```
177320 Пустое тело функции.
```

<a id="sym-1977417"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::ShaderDescriptorSetAndBindingMappingInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177323 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::ShaderDescriptorSetAndBindingMappingInfoEXT(ShaderDescriptorSetAndBindingMappingInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977418"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::ShaderDescriptorSetAndBindingMappingInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177325 · function

```
VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::ShaderDescriptorSetAndBindingMappingInfoEXT(VkShaderDescriptorSetAndBindingMappingInfoEXT const & rhs)
```

AST · строки 177325–177328

```
177326 Инициализирует — : ShaderDescriptorSetAndBindingMappingInfoEXT( *reinterpret_cast<ShaderDescriptorSetAndBindingMappingInfoEXT const *>( &rhs ) )
177327 Пустое тело функции.
```

<a id="sym-1977419"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::ShaderDescriptorSetAndBindingMappingInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177331 · function

```
VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::ShaderDescriptorSetAndBindingMappingInfoEXT(ArrayProxyNoTemporaries<const DescriptorSetAndBindingMappingEXT> const & mappings_,const void * pNext_=nullptr)
```

AST · строки 177331–177335

```
177333 Инициализирует — : pNext( pNext_ ), mappingCount( static_cast<uint32_t>( mappings_.size() ) ), pMappings( mappings_.data() )
177334 Пустое тело функции.
```

<a id="sym-1977420"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177338 · prototype

```
ShaderDescriptorSetAndBindingMappingInfoEXT & VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator =(ShaderDescriptorSetAndBindingMappingInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977421"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177341 · function

```
ShaderDescriptorSetAndBindingMappingInfoEXT & VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator =(VkShaderDescriptorSetAndBindingMappingInfoEXT const & rhs)
```

Границы Ctags · строки 177341–177345

```
177343 Записывает в *this значение *reinterpret_cast<ShaderDescriptorSetAndBindingMappingInfoEXT const *>( &rhs )
177344 Возвращает *this
```

<a id="sym-1977422"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177348 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderDescriptorSetAndBindingMappingInfoEXT & VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 177348–177352

```
177350 Записывает в pNext значение pNext_
177351 Возвращает *this
```

<a id="sym-1977423"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177354 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderDescriptorSetAndBindingMappingInfoEXT && VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 177354–177358

```
177356 Записывает в pNext значение pNext_
177357 Возвращает std::move( *this )
```

<a id="sym-1977424"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::setMappingCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177360 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderDescriptorSetAndBindingMappingInfoEXT & VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::setMappingCount(uint32_t mappingCount_)
```

Границы Ctags · строки 177360–177364

```
177362 Записывает в mappingCount значение mappingCount_
177363 Возвращает *this
```

<a id="sym-1977425"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::setMappingCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177366 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderDescriptorSetAndBindingMappingInfoEXT && VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::setMappingCount(uint32_t mappingCount_)
```

Границы Ctags · строки 177366–177370

```
177368 Записывает в mappingCount значение mappingCount_
177369 Возвращает std::move( *this )
```

<a id="sym-1977426"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::setPMappings

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177372 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderDescriptorSetAndBindingMappingInfoEXT & VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::setPMappings(const DescriptorSetAndBindingMappingEXT * pMappings_)
```

Границы Ctags · строки 177372–177377

```
177375 Записывает в pMappings значение pMappings_
177376 Возвращает *this
```

<a id="sym-1977427"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::setPMappings

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177379 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderDescriptorSetAndBindingMappingInfoEXT && VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::setPMappings(const DescriptorSetAndBindingMappingEXT * pMappings_)
```

Границы Ctags · строки 177379–177384

```
177382 Записывает в pMappings значение pMappings_
177383 Возвращает std::move( *this )
```

<a id="sym-1977428"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::setMappings

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177388 · function

```
ShaderDescriptorSetAndBindingMappingInfoEXT & VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::setMappings(ArrayProxyNoTemporaries<const DescriptorSetAndBindingMappingEXT> const & mappings_)
```

AST · строки 177388–177393

```
177390 Записывает в mappingCount значение static_cast<uint32_t>( mappings_.size() )
177391 Записывает в pMappings значение mappings_.data()
177392 Возвращает *this
```

<a id="sym-1977429"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator VkShaderDescriptorSetAndBindingMappingInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177397 · function

```
VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator VkShaderDescriptorSetAndBindingMappingInfoEXT const&() const
```

Границы Ctags · строки 177397–177400

```
177399 Возвращает *reinterpret_cast<const VkShaderDescriptorSetAndBindingMappingInfoEXT *>( this )
```

<a id="sym-1977430"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator VkShaderDescriptorSetAndBindingMappingInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177402 · function

```
VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator VkShaderDescriptorSetAndBindingMappingInfoEXT&()
```

Границы Ctags · строки 177402–177405

```
177404 Возвращает *reinterpret_cast<VkShaderDescriptorSetAndBindingMappingInfoEXT *>( this )
```

<a id="sym-1977431"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator VkShaderDescriptorSetAndBindingMappingInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177407 · function

```
VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator VkShaderDescriptorSetAndBindingMappingInfoEXT const*() const
```

Границы Ctags · строки 177407–177410

```
177409 Возвращает reinterpret_cast<const VkShaderDescriptorSetAndBindingMappingInfoEXT *>( this )
```

<a id="sym-1977432"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator VkShaderDescriptorSetAndBindingMappingInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177412 · function

```
VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator VkShaderDescriptorSetAndBindingMappingInfoEXT*()
```

Границы Ctags · строки 177412–177415

```
177414 Возвращает reinterpret_cast<VkShaderDescriptorSetAndBindingMappingInfoEXT *>( this )
```

<a id="sym-1977433"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177419 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const DescriptorSetAndBindingMappingEXT * const &> VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, mappingCount, pMappings . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177419–177422

```
177421 Возвращает std::tie( sType, pNext, mappingCount, pMappings )
```

<a id="sym-1977434"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177426 · prototype

```
auto VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator <=>(ShaderDescriptorSetAndBindingMappingInfoEXT const &) const
```

Явное объявление · строки 177426–177426

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977435"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177428 · function

```
bool VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator ==(ShaderDescriptorSetAndBindingMappingInfoEXT const & rhs) const
```

AST · строки 177428–177435

```
177430 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
177431   Возвращает this->reflect() == rhs.reflect()
177432   Ветка препроцессора — # else
177433     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( mappingCount == rhs.mappingCount ) && ( pMappings == rhs.pMappings )
```

<a id="sym-1977436"></a>

## VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177437 · function

```
bool VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT::operator !=(ShaderDescriptorSetAndBindingMappingInfoEXT const & rhs) const
```

AST · строки 177437–177440

```
177439 Возвращает !operator==( rhs )
```

<a id="sym-1977437"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::ShaderModuleCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177473 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::ShaderModuleCreateInfo(ShaderModuleCreateFlags flags_={},size_t codeSize_={},const uint32_t * pCode_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 177473–177482

```
177481 Пустое тело функции.
```

<a id="sym-1977438"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::ShaderModuleCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177484 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::ShaderModuleCreateInfo(ShaderModuleCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977439"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::ShaderModuleCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177486 · function

```
VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::ShaderModuleCreateInfo(VkShaderModuleCreateInfo const & rhs)
```

AST · строки 177486–177489

```
177487 Инициализирует — : ShaderModuleCreateInfo( *reinterpret_cast<ShaderModuleCreateInfo const *>( &rhs ) )
177488 Пустое тело функции.
```

<a id="sym-1977440"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::ShaderModuleCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177492 · function

```
VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::ShaderModuleCreateInfo(ShaderModuleCreateFlags flags_,ArrayProxyNoTemporaries<const uint32_t> const & code_,const void * pNext_=nullptr)
```

AST · строки 177492–177495

```
177493 Инициализирует — : pNext( pNext_ ), flags( flags_ ), codeSize( code_.size() * 4 ), pCode( code_.data() )
177494 Пустое тело функции.
```

<a id="sym-1977441"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177498 · prototype

```
ShaderModuleCreateInfo & VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator =(ShaderModuleCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977442"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177501 · function

```
ShaderModuleCreateInfo & VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator =(VkShaderModuleCreateInfo const & rhs)
```

Границы Ctags · строки 177501–177505

```
177503 Записывает в *this значение *reinterpret_cast<ShaderModuleCreateInfo const *>( &rhs )
177504 Возвращает *this
```

<a id="sym-1977443"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177508 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderModuleCreateInfo & VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 177508–177512

```
177510 Записывает в pNext значение pNext_
177511 Возвращает *this
```

<a id="sym-1977444"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177514 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderModuleCreateInfo && VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 177514–177518

```
177516 Записывает в pNext значение pNext_
177517 Возвращает std::move( *this )
```

<a id="sym-1977445"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177520 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderModuleCreateInfo & VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setFlags(ShaderModuleCreateFlags flags_)
```

Границы Ctags · строки 177520–177524

```
177522 Записывает в flags значение flags_
177523 Возвращает *this
```

<a id="sym-1977446"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177526 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderModuleCreateInfo && VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setFlags(ShaderModuleCreateFlags flags_)
```

Границы Ctags · строки 177526–177530

```
177528 Записывает в flags значение flags_
177529 Возвращает std::move( *this )
```

<a id="sym-1977447"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setCodeSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177532 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderModuleCreateInfo & VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setCodeSize(size_t codeSize_)
```

Границы Ctags · строки 177532–177536

```
177534 Записывает в codeSize значение codeSize_
177535 Возвращает *this
```

<a id="sym-1977448"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setCodeSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177538 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderModuleCreateInfo && VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setCodeSize(size_t codeSize_)
```

Границы Ctags · строки 177538–177542

```
177540 Записывает в codeSize значение codeSize_
177541 Возвращает std::move( *this )
```

<a id="sym-1977449"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setPCode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177544 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderModuleCreateInfo & VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setPCode(const uint32_t * pCode_)
```

Границы Ctags · строки 177544–177548

```
177546 Записывает в pCode значение pCode_
177547 Возвращает *this
```

<a id="sym-1977450"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setPCode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177550 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderModuleCreateInfo && VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setPCode(const uint32_t * pCode_)
```

Границы Ctags · строки 177550–177554

```
177552 Записывает в pCode значение pCode_
177553 Возвращает std::move( *this )
```

<a id="sym-1977451"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setCode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177557 · function

```
ShaderModuleCreateInfo & VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::setCode(ArrayProxyNoTemporaries<const uint32_t> const & code_)
```

Границы Ctags · строки 177557–177562

```
177559 Записывает в codeSize значение code_.size() * 4
177560 Записывает в pCode значение code_.data()
177561 Возвращает *this
```

<a id="sym-1977452"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator VkShaderModuleCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177566 · function

```
VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator VkShaderModuleCreateInfo const&() const
```

Границы Ctags · строки 177566–177569

```
177568 Возвращает *reinterpret_cast<const VkShaderModuleCreateInfo *>( this )
```

<a id="sym-1977453"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator VkShaderModuleCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177571 · function

```
VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator VkShaderModuleCreateInfo&()
```

Границы Ctags · строки 177571–177574

```
177573 Возвращает *reinterpret_cast<VkShaderModuleCreateInfo *>( this )
```

<a id="sym-1977454"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator VkShaderModuleCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177576 · function

```
VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator VkShaderModuleCreateInfo const*() const
```

Границы Ctags · строки 177576–177579

```
177578 Возвращает reinterpret_cast<const VkShaderModuleCreateInfo *>( this )
```

<a id="sym-1977455"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator VkShaderModuleCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177581 · function

```
VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator VkShaderModuleCreateInfo*()
```

Границы Ctags · строки 177581–177584

```
177583 Возвращает reinterpret_cast<VkShaderModuleCreateInfo *>( this )
```

<a id="sym-1977456"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177588 · function

```
std::tuple<StructureType const &,const void * const &,ShaderModuleCreateFlags const &,size_t const &,const uint32_t * const &> VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, codeSize, pCode . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177588–177591

```
177590 Возвращает std::tie( sType, pNext, flags, codeSize, pCode )
```

<a id="sym-1977457"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177595 · prototype

```
auto VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator <=>(ShaderModuleCreateInfo const &) const
```

Явное объявление · строки 177595–177595

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977458"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177597 · function

```
bool VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator ==(ShaderModuleCreateInfo const & rhs) const
```

AST · строки 177597–177604

```
177599 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
177600   Возвращает this->reflect() == rhs.reflect()
177601   Ветка препроцессора — # else
177602     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( codeSize == rhs.codeSize ) && ( pCode == rhs.pCode )
```

<a id="sym-1977459"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177606 · function

```
bool VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo::operator !=(ShaderModuleCreateInfo const & rhs) const
```

AST · строки 177606–177609

```
177608 Возвращает !operator==( rhs )
```

<a id="sym-1977460"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::ShaderModuleIdentifierEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177643 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::ShaderModuleIdentifierEXT(uint32_t identifierSize_={},std::array<uint8_t,VK_MAX_SHADER_MODULE_IDENTIFIER_SIZE_EXT> const & identifier_={},void * pNext_=nullptr)
```

Границы Ctags · строки 177643–177650

```
177649 Пустое тело функции.
```

<a id="sym-1977461"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::ShaderModuleIdentifierEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177652 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::ShaderModuleIdentifierEXT(ShaderModuleIdentifierEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977462"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::ShaderModuleIdentifierEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177654 · function

```
VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::ShaderModuleIdentifierEXT(VkShaderModuleIdentifierEXT const & rhs)
```

AST · строки 177654–177657

```
177655 Инициализирует — : ShaderModuleIdentifierEXT( *reinterpret_cast<ShaderModuleIdentifierEXT const *>( &rhs ) )
177656 Пустое тело функции.
```

<a id="sym-1977463"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177659 · prototype

```
ShaderModuleIdentifierEXT & VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator =(ShaderModuleIdentifierEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977464"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177662 · function

```
ShaderModuleIdentifierEXT & VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator =(VkShaderModuleIdentifierEXT const & rhs)
```

Границы Ctags · строки 177662–177666

```
177664 Записывает в *this значение *reinterpret_cast<ShaderModuleIdentifierEXT const *>( &rhs )
177665 Возвращает *this
```

<a id="sym-1977465"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator VkShaderModuleIdentifierEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177668 · function

```
VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator VkShaderModuleIdentifierEXT const&() const
```

Границы Ctags · строки 177668–177671

```
177670 Возвращает *reinterpret_cast<const VkShaderModuleIdentifierEXT *>( this )
```

<a id="sym-1977466"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator VkShaderModuleIdentifierEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177673 · function

```
VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator VkShaderModuleIdentifierEXT&()
```

Границы Ctags · строки 177673–177676

```
177675 Возвращает *reinterpret_cast<VkShaderModuleIdentifierEXT *>( this )
```

<a id="sym-1977467"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator VkShaderModuleIdentifierEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177678 · function

```
VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator VkShaderModuleIdentifierEXT const*() const
```

Границы Ctags · строки 177678–177681

```
177680 Возвращает reinterpret_cast<const VkShaderModuleIdentifierEXT *>( this )
```

<a id="sym-1977468"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator VkShaderModuleIdentifierEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177683 · function

```
VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator VkShaderModuleIdentifierEXT*()
```

Границы Ctags · строки 177683–177686

```
177685 Возвращает reinterpret_cast<VkShaderModuleIdentifierEXT *>( this )
```

<a id="sym-1977469"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177690 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,ArrayWrapper1D<uint8_t,VK_MAX_SHADER_MODULE_IDENTIFIER_SIZE_EXT> const &> VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, identifierSize, identifier . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177690–177693

```
177692 Возвращает std::tie( sType, pNext, identifierSize, identifier )
```

<a id="sym-1977470"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177697 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator <=>(ShaderModuleIdentifierEXT const & rhs) const
```

AST · строки 177697–177712

```
177699 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
177700   Возвращает cmp
177701 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
177702   Возвращает cmp
177703 Если ( auto cmp = identifierSize <=> rhs.identifierSize; cmp != 0 )
177704   Возвращает cmp
177705 Цикл — for ( size_t i = 0; i < identifierSize; ++i )
177707   Если ( auto cmp = identifier[i] <=> rhs.identifier[i]; cmp != 0 )
177708     Возвращает cmp
177711 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1977471"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177715 · function

```
bool VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator ==(ShaderModuleIdentifierEXT const & rhs) const
```

AST · строки 177715–177719

```
177717 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( identifierSize == rhs.identifierSize ) && ( memcmp( identifier, rhs.identifier, identifierSize * sizeof( uint8_t ) ) == 0 )
```

<a id="sym-1977472"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177721 · function

```
bool VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT::operator !=(ShaderModuleIdentifierEXT const & rhs) const
```

AST · строки 177721–177724

```
177723 Возвращает !operator==( rhs )
```

<a id="sym-1977473"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::ShaderModuleValidationCacheCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177757 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::ShaderModuleValidationCacheCreateInfoEXT(ValidationCacheEXT validationCache_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 177757–177761

```
177760 Пустое тело функции.
```

<a id="sym-1977474"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::ShaderModuleValidationCacheCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177763 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::ShaderModuleValidationCacheCreateInfoEXT(ShaderModuleValidationCacheCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977475"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::ShaderModuleValidationCacheCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177765 · function

```
VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::ShaderModuleValidationCacheCreateInfoEXT(VkShaderModuleValidationCacheCreateInfoEXT const & rhs)
```

AST · строки 177765–177768

```
177766 Инициализирует — : ShaderModuleValidationCacheCreateInfoEXT( *reinterpret_cast<ShaderModuleValidationCacheCreateInfoEXT const *>( &rhs ) )
177767 Пустое тело функции.
```

<a id="sym-1977476"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177770 · prototype

```
ShaderModuleValidationCacheCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator =(ShaderModuleValidationCacheCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977477"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177773 · function

```
ShaderModuleValidationCacheCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator =(VkShaderModuleValidationCacheCreateInfoEXT const & rhs)
```

Границы Ctags · строки 177773–177777

```
177775 Записывает в *this значение *reinterpret_cast<ShaderModuleValidationCacheCreateInfoEXT const *>( &rhs )
177776 Возвращает *this
```

<a id="sym-1977478"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177780 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderModuleValidationCacheCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 177780–177784

```
177782 Записывает в pNext значение pNext_
177783 Возвращает *this
```

<a id="sym-1977479"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177786 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderModuleValidationCacheCreateInfoEXT && VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 177786–177790

```
177788 Записывает в pNext значение pNext_
177789 Возвращает std::move( *this )
```

<a id="sym-1977480"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::setValidationCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177792 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderModuleValidationCacheCreateInfoEXT & VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::setValidationCache(ValidationCacheEXT validationCache_)
```

Границы Ctags · строки 177792–177796

```
177794 Записывает в validationCache значение validationCache_
177795 Возвращает *this
```

<a id="sym-1977481"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::setValidationCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177798 · function

```
VULKAN_HPP_CONSTEXPR_14 ShaderModuleValidationCacheCreateInfoEXT && VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::setValidationCache(ValidationCacheEXT validationCache_)
```

Границы Ctags · строки 177798–177802

```
177800 Записывает в validationCache значение validationCache_
177801 Возвращает std::move( *this )
```

<a id="sym-1977482"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator VkShaderModuleValidationCacheCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177805 · function

```
VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator VkShaderModuleValidationCacheCreateInfoEXT const&() const
```

Границы Ctags · строки 177805–177808

```
177807 Возвращает *reinterpret_cast<const VkShaderModuleValidationCacheCreateInfoEXT *>( this )
```

<a id="sym-1977483"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator VkShaderModuleValidationCacheCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177810 · function

```
VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator VkShaderModuleValidationCacheCreateInfoEXT&()
```

Границы Ctags · строки 177810–177813

```
177812 Возвращает *reinterpret_cast<VkShaderModuleValidationCacheCreateInfoEXT *>( this )
```

<a id="sym-1977484"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator VkShaderModuleValidationCacheCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177815 · function

```
VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator VkShaderModuleValidationCacheCreateInfoEXT const*() const
```

Границы Ctags · строки 177815–177818

```
177817 Возвращает reinterpret_cast<const VkShaderModuleValidationCacheCreateInfoEXT *>( this )
```

<a id="sym-1977485"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator VkShaderModuleValidationCacheCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177820 · function

```
VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator VkShaderModuleValidationCacheCreateInfoEXT*()
```

Границы Ctags · строки 177820–177823

```
177822 Возвращает reinterpret_cast<VkShaderModuleValidationCacheCreateInfoEXT *>( this )
```

<a id="sym-1977486"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177826 · function

```
std::tuple<StructureType const &,const void * const &,ValidationCacheEXT const &> VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, validationCache . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 177826–177829

```
177828 Возвращает std::tie( sType, pNext, validationCache )
```

<a id="sym-1977487"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177833 · prototype

```
auto VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator <=>(ShaderModuleValidationCacheCreateInfoEXT const &) const
```

Явное объявление · строки 177833–177833

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977488"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177835 · function

```
bool VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator ==(ShaderModuleValidationCacheCreateInfoEXT const & rhs) const
```

AST · строки 177835–177842

```
177837 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
177838   Возвращает this->reflect() == rhs.reflect()
177839   Ветка препроцессора — # else
177840     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( validationCache == rhs.validationCache )
```

<a id="sym-1977489"></a>

## VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177844 · function

```
bool VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT::operator !=(ShaderModuleValidationCacheCreateInfoEXT const & rhs) const
```

AST · строки 177844–177847

```
177846 Возвращает !operator==( rhs )
```

<a id="sym-1977490"></a>

## VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::ShaderResourceUsageAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177876 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::ShaderResourceUsageAMD(uint32_t numUsedVgprs_={},uint32_t numUsedSgprs_={},uint32_t ldsSizePerLocalWorkGroup_={},size_t ldsUsageSizeInBytes_={},size_t scratchMemUsageInBytes_={} )
```

Границы Ctags · строки 177876–177887

```
177886 Пустое тело функции.
```

<a id="sym-1977491"></a>

## VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::ShaderResourceUsageAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177889 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::ShaderResourceUsageAMD(ShaderResourceUsageAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977492"></a>

## VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::ShaderResourceUsageAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177891 · function

```
VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::ShaderResourceUsageAMD(VkShaderResourceUsageAMD const & rhs)
```

AST · строки 177891–177894

```
177892 Инициализирует — : ShaderResourceUsageAMD( *reinterpret_cast<ShaderResourceUsageAMD const *>( &rhs ) )
177893 Пустое тело функции.
```

<a id="sym-1977493"></a>

## VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177896 · prototype

```
ShaderResourceUsageAMD & VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator =(ShaderResourceUsageAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977494"></a>

## VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177899 · function

```
ShaderResourceUsageAMD & VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator =(VkShaderResourceUsageAMD const & rhs)
```

Границы Ctags · строки 177899–177903

```
177901 Записывает в *this значение *reinterpret_cast<ShaderResourceUsageAMD const *>( &rhs )
177902 Возвращает *this
```

<a id="sym-1977495"></a>

## VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator VkShaderResourceUsageAMD const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177905 · function

```
VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator VkShaderResourceUsageAMD const&() const
```

Границы Ctags · строки 177905–177908

```
177907 Возвращает *reinterpret_cast<const VkShaderResourceUsageAMD *>( this )
```

<a id="sym-1977496"></a>

## VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator VkShaderResourceUsageAMD&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177910 · function

```
VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator VkShaderResourceUsageAMD&()
```

Границы Ctags · строки 177910–177913

```
177912 Возвращает *reinterpret_cast<VkShaderResourceUsageAMD *>( this )
```

<a id="sym-1977497"></a>

## VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator VkShaderResourceUsageAMD const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177915 · function

```
VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator VkShaderResourceUsageAMD const*() const
```

Границы Ctags · строки 177915–177918

```
177917 Возвращает reinterpret_cast<const VkShaderResourceUsageAMD *>( this )
```

<a id="sym-1977498"></a>

## VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator VkShaderResourceUsageAMD*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177920 · function

```
VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator VkShaderResourceUsageAMD*()
```

Границы Ctags · строки 177920–177923

```
177922 Возвращает reinterpret_cast<VkShaderResourceUsageAMD *>( this )
```

<a id="sym-1977499"></a>

## VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177926 · function

```
std::tuple<uint32_t const &,uint32_t const &,uint32_t const &,size_t const &,size_t const &> VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::reflect() const
```

Возвращает результат std::tie с аргументами  numUsedVgprs, numUsedSgprs, ldsSizePerLocalWorkGroup, ldsUsageSizeInBytes, scratchMemUsageInBytes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 177926–177929

```
177928 Возвращает std::tie( numUsedVgprs, numUsedSgprs, ldsSizePerLocalWorkGroup, ldsUsageSizeInBytes, scratchMemUsageInBytes )
```

<a id="sym-1977500"></a>

## VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177933 · prototype

```
auto VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator <=>(ShaderResourceUsageAMD const &) const
```

Явное объявление · строки 177933–177933

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977501"></a>

## VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177935 · function

```
bool VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator ==(ShaderResourceUsageAMD const & rhs) const
```

AST · строки 177935–177943

```
177937 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
177938   Возвращает this->reflect() == rhs.reflect()
177939   Ветка препроцессора — # else
177940     Возвращает ( numUsedVgprs == rhs.numUsedVgprs ) && ( numUsedSgprs == rhs.numUsedSgprs ) && ( ldsSizePerLocalWorkGroup == rhs.ldsSizePerLocalWorkGroup ) && ( ldsUsageSizeInBytes == rhs.ldsUsageSizeInBytes ) && ( scratchMemUsageInBytes == rhs.scratchMemUsageInBytes )
```

<a id="sym-1977502"></a>

## VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177945 · function

```
bool VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD::operator !=(ShaderResourceUsageAMD const & rhs) const
```

AST · строки 177945–177948

```
177947 Возвращает !operator==( rhs )
```

<a id="sym-1977503"></a>

## VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::ShaderStatisticsInfoAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177973 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::ShaderStatisticsInfoAMD(ShaderStageFlags shaderStageMask_={},ShaderResourceUsageAMD resourceUsage_={},uint32_t numPhysicalVgprs_={},uint32_t numPhysicalSgprs_={},uint32_t numAvailableVgprs_={},uint32_t numAvailableSgprs_={},std::array<uint32_t,3> const & computeWorkGroupSize_={} )
```

Границы Ctags · строки 177973–177988

```
177987 Пустое тело функции.
```

<a id="sym-1977504"></a>

## VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::ShaderStatisticsInfoAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177990 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::ShaderStatisticsInfoAMD(ShaderStatisticsInfoAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977505"></a>

## VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::ShaderStatisticsInfoAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177992 · function

```
VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::ShaderStatisticsInfoAMD(VkShaderStatisticsInfoAMD const & rhs)
```

AST · строки 177992–177995

```
177993 Инициализирует — : ShaderStatisticsInfoAMD( *reinterpret_cast<ShaderStatisticsInfoAMD const *>( &rhs ) )
177994 Пустое тело функции.
```

<a id="sym-1977506"></a>

## VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 177997 · prototype

```
ShaderStatisticsInfoAMD & VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator =(ShaderStatisticsInfoAMD const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977507"></a>

## VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178000 · function

```
ShaderStatisticsInfoAMD & VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator =(VkShaderStatisticsInfoAMD const & rhs)
```

Границы Ctags · строки 178000–178004

```
178002 Записывает в *this значение *reinterpret_cast<ShaderStatisticsInfoAMD const *>( &rhs )
178003 Возвращает *this
```

<a id="sym-1977508"></a>

## VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator VkShaderStatisticsInfoAMD const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178006 · function

```
VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator VkShaderStatisticsInfoAMD const&() const
```

Границы Ctags · строки 178006–178009

```
178008 Возвращает *reinterpret_cast<const VkShaderStatisticsInfoAMD *>( this )
```

<a id="sym-1977509"></a>

## VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator VkShaderStatisticsInfoAMD&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178011 · function

```
VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator VkShaderStatisticsInfoAMD&()
```

Границы Ctags · строки 178011–178014

```
178013 Возвращает *reinterpret_cast<VkShaderStatisticsInfoAMD *>( this )
```

<a id="sym-1977510"></a>

## VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator VkShaderStatisticsInfoAMD const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178016 · function

```
VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator VkShaderStatisticsInfoAMD const*() const
```

Границы Ctags · строки 178016–178019

```
178018 Возвращает reinterpret_cast<const VkShaderStatisticsInfoAMD *>( this )
```

<a id="sym-1977511"></a>

## VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator VkShaderStatisticsInfoAMD*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178021 · function

```
VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator VkShaderStatisticsInfoAMD*()
```

Границы Ctags · строки 178021–178024

```
178023 Возвращает reinterpret_cast<VkShaderStatisticsInfoAMD *>( this )
```

<a id="sym-1977512"></a>

## VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178034 · function

```
VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::reflect() const
```

Возвращает результат std::tie с аргументами  shaderStageMask, resourceUsage, numPhysicalVgprs, numPhysicalSgprs, numAvailableVgprs, numAvailableSgprs, computeWorkGroupSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178034–178037

```
178036 Возвращает std::tie( shaderStageMask, resourceUsage, numPhysicalVgprs, numPhysicalSgprs, numAvailableVgprs, numAvailableSgprs, computeWorkGroupSize )
```

<a id="sym-1977513"></a>

## VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178041 · prototype

```
auto VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator <=>(ShaderStatisticsInfoAMD const &) const
```

Явное объявление · строки 178041–178041

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977514"></a>

## VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178043 · function

```
bool VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator ==(ShaderStatisticsInfoAMD const & rhs) const
```

AST · строки 178043–178052

```
178045 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
178046   Возвращает this->reflect() == rhs.reflect()
178047   Ветка препроцессора — # else
178048     Возвращает ( shaderStageMask == rhs.shaderStageMask ) && ( resourceUsage == rhs.resourceUsage ) && ( numPhysicalVgprs == rhs.numPhysicalVgprs ) && ( numPhysicalSgprs == rhs.numPhysicalSgprs ) && ( numAvailableVgprs == rhs.numAvailableVgprs ) && ( numAvailableSgprs == rhs.numAvailableSgprs ) && ( computeWorkGroupSize == rhs.computeWorkGroupSize )
```

<a id="sym-1977515"></a>

## VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178054 · function

```
bool VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD::operator !=(ShaderStatisticsInfoAMD const & rhs) const
```

AST · строки 178054–178057

```
178056 Возвращает !operator==( rhs )
```

<a id="sym-1977516"></a>

## VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::SharedPresentSurfaceCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178088 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::SharedPresentSurfaceCapabilitiesKHR(ImageUsageFlags sharedPresentSupportedUsageFlags_={},void * pNext_=nullptr)
```

Границы Ctags · строки 178088–178093

```
178092 Пустое тело функции.
```

<a id="sym-1977517"></a>

## VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::SharedPresentSurfaceCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178095 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::SharedPresentSurfaceCapabilitiesKHR(SharedPresentSurfaceCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977518"></a>

## VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::SharedPresentSurfaceCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178097 · function

```
VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::SharedPresentSurfaceCapabilitiesKHR(VkSharedPresentSurfaceCapabilitiesKHR const & rhs)
```

AST · строки 178097–178100

```
178098 Инициализирует — : SharedPresentSurfaceCapabilitiesKHR( *reinterpret_cast<SharedPresentSurfaceCapabilitiesKHR const *>( &rhs ) )
178099 Пустое тело функции.
```

<a id="sym-1977519"></a>

## VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178102 · prototype

```
SharedPresentSurfaceCapabilitiesKHR & VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator =(SharedPresentSurfaceCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977520"></a>

## VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178105 · function

```
SharedPresentSurfaceCapabilitiesKHR & VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator =(VkSharedPresentSurfaceCapabilitiesKHR const & rhs)
```

Границы Ctags · строки 178105–178109

```
178107 Записывает в *this значение *reinterpret_cast<SharedPresentSurfaceCapabilitiesKHR const *>( &rhs )
178108 Возвращает *this
```

<a id="sym-1977521"></a>

## VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator VkSharedPresentSurfaceCapabilitiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178111 · function

```
VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator VkSharedPresentSurfaceCapabilitiesKHR const&() const
```

Границы Ctags · строки 178111–178114

```
178113 Возвращает *reinterpret_cast<const VkSharedPresentSurfaceCapabilitiesKHR *>( this )
```

<a id="sym-1977522"></a>

## VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator VkSharedPresentSurfaceCapabilitiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178116 · function

```
VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator VkSharedPresentSurfaceCapabilitiesKHR&()
```

Границы Ctags · строки 178116–178119

```
178118 Возвращает *reinterpret_cast<VkSharedPresentSurfaceCapabilitiesKHR *>( this )
```

<a id="sym-1977523"></a>

## VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator VkSharedPresentSurfaceCapabilitiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178121 · function

```
VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator VkSharedPresentSurfaceCapabilitiesKHR const*() const
```

Границы Ctags · строки 178121–178124

```
178123 Возвращает reinterpret_cast<const VkSharedPresentSurfaceCapabilitiesKHR *>( this )
```

<a id="sym-1977524"></a>

## VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator VkSharedPresentSurfaceCapabilitiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178126 · function

```
VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator VkSharedPresentSurfaceCapabilitiesKHR*()
```

Границы Ctags · строки 178126–178129

```
178128 Возвращает reinterpret_cast<VkSharedPresentSurfaceCapabilitiesKHR *>( this )
```

<a id="sym-1977525"></a>

## VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178132 · function

```
std::tuple<StructureType const &,void * const &,ImageUsageFlags const &> VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, sharedPresentSupportedUsageFlags . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 178132–178135

```
178134 Возвращает std::tie( sType, pNext, sharedPresentSupportedUsageFlags )
```

<a id="sym-1977526"></a>

## VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178139 · prototype

```
auto VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator <=>(SharedPresentSurfaceCapabilitiesKHR const &) const
```

Явное объявление · строки 178139–178139

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977527"></a>

## VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178141 · function

```
bool VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator ==(SharedPresentSurfaceCapabilitiesKHR const & rhs) const
```

AST · строки 178141–178148

```
178143 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
178144   Возвращает this->reflect() == rhs.reflect()
178145   Ветка препроцессора — # else
178146     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( sharedPresentSupportedUsageFlags == rhs.sharedPresentSupportedUsageFlags )
```

<a id="sym-1977528"></a>

## VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178150 · function

```
bool VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR::operator !=(SharedPresentSurfaceCapabilitiesKHR const & rhs) const
```

AST · строки 178150–178153

```
178152 Возвращает !operator==( rhs )
```

<a id="sym-1977529"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::SparseImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178183 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::SparseImageFormatProperties(ImageAspectFlags aspectMask_={},Extent3D imageGranularity_={},SparseImageFormatFlags flags_={} )
```

AST · строки 178183–178188

```
178184 Инициализирует — : aspectMask{ aspectMask_ } , imageGranularity{ imageGranularity_ } , flags{ flags_ }
178187 Пустое тело функции.
```

<a id="sym-1977530"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::SparseImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178190 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::SparseImageFormatProperties(SparseImageFormatProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977531"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::SparseImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178192 · function

```
VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::SparseImageFormatProperties(VkSparseImageFormatProperties const & rhs)
```

AST · строки 178192–178195

```
178193 Инициализирует — : SparseImageFormatProperties( *reinterpret_cast<SparseImageFormatProperties const *>( &rhs ) )
178194 Пустое тело функции.
```

<a id="sym-1977532"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178197 · prototype

```
SparseImageFormatProperties & VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator =(SparseImageFormatProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977533"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178200 · function

```
SparseImageFormatProperties & VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator =(VkSparseImageFormatProperties const & rhs)
```

Границы Ctags · строки 178200–178204

```
178202 Записывает в *this значение *reinterpret_cast<SparseImageFormatProperties const *>( &rhs )
178203 Возвращает *this
```

<a id="sym-1977534"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator VkSparseImageFormatProperties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178206 · function

```
VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator VkSparseImageFormatProperties const&() const
```

Границы Ctags · строки 178206–178209

```
178208 Возвращает *reinterpret_cast<const VkSparseImageFormatProperties *>( this )
```

<a id="sym-1977535"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator VkSparseImageFormatProperties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178211 · function

```
VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator VkSparseImageFormatProperties&()
```

Границы Ctags · строки 178211–178214

```
178213 Возвращает *reinterpret_cast<VkSparseImageFormatProperties *>( this )
```

<a id="sym-1977536"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator VkSparseImageFormatProperties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178216 · function

```
VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator VkSparseImageFormatProperties const*() const
```

Границы Ctags · строки 178216–178219

```
178218 Возвращает reinterpret_cast<const VkSparseImageFormatProperties *>( this )
```

<a id="sym-1977537"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator VkSparseImageFormatProperties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178221 · function

```
VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator VkSparseImageFormatProperties*()
```

Границы Ctags · строки 178221–178224

```
178223 Возвращает reinterpret_cast<VkSparseImageFormatProperties *>( this )
```

<a id="sym-1977538"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178227 · function

```
std::tuple<ImageAspectFlags const &,Extent3D const &,SparseImageFormatFlags const &> VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::reflect() const
```

Возвращает результат std::tie с аргументами  aspectMask, imageGranularity, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 178227–178230

```
178229 Возвращает std::tie( aspectMask, imageGranularity, flags )
```

<a id="sym-1977539"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178234 · prototype

```
auto VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator <=>(SparseImageFormatProperties const &) const
```

Явное объявление · строки 178234–178234

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977540"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178236 · function

```
bool VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator ==(SparseImageFormatProperties const & rhs) const
```

AST · строки 178236–178243

```
178238 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
178239   Возвращает this->reflect() == rhs.reflect()
178240   Ветка препроцессора — # else
178241     Возвращает ( aspectMask == rhs.aspectMask ) && ( imageGranularity == rhs.imageGranularity ) && ( flags == rhs.flags )
```

<a id="sym-1977541"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178245 · function

```
bool VULKAN_HPP_NAMESPACE::SparseImageFormatProperties::operator !=(SparseImageFormatProperties const & rhs) const
```

AST · строки 178245–178248

```
178247 Возвращает !operator==( rhs )
```

<a id="sym-1977542"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::SparseImageFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178274 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::SparseImageFormatProperties2(SparseImageFormatProperties properties_={},void * pNext_=nullptr)
```

Границы Ctags · строки 178274–178278

```
178277 Пустое тело функции.
```

<a id="sym-1977543"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::SparseImageFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178280 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::SparseImageFormatProperties2(SparseImageFormatProperties2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977544"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::SparseImageFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178282 · function

```
VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::SparseImageFormatProperties2(VkSparseImageFormatProperties2 const & rhs)
```

AST · строки 178282–178285

```
178283 Инициализирует — : SparseImageFormatProperties2( *reinterpret_cast<SparseImageFormatProperties2 const *>( &rhs ) )
178284 Пустое тело функции.
```

<a id="sym-1977545"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178287 · prototype

```
SparseImageFormatProperties2 & VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator =(SparseImageFormatProperties2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977546"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178290 · function

```
SparseImageFormatProperties2 & VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator =(VkSparseImageFormatProperties2 const & rhs)
```

Границы Ctags · строки 178290–178294

```
178292 Записывает в *this значение *reinterpret_cast<SparseImageFormatProperties2 const *>( &rhs )
178293 Возвращает *this
```

<a id="sym-1977547"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator VkSparseImageFormatProperties2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178296 · function

```
VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator VkSparseImageFormatProperties2 const&() const
```

Границы Ctags · строки 178296–178299

```
178298 Возвращает *reinterpret_cast<const VkSparseImageFormatProperties2 *>( this )
```

<a id="sym-1977548"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator VkSparseImageFormatProperties2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178301 · function

```
VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator VkSparseImageFormatProperties2&()
```

Границы Ctags · строки 178301–178304

```
178303 Возвращает *reinterpret_cast<VkSparseImageFormatProperties2 *>( this )
```

<a id="sym-1977549"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator VkSparseImageFormatProperties2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178306 · function

```
VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator VkSparseImageFormatProperties2 const*() const
```

Границы Ctags · строки 178306–178309

```
178308 Возвращает reinterpret_cast<const VkSparseImageFormatProperties2 *>( this )
```

<a id="sym-1977550"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator VkSparseImageFormatProperties2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178311 · function

```
VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator VkSparseImageFormatProperties2*()
```

Границы Ctags · строки 178311–178314

```
178313 Возвращает reinterpret_cast<VkSparseImageFormatProperties2 *>( this )
```

<a id="sym-1977551"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178317 · function

```
std::tuple<StructureType const &,void * const &,SparseImageFormatProperties const &> VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, properties . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 178317–178320

```
178319 Возвращает std::tie( sType, pNext, properties )
```

<a id="sym-1977552"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178324 · prototype

```
auto VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator <=>(SparseImageFormatProperties2 const &) const
```

Явное объявление · строки 178324–178324

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977553"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178326 · function

```
bool VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator ==(SparseImageFormatProperties2 const & rhs) const
```

AST · строки 178326–178333

```
178328 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
178329   Возвращает this->reflect() == rhs.reflect()
178330   Ветка препроцессора — # else
178331     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( properties == rhs.properties )
```

<a id="sym-1977554"></a>

## VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178335 · function

```
bool VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2::operator !=(SparseImageFormatProperties2 const & rhs) const
```

AST · строки 178335–178338

```
178337 Возвращает !operator==( rhs )
```

<a id="sym-1977555"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::SparseImageMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178370 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::SparseImageMemoryRequirements(SparseImageFormatProperties formatProperties_={},uint32_t imageMipTailFirstLod_={},DeviceSize imageMipTailSize_={},DeviceSize imageMipTailOffset_={},DeviceSize imageMipTailStride_={} )
```

Границы Ctags · строки 178370–178381

```
178380 Пустое тело функции.
```

<a id="sym-1977556"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::SparseImageMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178383 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::SparseImageMemoryRequirements(SparseImageMemoryRequirements const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977557"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::SparseImageMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178385 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::SparseImageMemoryRequirements(VkSparseImageMemoryRequirements const & rhs)
```

AST · строки 178385–178388

```
178386 Инициализирует — : SparseImageMemoryRequirements( *reinterpret_cast<SparseImageMemoryRequirements const *>( &rhs ) )
178387 Пустое тело функции.
```

<a id="sym-1977558"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178390 · prototype

```
SparseImageMemoryRequirements & VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator =(SparseImageMemoryRequirements const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977559"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178393 · function

```
SparseImageMemoryRequirements & VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator =(VkSparseImageMemoryRequirements const & rhs)
```

Границы Ctags · строки 178393–178397

```
178395 Записывает в *this значение *reinterpret_cast<SparseImageMemoryRequirements const *>( &rhs )
178396 Возвращает *this
```

<a id="sym-1977560"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator VkSparseImageMemoryRequirements const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178399 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator VkSparseImageMemoryRequirements const&() const
```

Границы Ctags · строки 178399–178402

```
178401 Возвращает *reinterpret_cast<const VkSparseImageMemoryRequirements *>( this )
```

<a id="sym-1977561"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator VkSparseImageMemoryRequirements&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178404 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator VkSparseImageMemoryRequirements&()
```

Границы Ctags · строки 178404–178407

```
178406 Возвращает *reinterpret_cast<VkSparseImageMemoryRequirements *>( this )
```

<a id="sym-1977562"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator VkSparseImageMemoryRequirements const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178409 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator VkSparseImageMemoryRequirements const*() const
```

Границы Ctags · строки 178409–178412

```
178411 Возвращает reinterpret_cast<const VkSparseImageMemoryRequirements *>( this )
```

<a id="sym-1977563"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator VkSparseImageMemoryRequirements*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178414 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator VkSparseImageMemoryRequirements*()
```

Границы Ctags · строки 178414–178417

```
178416 Возвращает reinterpret_cast<VkSparseImageMemoryRequirements *>( this )
```

<a id="sym-1977564"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178421 · function

```
std::tuple<SparseImageFormatProperties const &,uint32_t const &,DeviceSize const &,DeviceSize const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::reflect() const
```

Возвращает результат std::tie с аргументами  formatProperties, imageMipTailFirstLod, imageMipTailSize, imageMipTailOffset, imageMipTailStride . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178421–178424

```
178423 Возвращает std::tie( formatProperties, imageMipTailFirstLod, imageMipTailSize, imageMipTailOffset, imageMipTailStride )
```

<a id="sym-1977565"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178428 · prototype

```
auto VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator <=>(SparseImageMemoryRequirements const &) const
```

Явное объявление · строки 178428–178428

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977566"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178430 · function

```
bool VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator ==(SparseImageMemoryRequirements const & rhs) const
```

AST · строки 178430–178439

```
178432 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
178433   Возвращает this->reflect() == rhs.reflect()
178434   Ветка препроцессора — # else
178435     Возвращает ( formatProperties == rhs.formatProperties ) && ( imageMipTailFirstLod == rhs.imageMipTailFirstLod ) && ( imageMipTailSize == rhs.imageMipTailSize ) && ( imageMipTailOffset == rhs.imageMipTailOffset ) && ( imageMipTailStride == rhs.imageMipTailStride )
```

<a id="sym-1977567"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178441 · function

```
bool VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements::operator !=(SparseImageMemoryRequirements const & rhs) const
```

AST · строки 178441–178444

```
178443 Возвращает !operator==( rhs )
```

<a id="sym-1977568"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::SparseImageMemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178473 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::SparseImageMemoryRequirements2(SparseImageMemoryRequirements memoryRequirements_={},void * pNext_=nullptr)
```

Границы Ctags · строки 178473–178477

```
178476 Пустое тело функции.
```

<a id="sym-1977569"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::SparseImageMemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178479 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::SparseImageMemoryRequirements2(SparseImageMemoryRequirements2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977570"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::SparseImageMemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178481 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::SparseImageMemoryRequirements2(VkSparseImageMemoryRequirements2 const & rhs)
```

AST · строки 178481–178484

```
178482 Инициализирует — : SparseImageMemoryRequirements2( *reinterpret_cast<SparseImageMemoryRequirements2 const *>( &rhs ) )
178483 Пустое тело функции.
```

<a id="sym-1977571"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178486 · prototype

```
SparseImageMemoryRequirements2 & VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator =(SparseImageMemoryRequirements2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977572"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178489 · function

```
SparseImageMemoryRequirements2 & VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator =(VkSparseImageMemoryRequirements2 const & rhs)
```

Границы Ctags · строки 178489–178493

```
178491 Записывает в *this значение *reinterpret_cast<SparseImageMemoryRequirements2 const *>( &rhs )
178492 Возвращает *this
```

<a id="sym-1977573"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator VkSparseImageMemoryRequirements2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178495 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator VkSparseImageMemoryRequirements2 const&() const
```

Границы Ctags · строки 178495–178498

```
178497 Возвращает *reinterpret_cast<const VkSparseImageMemoryRequirements2 *>( this )
```

<a id="sym-1977574"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator VkSparseImageMemoryRequirements2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178500 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator VkSparseImageMemoryRequirements2&()
```

Границы Ctags · строки 178500–178503

```
178502 Возвращает *reinterpret_cast<VkSparseImageMemoryRequirements2 *>( this )
```

<a id="sym-1977575"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator VkSparseImageMemoryRequirements2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178505 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator VkSparseImageMemoryRequirements2 const*() const
```

Границы Ctags · строки 178505–178508

```
178507 Возвращает reinterpret_cast<const VkSparseImageMemoryRequirements2 *>( this )
```

<a id="sym-1977576"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator VkSparseImageMemoryRequirements2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178510 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator VkSparseImageMemoryRequirements2*()
```

Границы Ctags · строки 178510–178513

```
178512 Возвращает reinterpret_cast<VkSparseImageMemoryRequirements2 *>( this )
```

<a id="sym-1977577"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178516 · function

```
std::tuple<StructureType const &,void * const &,SparseImageMemoryRequirements const &> VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memoryRequirements . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 178516–178519

```
178518 Возвращает std::tie( sType, pNext, memoryRequirements )
```

<a id="sym-1977578"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178523 · prototype

```
auto VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator <=>(SparseImageMemoryRequirements2 const &) const
```

Явное объявление · строки 178523–178523

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977579"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178525 · function

```
bool VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator ==(SparseImageMemoryRequirements2 const & rhs) const
```

AST · строки 178525–178532

```
178527 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
178528   Возвращает this->reflect() == rhs.reflect()
178529   Ветка препроцессора — # else
178530     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memoryRequirements == rhs.memoryRequirements )
```

<a id="sym-1977580"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178534 · function

```
bool VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2::operator !=(SparseImageMemoryRequirements2 const & rhs) const
```

AST · строки 178534–178537

```
178536 Возвращает !operator==( rhs )
```

<a id="sym-1977581"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::StreamDescriptorSurfaceCreateInfoGGP

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178573 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::StreamDescriptorSurfaceCreateInfoGGP(StreamDescriptorSurfaceCreateFlagsGGP flags_={},GgpStreamDescriptor streamDescriptor_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 178573–178580

```
178579 Пустое тело функции.
```

<a id="sym-1977582"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::StreamDescriptorSurfaceCreateInfoGGP

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178582 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::StreamDescriptorSurfaceCreateInfoGGP(StreamDescriptorSurfaceCreateInfoGGP const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977583"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::StreamDescriptorSurfaceCreateInfoGGP

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178584 · function

```
VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::StreamDescriptorSurfaceCreateInfoGGP(VkStreamDescriptorSurfaceCreateInfoGGP const & rhs)
```

AST · строки 178584–178587

```
178585 Инициализирует — : StreamDescriptorSurfaceCreateInfoGGP( *reinterpret_cast<StreamDescriptorSurfaceCreateInfoGGP const *>( &rhs ) )
178586 Пустое тело функции.
```

<a id="sym-1977584"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178589 · prototype

```
StreamDescriptorSurfaceCreateInfoGGP & VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator =(StreamDescriptorSurfaceCreateInfoGGP const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977585"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178592 · function

```
StreamDescriptorSurfaceCreateInfoGGP & VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator =(VkStreamDescriptorSurfaceCreateInfoGGP const & rhs)
```

Границы Ctags · строки 178592–178596

```
178594 Записывает в *this значение *reinterpret_cast<StreamDescriptorSurfaceCreateInfoGGP const *>( &rhs )
178595 Возвращает *this
```

<a id="sym-1977586"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178599 · function

```
VULKAN_HPP_CONSTEXPR_14 StreamDescriptorSurfaceCreateInfoGGP & VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::setPNext(const void * pNext_)
```

Границы Ctags · строки 178599–178603

```
178601 Записывает в pNext значение pNext_
178602 Возвращает *this
```

<a id="sym-1977587"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178605 · function

```
VULKAN_HPP_CONSTEXPR_14 StreamDescriptorSurfaceCreateInfoGGP && VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::setPNext(const void * pNext_)
```

Границы Ctags · строки 178605–178609

```
178607 Записывает в pNext значение pNext_
178608 Возвращает std::move( *this )
```

<a id="sym-1977588"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178611 · function

```
VULKAN_HPP_CONSTEXPR_14 StreamDescriptorSurfaceCreateInfoGGP & VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::setFlags(StreamDescriptorSurfaceCreateFlagsGGP flags_)
```

Границы Ctags · строки 178611–178615

```
178613 Записывает в flags значение flags_
178614 Возвращает *this
```

<a id="sym-1977589"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178617 · function

```
VULKAN_HPP_CONSTEXPR_14 StreamDescriptorSurfaceCreateInfoGGP && VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::setFlags(StreamDescriptorSurfaceCreateFlagsGGP flags_)
```

Границы Ctags · строки 178617–178621

```
178619 Записывает в flags значение flags_
178620 Возвращает std::move( *this )
```

<a id="sym-1977590"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::setStreamDescriptor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178623 · function

```
VULKAN_HPP_CONSTEXPR_14 StreamDescriptorSurfaceCreateInfoGGP & VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::setStreamDescriptor(GgpStreamDescriptor streamDescriptor_)
```

Границы Ctags · строки 178623–178627

```
178625 Записывает в streamDescriptor значение streamDescriptor_
178626 Возвращает *this
```

<a id="sym-1977591"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::setStreamDescriptor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178629 · function

```
VULKAN_HPP_CONSTEXPR_14 StreamDescriptorSurfaceCreateInfoGGP && VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::setStreamDescriptor(GgpStreamDescriptor streamDescriptor_)
```

Границы Ctags · строки 178629–178633

```
178631 Записывает в streamDescriptor значение streamDescriptor_
178632 Возвращает std::move( *this )
```

<a id="sym-1977592"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator VkStreamDescriptorSurfaceCreateInfoGGP const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178636 · function

```
VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator VkStreamDescriptorSurfaceCreateInfoGGP const&() const
```

Границы Ctags · строки 178636–178639

```
178638 Возвращает *reinterpret_cast<const VkStreamDescriptorSurfaceCreateInfoGGP *>( this )
```

<a id="sym-1977593"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator VkStreamDescriptorSurfaceCreateInfoGGP&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178641 · function

```
VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator VkStreamDescriptorSurfaceCreateInfoGGP&()
```

Границы Ctags · строки 178641–178644

```
178643 Возвращает *reinterpret_cast<VkStreamDescriptorSurfaceCreateInfoGGP *>( this )
```

<a id="sym-1977594"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator VkStreamDescriptorSurfaceCreateInfoGGP const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178646 · function

```
VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator VkStreamDescriptorSurfaceCreateInfoGGP const*() const
```

Границы Ctags · строки 178646–178649

```
178648 Возвращает reinterpret_cast<const VkStreamDescriptorSurfaceCreateInfoGGP *>( this )
```

<a id="sym-1977595"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator VkStreamDescriptorSurfaceCreateInfoGGP*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178651 · function

```
VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator VkStreamDescriptorSurfaceCreateInfoGGP*()
```

Границы Ctags · строки 178651–178654

```
178653 Возвращает reinterpret_cast<VkStreamDescriptorSurfaceCreateInfoGGP *>( this )
```

<a id="sym-1977596"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178658 · function

```
std::tuple<StructureType const &,const void * const &,StreamDescriptorSurfaceCreateFlagsGGP const &,GgpStreamDescriptor const &> VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, streamDescriptor . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178658–178661

```
178660 Возвращает std::tie( sType, pNext, flags, streamDescriptor )
```

<a id="sym-1977597"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178665 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator <=>(StreamDescriptorSurfaceCreateInfoGGP const & rhs) const
```

AST · строки 178665–178677

```
178667 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
178668   Возвращает cmp
178669 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
178670   Возвращает cmp
178671 Если ( auto cmp = flags <=> rhs.flags; cmp != 0 )
178672   Возвращает cmp
178673 Если ( auto cmp = memcmp( &streamDescriptor, &rhs.streamDescriptor, sizeof( GgpStreamDescriptor ) ); cmp != 0 )
178674   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
178676 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1977598"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178680 · function

```
bool VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator ==(StreamDescriptorSurfaceCreateInfoGGP const & rhs) const
```

AST · строки 178680–178684

```
178682 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( memcmp( &streamDescriptor, &rhs.streamDescriptor, sizeof( GgpStreamDescriptor ) ) == 0 )
```

<a id="sym-1977599"></a>

## VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178686 · function

```
bool VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP::operator !=(StreamDescriptorSurfaceCreateInfoGGP const & rhs) const
```

AST · строки 178686–178689

```
178688 Возвращает !operator==( rhs )
```

<a id="sym-1977600"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::SubmitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178722 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubmitInfo::SubmitInfo(uint32_t waitSemaphoreCount_={},const Semaphore * pWaitSemaphores_={},const PipelineStageFlags * pWaitDstStageMask_={},uint32_t commandBufferCount_={},const CommandBuffer * pCommandBuffers_={},uint32_t signalSemaphoreCount_={},const Semaphore * pSignalSemaphores_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 178722–178739

```
178738 Пустое тело функции.
```

<a id="sym-1977601"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::SubmitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178741 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubmitInfo::SubmitInfo(SubmitInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977602"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::SubmitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178743 · function

```
VULKAN_HPP_NAMESPACE::SubmitInfo::SubmitInfo(VkSubmitInfo const & rhs)
```

AST · строки 178743–178743

```
178743 Инициализирует — : SubmitInfo( *reinterpret_cast<SubmitInfo const *>( &rhs ) )
178743 Пустое тело функции.
```

<a id="sym-1977603"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::SubmitInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178746 · function

```
VULKAN_HPP_NAMESPACE::SubmitInfo::SubmitInfo(ArrayProxyNoTemporaries<const Semaphore> const & waitSemaphores_,ArrayProxyNoTemporaries<const PipelineStageFlags> const & waitDstStageMask_={},ArrayProxyNoTemporaries<const CommandBuffer> const & commandBuffers_={},ArrayProxyNoTemporaries<const Semaphore> const & signalSemaphores_={},const void * pNext_=nullptr)
```

AST · строки 178746–178768

```
178751 Инициализирует — : pNext( pNext_ ) , waitSemaphoreCount( static_cast<uint32_t>( waitSemaphores_.size() ) ) , pWaitSemaphores( waitSemaphores_.data() ) , pWaitDstStageMask( waitDstStageMask_.data() ) , commandBufferCount( static_cast<uint32_t>( commandBuffers_.size() ) ) , pCommandBuffers( commandBuffers_.data() ) , signalSemaphoreCount( static_cast<uint32_t>( signalSemaphores_.size() ) ) , pSignalSemaphores( signalSemaphores_.data() )
178760 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
178761   Вызывает VULKAN_HPP_ASSERT( waitSemaphores_.size() == waitDstStageMask_.size() )
178762   Ветка препроцессора — # else
178763     Если ( waitSemaphores_.size() != waitDstStageMask_.size() )
178765       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::SubmitInfo::SubmitInfo: waitSemaphores_.size() != waitDstStageMask_.size()" );
```

<a id="sym-1977604"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178771 · prototype

```
SubmitInfo & VULKAN_HPP_NAMESPACE::SubmitInfo::operator =(SubmitInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977605"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178774 · function

```
SubmitInfo & VULKAN_HPP_NAMESPACE::SubmitInfo::operator =(VkSubmitInfo const & rhs)
```

Границы Ctags · строки 178774–178778

```
178776 Записывает в *this значение *reinterpret_cast<SubmitInfo const *>( &rhs )
178777 Возвращает *this
```

<a id="sym-1977606"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178781 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo & VULKAN_HPP_NAMESPACE::SubmitInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 178781–178785

```
178783 Записывает в pNext значение pNext_
178784 Возвращает *this
```

<a id="sym-1977607"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178787 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo && VULKAN_HPP_NAMESPACE::SubmitInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 178787–178791

```
178789 Записывает в pNext значение pNext_
178790 Возвращает std::move( *this )
```

<a id="sym-1977608"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setWaitSemaphoreCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178793 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo & VULKAN_HPP_NAMESPACE::SubmitInfo::setWaitSemaphoreCount(uint32_t waitSemaphoreCount_)
```

Границы Ctags · строки 178793–178797

```
178795 Записывает в waitSemaphoreCount значение waitSemaphoreCount_
178796 Возвращает *this
```

<a id="sym-1977609"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setWaitSemaphoreCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178799 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo && VULKAN_HPP_NAMESPACE::SubmitInfo::setWaitSemaphoreCount(uint32_t waitSemaphoreCount_)
```

Границы Ctags · строки 178799–178803

```
178801 Записывает в waitSemaphoreCount значение waitSemaphoreCount_
178802 Возвращает std::move( *this )
```

<a id="sym-1977610"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setPWaitSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178805 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo & VULKAN_HPP_NAMESPACE::SubmitInfo::setPWaitSemaphores(const Semaphore * pWaitSemaphores_)
```

Границы Ctags · строки 178805–178809

```
178807 Записывает в pWaitSemaphores значение pWaitSemaphores_
178808 Возвращает *this
```

<a id="sym-1977611"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setPWaitSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178811 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo && VULKAN_HPP_NAMESPACE::SubmitInfo::setPWaitSemaphores(const Semaphore * pWaitSemaphores_)
```

Границы Ctags · строки 178811–178815

```
178813 Записывает в pWaitSemaphores значение pWaitSemaphores_
178814 Возвращает std::move( *this )
```

<a id="sym-1977612"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setWaitSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178818 · function

```
SubmitInfo & VULKAN_HPP_NAMESPACE::SubmitInfo::setWaitSemaphores(ArrayProxyNoTemporaries<const Semaphore> const & waitSemaphores_)
```

Границы Ctags · строки 178818–178823

```
178820 Записывает в waitSemaphoreCount значение static_cast<uint32_t>( waitSemaphores_.size() )
178821 Записывает в pWaitSemaphores значение waitSemaphores_.data()
178822 Возвращает *this
```

<a id="sym-1977613"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setPWaitDstStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178826 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo & VULKAN_HPP_NAMESPACE::SubmitInfo::setPWaitDstStageMask(const PipelineStageFlags * pWaitDstStageMask_)
```

Границы Ctags · строки 178826–178830

```
178828 Записывает в pWaitDstStageMask значение pWaitDstStageMask_
178829 Возвращает *this
```

<a id="sym-1977614"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setPWaitDstStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178832 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo && VULKAN_HPP_NAMESPACE::SubmitInfo::setPWaitDstStageMask(const PipelineStageFlags * pWaitDstStageMask_)
```

Границы Ctags · строки 178832–178836

```
178834 Записывает в pWaitDstStageMask значение pWaitDstStageMask_
178835 Возвращает std::move( *this )
```

<a id="sym-1977615"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setWaitDstStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178839 · function

```
SubmitInfo & VULKAN_HPP_NAMESPACE::SubmitInfo::setWaitDstStageMask(ArrayProxyNoTemporaries<const PipelineStageFlags> const & waitDstStageMask_)
```

Границы Ctags · строки 178839–178844

```
178841 Записывает в waitSemaphoreCount значение static_cast<uint32_t>( waitDstStageMask_.size() )
178842 Записывает в pWaitDstStageMask значение waitDstStageMask_.data()
178843 Возвращает *this
```

<a id="sym-1977616"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setCommandBufferCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178847 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo & VULKAN_HPP_NAMESPACE::SubmitInfo::setCommandBufferCount(uint32_t commandBufferCount_)
```

Границы Ctags · строки 178847–178851

```
178849 Записывает в commandBufferCount значение commandBufferCount_
178850 Возвращает *this
```

<a id="sym-1977617"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setCommandBufferCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178853 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo && VULKAN_HPP_NAMESPACE::SubmitInfo::setCommandBufferCount(uint32_t commandBufferCount_)
```

Границы Ctags · строки 178853–178857

```
178855 Записывает в commandBufferCount значение commandBufferCount_
178856 Возвращает std::move( *this )
```

<a id="sym-1977618"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setPCommandBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178859 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo & VULKAN_HPP_NAMESPACE::SubmitInfo::setPCommandBuffers(const CommandBuffer * pCommandBuffers_)
```

Границы Ctags · строки 178859–178863

```
178861 Записывает в pCommandBuffers значение pCommandBuffers_
178862 Возвращает *this
```

<a id="sym-1977619"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setPCommandBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178865 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo && VULKAN_HPP_NAMESPACE::SubmitInfo::setPCommandBuffers(const CommandBuffer * pCommandBuffers_)
```

Границы Ctags · строки 178865–178869

```
178867 Записывает в pCommandBuffers значение pCommandBuffers_
178868 Возвращает std::move( *this )
```

<a id="sym-1977620"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setCommandBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178872 · function

```
SubmitInfo & VULKAN_HPP_NAMESPACE::SubmitInfo::setCommandBuffers(ArrayProxyNoTemporaries<const CommandBuffer> const & commandBuffers_)
```

Границы Ctags · строки 178872–178877

```
178874 Записывает в commandBufferCount значение static_cast<uint32_t>( commandBuffers_.size() )
178875 Записывает в pCommandBuffers значение commandBuffers_.data()
178876 Возвращает *this
```

<a id="sym-1977621"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setSignalSemaphoreCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178880 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo & VULKAN_HPP_NAMESPACE::SubmitInfo::setSignalSemaphoreCount(uint32_t signalSemaphoreCount_)
```

Границы Ctags · строки 178880–178884

```
178882 Записывает в signalSemaphoreCount значение signalSemaphoreCount_
178883 Возвращает *this
```

<a id="sym-1977622"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setSignalSemaphoreCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178886 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo && VULKAN_HPP_NAMESPACE::SubmitInfo::setSignalSemaphoreCount(uint32_t signalSemaphoreCount_)
```

Границы Ctags · строки 178886–178890

```
178888 Записывает в signalSemaphoreCount значение signalSemaphoreCount_
178889 Возвращает std::move( *this )
```

<a id="sym-1977623"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setPSignalSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178892 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo & VULKAN_HPP_NAMESPACE::SubmitInfo::setPSignalSemaphores(const Semaphore * pSignalSemaphores_)
```

Границы Ctags · строки 178892–178896

```
178894 Записывает в pSignalSemaphores значение pSignalSemaphores_
178895 Возвращает *this
```

<a id="sym-1977624"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setPSignalSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178898 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo && VULKAN_HPP_NAMESPACE::SubmitInfo::setPSignalSemaphores(const Semaphore * pSignalSemaphores_)
```

Границы Ctags · строки 178898–178902

```
178900 Записывает в pSignalSemaphores значение pSignalSemaphores_
178901 Возвращает std::move( *this )
```

<a id="sym-1977625"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::setSignalSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178905 · function

```
SubmitInfo & VULKAN_HPP_NAMESPACE::SubmitInfo::setSignalSemaphores(ArrayProxyNoTemporaries<const Semaphore> const & signalSemaphores_)
```

Границы Ctags · строки 178905–178910

```
178907 Записывает в signalSemaphoreCount значение static_cast<uint32_t>( signalSemaphores_.size() )
178908 Записывает в pSignalSemaphores значение signalSemaphores_.data()
178909 Возвращает *this
```

<a id="sym-1977626"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::operator VkSubmitInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178914 · function

```
VULKAN_HPP_NAMESPACE::SubmitInfo::operator VkSubmitInfo const&() const
```

Границы Ctags · строки 178914–178917

```
178916 Возвращает *reinterpret_cast<const VkSubmitInfo *>( this )
```

<a id="sym-1977627"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::operator VkSubmitInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178919 · function

```
VULKAN_HPP_NAMESPACE::SubmitInfo::operator VkSubmitInfo&()
```

Границы Ctags · строки 178919–178922

```
178921 Возвращает *reinterpret_cast<VkSubmitInfo *>( this )
```

<a id="sym-1977628"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::operator VkSubmitInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178924 · function

```
VULKAN_HPP_NAMESPACE::SubmitInfo::operator VkSubmitInfo const*() const
```

Границы Ctags · строки 178924–178927

```
178926 Возвращает reinterpret_cast<const VkSubmitInfo *>( this )
```

<a id="sym-1977629"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::operator VkSubmitInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178929 · function

```
VULKAN_HPP_NAMESPACE::SubmitInfo::operator VkSubmitInfo*()
```

Границы Ctags · строки 178929–178932

```
178931 Возвращает reinterpret_cast<VkSubmitInfo *>( this )
```

<a id="sym-1977630"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178944 · function

```
VULKAN_HPP_NAMESPACE::SubmitInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, waitSemaphoreCount, pWaitSemaphores, pWaitDstStageMask, commandBufferCount, pCommandBuffers, signalSemaphoreCount, pSignalSemaphores . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178944–178948

```
178946 Возвращает std::tie( sType, pNext, waitSemaphoreCount, pWaitSemaphores, pWaitDstStageMask, commandBufferCount, pCommandBuffers, signalSemaphoreCount, pSignalSemaphores )
```

<a id="sym-1977631"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178952 · prototype

```
auto VULKAN_HPP_NAMESPACE::SubmitInfo::operator <=>(SubmitInfo const &) const
```

Явное объявление · строки 178952–178952

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977632"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178954 · function

```
bool VULKAN_HPP_NAMESPACE::SubmitInfo::operator ==(SubmitInfo const & rhs) const
```

AST · строки 178954–178964

```
178956 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
178957   Возвращает this->reflect() == rhs.reflect()
178958   Ветка препроцессора — # else
178959     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( waitSemaphoreCount == rhs.waitSemaphoreCount ) && ( pWaitSemaphores == rhs.pWaitSemaphores ) && ( pWaitDstStageMask == rhs.pWaitDstStageMask ) && ( commandBufferCount == rhs.commandBufferCount ) && ( pCommandBuffers == rhs.pCommandBuffers ) && ( signalSemaphoreCount == rhs.signalSemaphoreCount ) && ( pSignalSemaphores == rhs.pSignalSemaphores )
```

<a id="sym-1977633"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 178966 · function

```
bool VULKAN_HPP_NAMESPACE::SubmitInfo::operator !=(SubmitInfo const & rhs) const
```

AST · строки 178966–178969

```
178968 Возвращает !operator==( rhs )
```

<a id="sym-1977634"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::SubmitInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179007 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubmitInfo2::SubmitInfo2(SubmitFlags flags_={},uint32_t waitSemaphoreInfoCount_={},const SemaphoreSubmitInfo * pWaitSemaphoreInfos_={},uint32_t commandBufferInfoCount_={},const CommandBufferSubmitInfo * pCommandBufferInfos_={},uint32_t signalSemaphoreInfoCount_={},const SemaphoreSubmitInfo * pSignalSemaphoreInfos_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 179007–179024

```
179023 Пустое тело функции.
```

<a id="sym-1977635"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::SubmitInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179026 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubmitInfo2::SubmitInfo2(SubmitInfo2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977636"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::SubmitInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179028 · function

```
VULKAN_HPP_NAMESPACE::SubmitInfo2::SubmitInfo2(VkSubmitInfo2 const & rhs)
```

AST · строки 179028–179028

```
179028 Инициализирует — : SubmitInfo2( *reinterpret_cast<SubmitInfo2 const *>( &rhs ) )
179028 Пустое тело функции.
```

<a id="sym-1977637"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::SubmitInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179031 · function

```
VULKAN_HPP_NAMESPACE::SubmitInfo2::SubmitInfo2(SubmitFlags flags_,ArrayProxyNoTemporaries<const SemaphoreSubmitInfo> const & waitSemaphoreInfos_,ArrayProxyNoTemporaries<const CommandBufferSubmitInfo> const & commandBufferInfos_={},ArrayProxyNoTemporaries<const SemaphoreSubmitInfo> const & signalSemaphoreInfos_={},const void * pNext_=nullptr)
```

AST · строки 179031–179045

```
179036 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , waitSemaphoreInfoCount( static_cast<uint32_t>( waitSemaphoreInfos_.size() ) ) , pWaitSemaphoreInfos( waitSemaphoreInfos_.data() ) , commandBufferInfoCount( static_cast<uint32_t>( commandBufferInfos_.size() ) ) , pCommandBufferInfos( commandBufferInfos_.data() ) , signalSemaphoreInfoCount( static_cast<uint32_t>( signalSemaphoreInfos_.size() ) ) , pSignalSemaphoreInfos( signalSemaphoreInfos_.data() )
179044 Пустое тело функции.
```

<a id="sym-1977638"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179048 · prototype

```
SubmitInfo2 & VULKAN_HPP_NAMESPACE::SubmitInfo2::operator =(SubmitInfo2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977639"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179051 · function

```
SubmitInfo2 & VULKAN_HPP_NAMESPACE::SubmitInfo2::operator =(VkSubmitInfo2 const & rhs)
```

Границы Ctags · строки 179051–179055

```
179053 Записывает в *this значение *reinterpret_cast<SubmitInfo2 const *>( &rhs )
179054 Возвращает *this
```

<a id="sym-1977640"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179058 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo2 & VULKAN_HPP_NAMESPACE::SubmitInfo2::setPNext(const void * pNext_)
```

Границы Ctags · строки 179058–179062

```
179060 Записывает в pNext значение pNext_
179061 Возвращает *this
```

<a id="sym-1977641"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179064 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo2 && VULKAN_HPP_NAMESPACE::SubmitInfo2::setPNext(const void * pNext_)
```

Границы Ctags · строки 179064–179068

```
179066 Записывает в pNext значение pNext_
179067 Возвращает std::move( *this )
```

<a id="sym-1977642"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179070 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo2 & VULKAN_HPP_NAMESPACE::SubmitInfo2::setFlags(SubmitFlags flags_)
```

Границы Ctags · строки 179070–179074

```
179072 Записывает в flags значение flags_
179073 Возвращает *this
```

<a id="sym-1977643"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179076 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo2 && VULKAN_HPP_NAMESPACE::SubmitInfo2::setFlags(SubmitFlags flags_)
```

Границы Ctags · строки 179076–179080

```
179078 Записывает в flags значение flags_
179079 Возвращает std::move( *this )
```

<a id="sym-1977644"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setWaitSemaphoreInfoCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179082 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo2 & VULKAN_HPP_NAMESPACE::SubmitInfo2::setWaitSemaphoreInfoCount(uint32_t waitSemaphoreInfoCount_)
```

Границы Ctags · строки 179082–179086

```
179084 Записывает в waitSemaphoreInfoCount значение waitSemaphoreInfoCount_
179085 Возвращает *this
```

<a id="sym-1977645"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setWaitSemaphoreInfoCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179088 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo2 && VULKAN_HPP_NAMESPACE::SubmitInfo2::setWaitSemaphoreInfoCount(uint32_t waitSemaphoreInfoCount_)
```

Границы Ctags · строки 179088–179092

```
179090 Записывает в waitSemaphoreInfoCount значение waitSemaphoreInfoCount_
179091 Возвращает std::move( *this )
```

<a id="sym-1977646"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setPWaitSemaphoreInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179094 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo2 & VULKAN_HPP_NAMESPACE::SubmitInfo2::setPWaitSemaphoreInfos(const SemaphoreSubmitInfo * pWaitSemaphoreInfos_)
```

Границы Ctags · строки 179094–179098

```
179096 Записывает в pWaitSemaphoreInfos значение pWaitSemaphoreInfos_
179097 Возвращает *this
```

<a id="sym-1977647"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setPWaitSemaphoreInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179100 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo2 && VULKAN_HPP_NAMESPACE::SubmitInfo2::setPWaitSemaphoreInfos(const SemaphoreSubmitInfo * pWaitSemaphoreInfos_)
```

Границы Ctags · строки 179100–179104

```
179102 Записывает в pWaitSemaphoreInfos значение pWaitSemaphoreInfos_
179103 Возвращает std::move( *this )
```

<a id="sym-1977648"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setWaitSemaphoreInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179107 · function

```
SubmitInfo2 & VULKAN_HPP_NAMESPACE::SubmitInfo2::setWaitSemaphoreInfos(ArrayProxyNoTemporaries<const SemaphoreSubmitInfo> const & waitSemaphoreInfos_)
```

Границы Ctags · строки 179107–179112

```
179109 Записывает в waitSemaphoreInfoCount значение static_cast<uint32_t>( waitSemaphoreInfos_.size() )
179110 Записывает в pWaitSemaphoreInfos значение waitSemaphoreInfos_.data()
179111 Возвращает *this
```

<a id="sym-1977649"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setCommandBufferInfoCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179115 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo2 & VULKAN_HPP_NAMESPACE::SubmitInfo2::setCommandBufferInfoCount(uint32_t commandBufferInfoCount_)
```

Границы Ctags · строки 179115–179119

```
179117 Записывает в commandBufferInfoCount значение commandBufferInfoCount_
179118 Возвращает *this
```

<a id="sym-1977650"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setCommandBufferInfoCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179121 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo2 && VULKAN_HPP_NAMESPACE::SubmitInfo2::setCommandBufferInfoCount(uint32_t commandBufferInfoCount_)
```

Границы Ctags · строки 179121–179125

```
179123 Записывает в commandBufferInfoCount значение commandBufferInfoCount_
179124 Возвращает std::move( *this )
```

<a id="sym-1977651"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setPCommandBufferInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179127 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo2 & VULKAN_HPP_NAMESPACE::SubmitInfo2::setPCommandBufferInfos(const CommandBufferSubmitInfo * pCommandBufferInfos_)
```

Границы Ctags · строки 179127–179131

```
179129 Записывает в pCommandBufferInfos значение pCommandBufferInfos_
179130 Возвращает *this
```

<a id="sym-1977652"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setPCommandBufferInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179133 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo2 && VULKAN_HPP_NAMESPACE::SubmitInfo2::setPCommandBufferInfos(const CommandBufferSubmitInfo * pCommandBufferInfos_)
```

Границы Ctags · строки 179133–179137

```
179135 Записывает в pCommandBufferInfos значение pCommandBufferInfos_
179136 Возвращает std::move( *this )
```

<a id="sym-1977653"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setCommandBufferInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179140 · function

```
SubmitInfo2 & VULKAN_HPP_NAMESPACE::SubmitInfo2::setCommandBufferInfos(ArrayProxyNoTemporaries<const CommandBufferSubmitInfo> const & commandBufferInfos_)
```

Границы Ctags · строки 179140–179145

```
179142 Записывает в commandBufferInfoCount значение static_cast<uint32_t>( commandBufferInfos_.size() )
179143 Записывает в pCommandBufferInfos значение commandBufferInfos_.data()
179144 Возвращает *this
```

<a id="sym-1977654"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setSignalSemaphoreInfoCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179148 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo2 & VULKAN_HPP_NAMESPACE::SubmitInfo2::setSignalSemaphoreInfoCount(uint32_t signalSemaphoreInfoCount_)
```

Границы Ctags · строки 179148–179152

```
179150 Записывает в signalSemaphoreInfoCount значение signalSemaphoreInfoCount_
179151 Возвращает *this
```

<a id="sym-1977655"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setSignalSemaphoreInfoCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179154 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo2 && VULKAN_HPP_NAMESPACE::SubmitInfo2::setSignalSemaphoreInfoCount(uint32_t signalSemaphoreInfoCount_)
```

Границы Ctags · строки 179154–179158

```
179156 Записывает в signalSemaphoreInfoCount значение signalSemaphoreInfoCount_
179157 Возвращает std::move( *this )
```

<a id="sym-1977656"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setPSignalSemaphoreInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179160 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo2 & VULKAN_HPP_NAMESPACE::SubmitInfo2::setPSignalSemaphoreInfos(const SemaphoreSubmitInfo * pSignalSemaphoreInfos_)
```

Границы Ctags · строки 179160–179164

```
179162 Записывает в pSignalSemaphoreInfos значение pSignalSemaphoreInfos_
179163 Возвращает *this
```

<a id="sym-1977657"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setPSignalSemaphoreInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179166 · function

```
VULKAN_HPP_CONSTEXPR_14 SubmitInfo2 && VULKAN_HPP_NAMESPACE::SubmitInfo2::setPSignalSemaphoreInfos(const SemaphoreSubmitInfo * pSignalSemaphoreInfos_)
```

Границы Ctags · строки 179166–179170

```
179168 Записывает в pSignalSemaphoreInfos значение pSignalSemaphoreInfos_
179169 Возвращает std::move( *this )
```

<a id="sym-1977658"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::setSignalSemaphoreInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179173 · function

```
SubmitInfo2 & VULKAN_HPP_NAMESPACE::SubmitInfo2::setSignalSemaphoreInfos(ArrayProxyNoTemporaries<const SemaphoreSubmitInfo> const & signalSemaphoreInfos_)
```

Границы Ctags · строки 179173–179178

```
179175 Записывает в signalSemaphoreInfoCount значение static_cast<uint32_t>( signalSemaphoreInfos_.size() )
179176 Записывает в pSignalSemaphoreInfos значение signalSemaphoreInfos_.data()
179177 Возвращает *this
```

<a id="sym-1977659"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::operator VkSubmitInfo2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179182 · function

```
VULKAN_HPP_NAMESPACE::SubmitInfo2::operator VkSubmitInfo2 const&() const
```

Границы Ctags · строки 179182–179185

```
179184 Возвращает *reinterpret_cast<const VkSubmitInfo2 *>( this )
```

<a id="sym-1977660"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::operator VkSubmitInfo2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179187 · function

```
VULKAN_HPP_NAMESPACE::SubmitInfo2::operator VkSubmitInfo2&()
```

Границы Ctags · строки 179187–179190

```
179189 Возвращает *reinterpret_cast<VkSubmitInfo2 *>( this )
```

<a id="sym-1977661"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::operator VkSubmitInfo2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179192 · function

```
VULKAN_HPP_NAMESPACE::SubmitInfo2::operator VkSubmitInfo2 const*() const
```

Границы Ctags · строки 179192–179195

```
179194 Возвращает reinterpret_cast<const VkSubmitInfo2 *>( this )
```

<a id="sym-1977662"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::operator VkSubmitInfo2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179197 · function

```
VULKAN_HPP_NAMESPACE::SubmitInfo2::operator VkSubmitInfo2*()
```

Границы Ctags · строки 179197–179200

```
179199 Возвращает reinterpret_cast<VkSubmitInfo2 *>( this )
```

<a id="sym-1977663"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179212 · function

```
VULKAN_HPP_NAMESPACE::SubmitInfo2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, waitSemaphoreInfoCount, pWaitSemaphoreInfos, commandBufferInfoCount, pCommandBufferInfos, signalSemaphoreInfoCount, pSignalSemaphoreInfos . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179212–179223

```
179214 Возвращает std::tie( sType, pNext, flags, waitSemaphoreInfoCount, pWaitSemaphoreInfos, commandBufferInfoCount, pCommandBufferInfos, signalSemaphoreInfoCount, pSignalSemaphoreInfos )
```

<a id="sym-1977664"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179227 · prototype

```
auto VULKAN_HPP_NAMESPACE::SubmitInfo2::operator <=>(SubmitInfo2 const &) const
```

Явное объявление · строки 179227–179227

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977665"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179229 · function

```
bool VULKAN_HPP_NAMESPACE::SubmitInfo2::operator ==(SubmitInfo2 const & rhs) const
```

AST · строки 179229–179239

```
179231 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
179232   Возвращает this->reflect() == rhs.reflect()
179233   Ветка препроцессора — # else
179234     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( waitSemaphoreInfoCount == rhs.waitSemaphoreInfoCount ) && ( pWaitSemaphoreInfos == rhs.pWaitSemaphoreInfos ) && ( commandBufferInfoCount == rhs.commandBufferInfoCount ) && ( pCommandBufferInfos == rhs.pCommandBufferInfos ) && ( signalSemaphoreInfoCount == rhs.signalSemaphoreInfoCount ) && ( pSignalSemaphoreInfos == rhs.pSignalSemaphoreInfos )
```

<a id="sym-1977666"></a>

## VULKAN_HPP_NAMESPACE::SubmitInfo2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179241 · function

```
bool VULKAN_HPP_NAMESPACE::SubmitInfo2::operator !=(SubmitInfo2 const & rhs) const
```

AST · строки 179241–179244

```
179243 Возвращает !operator==( rhs )
```

<a id="sym-1977667"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::SubpassBeginInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179284 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassBeginInfo::SubpassBeginInfo(SubpassContents contents_=SubpassContents::eInline,const void * pNext_=nullptr)
```

Границы Ctags · строки 179284–179288

```
179287 Пустое тело функции.
```

<a id="sym-1977668"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::SubpassBeginInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179290 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassBeginInfo::SubpassBeginInfo(SubpassBeginInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977669"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::SubpassBeginInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179292 · function

```
VULKAN_HPP_NAMESPACE::SubpassBeginInfo::SubpassBeginInfo(VkSubpassBeginInfo const & rhs)
```

AST · строки 179292–179292

```
179292 Инициализирует — : SubpassBeginInfo( *reinterpret_cast<SubpassBeginInfo const *>( &rhs ) )
179292 Пустое тело функции.
```

<a id="sym-1977670"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179294 · prototype

```
SubpassBeginInfo & VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator =(SubpassBeginInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977671"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179297 · function

```
SubpassBeginInfo & VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator =(VkSubpassBeginInfo const & rhs)
```

Границы Ctags · строки 179297–179301

```
179299 Записывает в *this значение *reinterpret_cast<SubpassBeginInfo const *>( &rhs )
179300 Возвращает *this
```

<a id="sym-1977672"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179304 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassBeginInfo & VULKAN_HPP_NAMESPACE::SubpassBeginInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 179304–179308

```
179306 Записывает в pNext значение pNext_
179307 Возвращает *this
```

<a id="sym-1977673"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179310 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassBeginInfo && VULKAN_HPP_NAMESPACE::SubpassBeginInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 179310–179314

```
179312 Записывает в pNext значение pNext_
179313 Возвращает std::move( *this )
```

<a id="sym-1977674"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::setContents

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179316 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassBeginInfo & VULKAN_HPP_NAMESPACE::SubpassBeginInfo::setContents(SubpassContents contents_)
```

Границы Ctags · строки 179316–179320

```
179318 Записывает в contents значение contents_
179319 Возвращает *this
```

<a id="sym-1977675"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::setContents

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179322 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassBeginInfo && VULKAN_HPP_NAMESPACE::SubpassBeginInfo::setContents(SubpassContents contents_)
```

Границы Ctags · строки 179322–179326

```
179324 Записывает в contents значение contents_
179325 Возвращает std::move( *this )
```

<a id="sym-1977676"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator VkSubpassBeginInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179329 · function

```
VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator VkSubpassBeginInfo const&() const
```

Границы Ctags · строки 179329–179332

```
179331 Возвращает *reinterpret_cast<const VkSubpassBeginInfo *>( this )
```

<a id="sym-1977677"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator VkSubpassBeginInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179334 · function

```
VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator VkSubpassBeginInfo&()
```

Границы Ctags · строки 179334–179337

```
179336 Возвращает *reinterpret_cast<VkSubpassBeginInfo *>( this )
```

<a id="sym-1977678"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator VkSubpassBeginInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179339 · function

```
VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator VkSubpassBeginInfo const*() const
```

Границы Ctags · строки 179339–179342

```
179341 Возвращает reinterpret_cast<const VkSubpassBeginInfo *>( this )
```

<a id="sym-1977679"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator VkSubpassBeginInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179344 · function

```
VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator VkSubpassBeginInfo*()
```

Границы Ctags · строки 179344–179347

```
179346 Возвращает reinterpret_cast<VkSubpassBeginInfo *>( this )
```

<a id="sym-1977680"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179350 · function

```
std::tuple<StructureType const &,const void * const &,SubpassContents const &> VULKAN_HPP_NAMESPACE::SubpassBeginInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, contents . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 179350–179353

```
179352 Возвращает std::tie( sType, pNext, contents )
```

<a id="sym-1977681"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179357 · prototype

```
auto VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator <=>(SubpassBeginInfo const &) const
```

Явное объявление · строки 179357–179357

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977682"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179359 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator ==(SubpassBeginInfo const & rhs) const
```

AST · строки 179359–179366

```
179361 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
179362   Возвращает this->reflect() == rhs.reflect()
179363   Ветка препроцессора — # else
179364     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( contents == rhs.contents )
```

<a id="sym-1977683"></a>

## VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179368 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassBeginInfo::operator !=(SubpassBeginInfo const & rhs) const
```

AST · строки 179368–179371

```
179370 Возвращает !operator==( rhs )
```

<a id="sym-1977684"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::SubpassDescriptionDepthStencilResolve

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179406 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::SubpassDescriptionDepthStencilResolve(ResolveModeFlagBits depthResolveMode_=ResolveModeFlagBits::eNone,ResolveModeFlagBits stencilResolveMode_=ResolveModeFlagBits::eNone,const AttachmentReference2 * pDepthStencilResolveAttachment_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 179406–179415

```
179414 Пустое тело функции.
```

<a id="sym-1977685"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::SubpassDescriptionDepthStencilResolve

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179417 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::SubpassDescriptionDepthStencilResolve(SubpassDescriptionDepthStencilResolve const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977686"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::SubpassDescriptionDepthStencilResolve

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179419 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::SubpassDescriptionDepthStencilResolve(VkSubpassDescriptionDepthStencilResolve const & rhs)
```

AST · строки 179419–179422

```
179420 Инициализирует — : SubpassDescriptionDepthStencilResolve( *reinterpret_cast<SubpassDescriptionDepthStencilResolve const *>( &rhs ) )
179421 Пустое тело функции.
```

<a id="sym-1977687"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179424 · prototype

```
SubpassDescriptionDepthStencilResolve & VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator =(SubpassDescriptionDepthStencilResolve const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977688"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179427 · function

```
SubpassDescriptionDepthStencilResolve & VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator =(VkSubpassDescriptionDepthStencilResolve const & rhs)
```

Границы Ctags · строки 179427–179431

```
179429 Записывает в *this значение *reinterpret_cast<SubpassDescriptionDepthStencilResolve const *>( &rhs )
179430 Возвращает *this
```

<a id="sym-1977689"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179434 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescriptionDepthStencilResolve & VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::setPNext(const void * pNext_)
```

Границы Ctags · строки 179434–179438

```
179436 Записывает в pNext значение pNext_
179437 Возвращает *this
```

<a id="sym-1977690"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179440 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescriptionDepthStencilResolve && VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::setPNext(const void * pNext_)
```

Границы Ctags · строки 179440–179444

```
179442 Записывает в pNext значение pNext_
179443 Возвращает std::move( *this )
```

<a id="sym-1977691"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::setDepthResolveMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179446 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescriptionDepthStencilResolve & VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::setDepthResolveMode(ResolveModeFlagBits depthResolveMode_)
```

Границы Ctags · строки 179446–179450

```
179448 Записывает в depthResolveMode значение depthResolveMode_
179449 Возвращает *this
```

<a id="sym-1977692"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::setDepthResolveMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179452 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescriptionDepthStencilResolve && VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::setDepthResolveMode(ResolveModeFlagBits depthResolveMode_)
```

Границы Ctags · строки 179452–179456

```
179454 Записывает в depthResolveMode значение depthResolveMode_
179455 Возвращает std::move( *this )
```

<a id="sym-1977693"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::setStencilResolveMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179458 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescriptionDepthStencilResolve & VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::setStencilResolveMode(ResolveModeFlagBits stencilResolveMode_)
```

Границы Ctags · строки 179458–179462

```
179460 Записывает в stencilResolveMode значение stencilResolveMode_
179461 Возвращает *this
```

<a id="sym-1977694"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::setStencilResolveMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179464 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescriptionDepthStencilResolve && VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::setStencilResolveMode(ResolveModeFlagBits stencilResolveMode_)
```

Границы Ctags · строки 179464–179468

```
179466 Записывает в stencilResolveMode значение stencilResolveMode_
179467 Возвращает std::move( *this )
```

<a id="sym-1977695"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::setPDepthStencilResolveAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179471 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescriptionDepthStencilResolve & VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::setPDepthStencilResolveAttachment(const AttachmentReference2 * pDepthStencilResolveAttachment_)
```

AST · строки 179471–179476

```
179474 Записывает в pDepthStencilResolveAttachment значение pDepthStencilResolveAttachment_
179475 Возвращает *this
```

<a id="sym-1977696"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::setPDepthStencilResolveAttachment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179479 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassDescriptionDepthStencilResolve && VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::setPDepthStencilResolveAttachment(const AttachmentReference2 * pDepthStencilResolveAttachment_)
```

AST · строки 179479–179484

```
179482 Записывает в pDepthStencilResolveAttachment значение pDepthStencilResolveAttachment_
179483 Возвращает std::move( *this )
```

<a id="sym-1977697"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator VkSubpassDescriptionDepthStencilResolve const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179487 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator VkSubpassDescriptionDepthStencilResolve const&() const
```

Границы Ctags · строки 179487–179490

```
179489 Возвращает *reinterpret_cast<const VkSubpassDescriptionDepthStencilResolve *>( this )
```

<a id="sym-1977698"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator VkSubpassDescriptionDepthStencilResolve&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179492 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator VkSubpassDescriptionDepthStencilResolve&()
```

Границы Ctags · строки 179492–179495

```
179494 Возвращает *reinterpret_cast<VkSubpassDescriptionDepthStencilResolve *>( this )
```

<a id="sym-1977699"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator VkSubpassDescriptionDepthStencilResolve const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179497 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator VkSubpassDescriptionDepthStencilResolve const*() const
```

Границы Ctags · строки 179497–179500

```
179499 Возвращает reinterpret_cast<const VkSubpassDescriptionDepthStencilResolve *>( this )
```

<a id="sym-1977700"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator VkSubpassDescriptionDepthStencilResolve*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179502 · function

```
VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator VkSubpassDescriptionDepthStencilResolve*()
```

Границы Ctags · строки 179502–179505

```
179504 Возвращает reinterpret_cast<VkSubpassDescriptionDepthStencilResolve *>( this )
```

<a id="sym-1977701"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179509 · function

```
std::tuple<StructureType const &,const void * const &,ResolveModeFlagBits const &,ResolveModeFlagBits const &,const AttachmentReference2 * const &> VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, depthResolveMode, stencilResolveMode, pDepthStencilResolveAttachment . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179509–179512

```
179511 Возвращает std::tie( sType, pNext, depthResolveMode, stencilResolveMode, pDepthStencilResolveAttachment )
```

<a id="sym-1977702"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179516 · prototype

```
auto VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator <=>(SubpassDescriptionDepthStencilResolve const &) const
```

Явное объявление · строки 179516–179516

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977703"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179518 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator ==(SubpassDescriptionDepthStencilResolve const & rhs) const
```

AST · строки 179518–179526

```
179520 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
179521   Возвращает this->reflect() == rhs.reflect()
179522   Ветка препроцессора — # else
179523     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( depthResolveMode == rhs.depthResolveMode ) && ( stencilResolveMode == rhs.stencilResolveMode ) && ( pDepthStencilResolveAttachment == rhs.pDepthStencilResolveAttachment )
```

<a id="sym-1977704"></a>

## VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179528 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve::operator !=(SubpassDescriptionDepthStencilResolve const & rhs) const
```

AST · строки 179528–179531

```
179530 Возвращает !operator==( rhs )
```

<a id="sym-1977705"></a>

## VULKAN_HPP_NAMESPACE::SubpassEndInfo::SubpassEndInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179567 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassEndInfo::SubpassEndInfo(const void * pNext_=nullptr)
```

Границы Ctags · строки 179567–179567

```
179567 Пустое тело функции.
```

<a id="sym-1977706"></a>

## VULKAN_HPP_NAMESPACE::SubpassEndInfo::SubpassEndInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179569 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassEndInfo::SubpassEndInfo(SubpassEndInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977707"></a>

## VULKAN_HPP_NAMESPACE::SubpassEndInfo::SubpassEndInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179571 · function

```
VULKAN_HPP_NAMESPACE::SubpassEndInfo::SubpassEndInfo(VkSubpassEndInfo const & rhs)
```

AST · строки 179571–179571

```
179571 Инициализирует — : SubpassEndInfo( *reinterpret_cast<SubpassEndInfo const *>( &rhs ) )
179571 Пустое тело функции.
```

<a id="sym-1977708"></a>

## VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179573 · prototype

```
SubpassEndInfo & VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator =(SubpassEndInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977709"></a>

## VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179576 · function

```
SubpassEndInfo & VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator =(VkSubpassEndInfo const & rhs)
```

Границы Ctags · строки 179576–179580

```
179578 Записывает в *this значение *reinterpret_cast<SubpassEndInfo const *>( &rhs )
179579 Возвращает *this
```

<a id="sym-1977710"></a>

## VULKAN_HPP_NAMESPACE::SubpassEndInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179583 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassEndInfo & VULKAN_HPP_NAMESPACE::SubpassEndInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 179583–179587

```
179585 Записывает в pNext значение pNext_
179586 Возвращает *this
```

<a id="sym-1977711"></a>

## VULKAN_HPP_NAMESPACE::SubpassEndInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179589 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassEndInfo && VULKAN_HPP_NAMESPACE::SubpassEndInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 179589–179593

```
179591 Записывает в pNext значение pNext_
179592 Возвращает std::move( *this )
```

<a id="sym-1977712"></a>

## VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator VkSubpassEndInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179596 · function

```
VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator VkSubpassEndInfo const&() const
```

Границы Ctags · строки 179596–179599

```
179598 Возвращает *reinterpret_cast<const VkSubpassEndInfo *>( this )
```

<a id="sym-1977713"></a>

## VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator VkSubpassEndInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179601 · function

```
VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator VkSubpassEndInfo&()
```

Границы Ctags · строки 179601–179604

```
179603 Возвращает *reinterpret_cast<VkSubpassEndInfo *>( this )
```

<a id="sym-1977714"></a>

## VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator VkSubpassEndInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179606 · function

```
VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator VkSubpassEndInfo const*() const
```

Границы Ctags · строки 179606–179609

```
179608 Возвращает reinterpret_cast<const VkSubpassEndInfo *>( this )
```

<a id="sym-1977715"></a>

## VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator VkSubpassEndInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179611 · function

```
VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator VkSubpassEndInfo*()
```

Границы Ctags · строки 179611–179614

```
179613 Возвращает reinterpret_cast<VkSubpassEndInfo *>( this )
```

<a id="sym-1977716"></a>

## VULKAN_HPP_NAMESPACE::SubpassEndInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179617 · function

```
std::tuple<StructureType const &,const void * const &> VULKAN_HPP_NAMESPACE::SubpassEndInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 179617–179620

```
179619 Возвращает std::tie( sType, pNext )
```

<a id="sym-1977717"></a>

## VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179624 · prototype

```
auto VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator <=>(SubpassEndInfo const &) const
```

Явное объявление · строки 179624–179624

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977718"></a>

## VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179626 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator ==(SubpassEndInfo const & rhs) const
```

AST · строки 179626–179633

```
179628 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
179629   Возвращает this->reflect() == rhs.reflect()
179630   Ветка препроцессора — # else
179631     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext )
```

<a id="sym-1977719"></a>

## VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179635 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassEndInfo::operator !=(SubpassEndInfo const & rhs) const
```

AST · строки 179635–179638

```
179637 Возвращает !operator==( rhs )
```

<a id="sym-1977720"></a>

## VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::SubpassResolvePerformanceQueryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179672 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::SubpassResolvePerformanceQueryEXT(Bool32 optimal_={},void * pNext_=nullptr)
```

Границы Ctags · строки 179672–179676

```
179675 Пустое тело функции.
```

<a id="sym-1977721"></a>

## VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::SubpassResolvePerformanceQueryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179678 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::SubpassResolvePerformanceQueryEXT(SubpassResolvePerformanceQueryEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977722"></a>

## VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::SubpassResolvePerformanceQueryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179680 · function

```
VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::SubpassResolvePerformanceQueryEXT(VkSubpassResolvePerformanceQueryEXT const & rhs)
```

AST · строки 179680–179683

```
179681 Инициализирует — : SubpassResolvePerformanceQueryEXT( *reinterpret_cast<SubpassResolvePerformanceQueryEXT const *>( &rhs ) )
179682 Пустое тело функции.
```

<a id="sym-1977723"></a>

## VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179685 · prototype

```
SubpassResolvePerformanceQueryEXT & VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator =(SubpassResolvePerformanceQueryEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977724"></a>

## VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179688 · function

```
SubpassResolvePerformanceQueryEXT & VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator =(VkSubpassResolvePerformanceQueryEXT const & rhs)
```

Границы Ctags · строки 179688–179692

```
179690 Записывает в *this значение *reinterpret_cast<SubpassResolvePerformanceQueryEXT const *>( &rhs )
179691 Возвращает *this
```

<a id="sym-1977725"></a>

## VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator VkSubpassResolvePerformanceQueryEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179694 · function

```
VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator VkSubpassResolvePerformanceQueryEXT const&() const
```

Границы Ctags · строки 179694–179697

```
179696 Возвращает *reinterpret_cast<const VkSubpassResolvePerformanceQueryEXT *>( this )
```

<a id="sym-1977726"></a>

## VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator VkSubpassResolvePerformanceQueryEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179699 · function

```
VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator VkSubpassResolvePerformanceQueryEXT&()
```

Границы Ctags · строки 179699–179702

```
179701 Возвращает *reinterpret_cast<VkSubpassResolvePerformanceQueryEXT *>( this )
```

<a id="sym-1977727"></a>

## VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator VkSubpassResolvePerformanceQueryEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179704 · function

```
VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator VkSubpassResolvePerformanceQueryEXT const*() const
```

Границы Ctags · строки 179704–179707

```
179706 Возвращает reinterpret_cast<const VkSubpassResolvePerformanceQueryEXT *>( this )
```

<a id="sym-1977728"></a>

## VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator VkSubpassResolvePerformanceQueryEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179709 · function

```
VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator VkSubpassResolvePerformanceQueryEXT*()
```

Границы Ctags · строки 179709–179712

```
179711 Возвращает reinterpret_cast<VkSubpassResolvePerformanceQueryEXT *>( this )
```

<a id="sym-1977729"></a>

## VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179715 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, optimal . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 179715–179718

```
179717 Возвращает std::tie( sType, pNext, optimal )
```

<a id="sym-1977730"></a>

## VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179722 · prototype

```
auto VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator <=>(SubpassResolvePerformanceQueryEXT const &) const
```

Явное объявление · строки 179722–179722

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977731"></a>

## VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179724 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator ==(SubpassResolvePerformanceQueryEXT const & rhs) const
```

AST · строки 179724–179731

```
179726 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
179727   Возвращает this->reflect() == rhs.reflect()
179728   Ветка препроцессора — # else
179729     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( optimal == rhs.optimal )
```

<a id="sym-1977732"></a>

## VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179733 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT::operator !=(SubpassResolvePerformanceQueryEXT const & rhs) const
```

AST · строки 179733–179736

```
179735 Возвращает !operator==( rhs )
```

<a id="sym-1977733"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::SubpassShadingPipelineCreateInfoHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179770 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::SubpassShadingPipelineCreateInfoHUAWEI(RenderPass renderPass_={},uint32_t subpass_={},void * pNext_=nullptr)
```

AST · строки 179770–179775

```
179771 Инициализирует — : pNext{ pNext_ } , renderPass{ renderPass_ } , subpass{ subpass_ }
179774 Пустое тело функции.
```

<a id="sym-1977734"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::SubpassShadingPipelineCreateInfoHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179777 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::SubpassShadingPipelineCreateInfoHUAWEI(SubpassShadingPipelineCreateInfoHUAWEI const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977735"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::SubpassShadingPipelineCreateInfoHUAWEI

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179779 · function

```
VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::SubpassShadingPipelineCreateInfoHUAWEI(VkSubpassShadingPipelineCreateInfoHUAWEI const & rhs)
```

AST · строки 179779–179782

```
179780 Инициализирует — : SubpassShadingPipelineCreateInfoHUAWEI( *reinterpret_cast<SubpassShadingPipelineCreateInfoHUAWEI const *>( &rhs ) )
179781 Пустое тело функции.
```

<a id="sym-1977736"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179784 · prototype

```
SubpassShadingPipelineCreateInfoHUAWEI & VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator =(SubpassShadingPipelineCreateInfoHUAWEI const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977737"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179787 · function

```
SubpassShadingPipelineCreateInfoHUAWEI & VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator =(VkSubpassShadingPipelineCreateInfoHUAWEI const & rhs)
```

Границы Ctags · строки 179787–179791

```
179789 Записывает в *this значение *reinterpret_cast<SubpassShadingPipelineCreateInfoHUAWEI const *>( &rhs )
179790 Возвращает *this
```

<a id="sym-1977738"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179794 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassShadingPipelineCreateInfoHUAWEI & VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::setPNext(void * pNext_)
```

Границы Ctags · строки 179794–179798

```
179796 Записывает в pNext значение pNext_
179797 Возвращает *this
```

<a id="sym-1977739"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179800 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassShadingPipelineCreateInfoHUAWEI && VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::setPNext(void * pNext_)
```

Границы Ctags · строки 179800–179804

```
179802 Записывает в pNext значение pNext_
179803 Возвращает std::move( *this )
```

<a id="sym-1977740"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::setRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179806 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassShadingPipelineCreateInfoHUAWEI & VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::setRenderPass(RenderPass renderPass_)
```

Границы Ctags · строки 179806–179810

```
179808 Записывает в renderPass значение renderPass_
179809 Возвращает *this
```

<a id="sym-1977741"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::setRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179812 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassShadingPipelineCreateInfoHUAWEI && VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::setRenderPass(RenderPass renderPass_)
```

Границы Ctags · строки 179812–179816

```
179814 Записывает в renderPass значение renderPass_
179815 Возвращает std::move( *this )
```

<a id="sym-1977742"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::setSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179818 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassShadingPipelineCreateInfoHUAWEI & VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::setSubpass(uint32_t subpass_)
```

Границы Ctags · строки 179818–179822

```
179820 Записывает в subpass значение subpass_
179821 Возвращает *this
```

<a id="sym-1977743"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::setSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179824 · function

```
VULKAN_HPP_CONSTEXPR_14 SubpassShadingPipelineCreateInfoHUAWEI && VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::setSubpass(uint32_t subpass_)
```

Границы Ctags · строки 179824–179828

```
179826 Записывает в subpass значение subpass_
179827 Возвращает std::move( *this )
```

<a id="sym-1977744"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator VkSubpassShadingPipelineCreateInfoHUAWEI const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179831 · function

```
VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator VkSubpassShadingPipelineCreateInfoHUAWEI const&() const
```

Границы Ctags · строки 179831–179834

```
179833 Возвращает *reinterpret_cast<const VkSubpassShadingPipelineCreateInfoHUAWEI *>( this )
```

<a id="sym-1977745"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator VkSubpassShadingPipelineCreateInfoHUAWEI&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179836 · function

```
VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator VkSubpassShadingPipelineCreateInfoHUAWEI&()
```

Границы Ctags · строки 179836–179839

```
179838 Возвращает *reinterpret_cast<VkSubpassShadingPipelineCreateInfoHUAWEI *>( this )
```

<a id="sym-1977746"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator VkSubpassShadingPipelineCreateInfoHUAWEI const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179841 · function

```
VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator VkSubpassShadingPipelineCreateInfoHUAWEI const*() const
```

Границы Ctags · строки 179841–179844

```
179843 Возвращает reinterpret_cast<const VkSubpassShadingPipelineCreateInfoHUAWEI *>( this )
```

<a id="sym-1977747"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator VkSubpassShadingPipelineCreateInfoHUAWEI*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179846 · function

```
VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator VkSubpassShadingPipelineCreateInfoHUAWEI*()
```

Границы Ctags · строки 179846–179849

```
179848 Возвращает reinterpret_cast<VkSubpassShadingPipelineCreateInfoHUAWEI *>( this )
```

<a id="sym-1977748"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179852 · function

```
std::tuple<StructureType const &,void * const &,RenderPass const &,uint32_t const &> VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, renderPass, subpass . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 179852–179855

```
179854 Возвращает std::tie( sType, pNext, renderPass, subpass )
```

<a id="sym-1977749"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179859 · prototype

```
auto VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator <=>(SubpassShadingPipelineCreateInfoHUAWEI const &) const
```

Явное объявление · строки 179859–179859

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977750"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179861 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator ==(SubpassShadingPipelineCreateInfoHUAWEI const & rhs) const
```

AST · строки 179861–179868

```
179863 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
179864   Возвращает this->reflect() == rhs.reflect()
179865   Ветка препроцессора — # else
179866     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( renderPass == rhs.renderPass ) && ( subpass == rhs.subpass )
```

<a id="sym-1977751"></a>

## VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179870 · function

```
bool VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI::operator !=(SubpassShadingPipelineCreateInfoHUAWEI const & rhs) const
```

AST · строки 179870–179873

```
179872 Возвращает !operator==( rhs )
```

<a id="sym-1977752"></a>

## VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::SubresourceHostMemcpySize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179906 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::SubresourceHostMemcpySize(DeviceSize size_={},void * pNext_=nullptr)
```

Границы Ctags · строки 179906–179910

```
179909 Пустое тело функции.
```

<a id="sym-1977753"></a>

## VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::SubresourceHostMemcpySize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179912 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::SubresourceHostMemcpySize(SubresourceHostMemcpySize const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977754"></a>

## VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::SubresourceHostMemcpySize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179914 · function

```
VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::SubresourceHostMemcpySize(VkSubresourceHostMemcpySize const & rhs)
```

AST · строки 179914–179917

```
179915 Инициализирует — : SubresourceHostMemcpySize( *reinterpret_cast<SubresourceHostMemcpySize const *>( &rhs ) )
179916 Пустое тело функции.
```

<a id="sym-1977755"></a>

## VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179919 · prototype

```
SubresourceHostMemcpySize & VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator =(SubresourceHostMemcpySize const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977756"></a>

## VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179922 · function

```
SubresourceHostMemcpySize & VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator =(VkSubresourceHostMemcpySize const & rhs)
```

Границы Ctags · строки 179922–179926

```
179924 Записывает в *this значение *reinterpret_cast<SubresourceHostMemcpySize const *>( &rhs )
179925 Возвращает *this
```

<a id="sym-1977757"></a>

## VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator VkSubresourceHostMemcpySize const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179928 · function

```
VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator VkSubresourceHostMemcpySize const&() const
```

Границы Ctags · строки 179928–179931

```
179930 Возвращает *reinterpret_cast<const VkSubresourceHostMemcpySize *>( this )
```

<a id="sym-1977758"></a>

## VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator VkSubresourceHostMemcpySize&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179933 · function

```
VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator VkSubresourceHostMemcpySize&()
```

Границы Ctags · строки 179933–179936

```
179935 Возвращает *reinterpret_cast<VkSubresourceHostMemcpySize *>( this )
```

<a id="sym-1977759"></a>

## VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator VkSubresourceHostMemcpySize const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179938 · function

```
VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator VkSubresourceHostMemcpySize const*() const
```

Границы Ctags · строки 179938–179941

```
179940 Возвращает reinterpret_cast<const VkSubresourceHostMemcpySize *>( this )
```

<a id="sym-1977760"></a>

## VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator VkSubresourceHostMemcpySize*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179943 · function

```
VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator VkSubresourceHostMemcpySize*()
```

Границы Ctags · строки 179943–179946

```
179945 Возвращает reinterpret_cast<VkSubresourceHostMemcpySize *>( this )
```

<a id="sym-1977761"></a>

## VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179949 · function

```
std::tuple<StructureType const &,void * const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 179949–179952

```
179951 Возвращает std::tie( sType, pNext, size )
```

<a id="sym-1977762"></a>

## VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179956 · prototype

```
auto VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator <=>(SubresourceHostMemcpySize const &) const
```

Явное объявление · строки 179956–179956

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977763"></a>

## VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179958 · function

```
bool VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator ==(SubresourceHostMemcpySize const & rhs) const
```

AST · строки 179958–179965

```
179960 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
179961   Возвращает this->reflect() == rhs.reflect()
179962   Ветка препроцессора — # else
179963     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( size == rhs.size )
```

<a id="sym-1977764"></a>

## VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 179967 · function

```
bool VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize::operator !=(SubresourceHostMemcpySize const & rhs) const
```

AST · строки 179967–179970

```
179969 Возвращает !operator==( rhs )
```

<a id="sym-1977765"></a>

## VULKAN_HPP_NAMESPACE::SubresourceLayout2::SubresourceLayout2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180004 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubresourceLayout2::SubresourceLayout2(SubresourceLayout subresourceLayout_={},void * pNext_=nullptr)
```

Границы Ctags · строки 180004–180008

```
180007 Пустое тело функции.
```

<a id="sym-1977766"></a>

## VULKAN_HPP_NAMESPACE::SubresourceLayout2::SubresourceLayout2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180010 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubresourceLayout2::SubresourceLayout2(SubresourceLayout2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977767"></a>

## VULKAN_HPP_NAMESPACE::SubresourceLayout2::SubresourceLayout2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180012 · function

```
VULKAN_HPP_NAMESPACE::SubresourceLayout2::SubresourceLayout2(VkSubresourceLayout2 const & rhs)
```

AST · строки 180012–180012

```
180012 Инициализирует — : SubresourceLayout2( *reinterpret_cast<SubresourceLayout2 const *>( &rhs ) )
180012 Пустое тело функции.
```

<a id="sym-1977768"></a>

## VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180014 · prototype

```
SubresourceLayout2 & VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator =(SubresourceLayout2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977769"></a>

## VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180017 · function

```
SubresourceLayout2 & VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator =(VkSubresourceLayout2 const & rhs)
```

Границы Ctags · строки 180017–180021

```
180019 Записывает в *this значение *reinterpret_cast<SubresourceLayout2 const *>( &rhs )
180020 Возвращает *this
```

<a id="sym-1977770"></a>

## VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator VkSubresourceLayout2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180023 · function

```
VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator VkSubresourceLayout2 const&() const
```

Границы Ctags · строки 180023–180026

```
180025 Возвращает *reinterpret_cast<const VkSubresourceLayout2 *>( this )
```

<a id="sym-1977771"></a>

## VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator VkSubresourceLayout2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180028 · function

```
VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator VkSubresourceLayout2&()
```

Границы Ctags · строки 180028–180031

```
180030 Возвращает *reinterpret_cast<VkSubresourceLayout2 *>( this )
```

<a id="sym-1977772"></a>

## VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator VkSubresourceLayout2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180033 · function

```
VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator VkSubresourceLayout2 const*() const
```

Границы Ctags · строки 180033–180036

```
180035 Возвращает reinterpret_cast<const VkSubresourceLayout2 *>( this )
```

<a id="sym-1977773"></a>

## VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator VkSubresourceLayout2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180038 · function

```
VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator VkSubresourceLayout2*()
```

Границы Ctags · строки 180038–180041

```
180040 Возвращает reinterpret_cast<VkSubresourceLayout2 *>( this )
```

<a id="sym-1977774"></a>

## VULKAN_HPP_NAMESPACE::SubresourceLayout2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180044 · function

```
std::tuple<StructureType const &,void * const &,SubresourceLayout const &> VULKAN_HPP_NAMESPACE::SubresourceLayout2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, subresourceLayout . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 180044–180047

```
180046 Возвращает std::tie( sType, pNext, subresourceLayout )
```

<a id="sym-1977775"></a>

## VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180051 · prototype

```
auto VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator <=>(SubresourceLayout2 const &) const
```

Явное объявление · строки 180051–180051

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977776"></a>

## VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180053 · function

```
bool VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator ==(SubresourceLayout2 const & rhs) const
```

AST · строки 180053–180060

```
180055 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
180056   Возвращает this->reflect() == rhs.reflect()
180057   Ветка препроцессора — # else
180058     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( subresourceLayout == rhs.subresourceLayout )
```

<a id="sym-1977777"></a>

## VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180062 · function

```
bool VULKAN_HPP_NAMESPACE::SubresourceLayout2::operator !=(SubresourceLayout2 const & rhs) const
```

AST · строки 180062–180065

```
180064 Возвращает !operator==( rhs )
```

<a id="sym-1977778"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::SubsampledImageFormatPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180101 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::SubsampledImageFormatPropertiesEXT(uint32_t subsampledImageDescriptorCount_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 180101–180105

```
180104 Пустое тело функции.
```

<a id="sym-1977779"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::SubsampledImageFormatPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180107 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::SubsampledImageFormatPropertiesEXT(SubsampledImageFormatPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977780"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::SubsampledImageFormatPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180109 · function

```
VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::SubsampledImageFormatPropertiesEXT(VkSubsampledImageFormatPropertiesEXT const & rhs)
```

AST · строки 180109–180112

```
180110 Инициализирует — : SubsampledImageFormatPropertiesEXT( *reinterpret_cast<SubsampledImageFormatPropertiesEXT const *>( &rhs ) )
180111 Пустое тело функции.
```

<a id="sym-1977781"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180114 · prototype

```
SubsampledImageFormatPropertiesEXT & VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator =(SubsampledImageFormatPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977782"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180117 · function

```
SubsampledImageFormatPropertiesEXT & VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator =(VkSubsampledImageFormatPropertiesEXT const & rhs)
```

Границы Ctags · строки 180117–180121

```
180119 Записывает в *this значение *reinterpret_cast<SubsampledImageFormatPropertiesEXT const *>( &rhs )
180120 Возвращает *this
```

<a id="sym-1977783"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180124 · function

```
VULKAN_HPP_CONSTEXPR_14 SubsampledImageFormatPropertiesEXT & VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 180124–180128

```
180126 Записывает в pNext значение pNext_
180127 Возвращает *this
```

<a id="sym-1977784"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180130 · function

```
VULKAN_HPP_CONSTEXPR_14 SubsampledImageFormatPropertiesEXT && VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 180130–180134

```
180132 Записывает в pNext значение pNext_
180133 Возвращает std::move( *this )
```

<a id="sym-1977785"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::setSubsampledImageDescriptorCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180136 · function

```
VULKAN_HPP_CONSTEXPR_14 SubsampledImageFormatPropertiesEXT & VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::setSubsampledImageDescriptorCount(uint32_t subsampledImageDescriptorCount_)
```

Границы Ctags · строки 180136–180141

```
180139 Записывает в subsampledImageDescriptorCount значение subsampledImageDescriptorCount_
180140 Возвращает *this
```

<a id="sym-1977786"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::setSubsampledImageDescriptorCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180143 · function

```
VULKAN_HPP_CONSTEXPR_14 SubsampledImageFormatPropertiesEXT && VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::setSubsampledImageDescriptorCount(uint32_t subsampledImageDescriptorCount_)
```

Границы Ctags · строки 180143–180148

```
180146 Записывает в subsampledImageDescriptorCount значение subsampledImageDescriptorCount_
180147 Возвращает std::move( *this )
```

<a id="sym-1977787"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator VkSubsampledImageFormatPropertiesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180151 · function

```
VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator VkSubsampledImageFormatPropertiesEXT const&() const
```

Границы Ctags · строки 180151–180154

```
180153 Возвращает *reinterpret_cast<const VkSubsampledImageFormatPropertiesEXT *>( this )
```

<a id="sym-1977788"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator VkSubsampledImageFormatPropertiesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180156 · function

```
VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator VkSubsampledImageFormatPropertiesEXT&()
```

Границы Ctags · строки 180156–180159

```
180158 Возвращает *reinterpret_cast<VkSubsampledImageFormatPropertiesEXT *>( this )
```

<a id="sym-1977789"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator VkSubsampledImageFormatPropertiesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180161 · function

```
VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator VkSubsampledImageFormatPropertiesEXT const*() const
```

Границы Ctags · строки 180161–180164

```
180163 Возвращает reinterpret_cast<const VkSubsampledImageFormatPropertiesEXT *>( this )
```

<a id="sym-1977790"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator VkSubsampledImageFormatPropertiesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180166 · function

```
VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator VkSubsampledImageFormatPropertiesEXT*()
```

Границы Ctags · строки 180166–180169

```
180168 Возвращает reinterpret_cast<VkSubsampledImageFormatPropertiesEXT *>( this )
```

<a id="sym-1977791"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180172 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, subsampledImageDescriptorCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 180172–180175

```
180174 Возвращает std::tie( sType, pNext, subsampledImageDescriptorCount )
```

<a id="sym-1977792"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180179 · prototype

```
auto VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator <=>(SubsampledImageFormatPropertiesEXT const &) const
```

Явное объявление · строки 180179–180179

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977793"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180181 · function

```
bool VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator ==(SubsampledImageFormatPropertiesEXT const & rhs) const
```

AST · строки 180181–180188

```
180183 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
180184   Возвращает this->reflect() == rhs.reflect()
180185   Ветка препроцессора — # else
180186     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( subsampledImageDescriptorCount == rhs.subsampledImageDescriptorCount )
```

<a id="sym-1977794"></a>

## VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180190 · function

```
bool VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT::operator !=(SubsampledImageFormatPropertiesEXT const & rhs) const
```

AST · строки 180190–180193

```
180192 Возвращает !operator==( rhs )
```

<a id="sym-1977795"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::SurfaceCapabilities2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180225 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::SurfaceCapabilities2EXT(uint32_t minImageCount_={},uint32_t maxImageCount_={},Extent2D currentExtent_={},Extent2D minImageExtent_={},Extent2D maxImageExtent_={},uint32_t maxImageArrayLayers_={},SurfaceTransformFlagsKHR supportedTransforms_={},SurfaceTransformFlagBitsKHR currentTransform_=SurfaceTransformFlagBitsKHR::eIdentity,CompositeAlphaFlagsKHR supportedCompositeAlpha_={},ImageUsageFlags supportedUsageFlags_={},SurfaceCounterFlagsEXT supportedSurfaceCounters_={},void * pNext_=nullptr)
```

Границы Ctags · строки 180225–180250

```
180249 Пустое тело функции.
```

<a id="sym-1977796"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::SurfaceCapabilities2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180252 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::SurfaceCapabilities2EXT(SurfaceCapabilities2EXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977797"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::SurfaceCapabilities2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180254 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::SurfaceCapabilities2EXT(VkSurfaceCapabilities2EXT const & rhs)
```

AST · строки 180254–180257

```
180255 Инициализирует — : SurfaceCapabilities2EXT( *reinterpret_cast<SurfaceCapabilities2EXT const *>( &rhs ) )
180256 Пустое тело функции.
```

<a id="sym-1977798"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180259 · prototype

```
SurfaceCapabilities2EXT & VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator =(SurfaceCapabilities2EXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977799"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180262 · function

```
SurfaceCapabilities2EXT & VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator =(VkSurfaceCapabilities2EXT const & rhs)
```

Границы Ctags · строки 180262–180266

```
180264 Записывает в *this значение *reinterpret_cast<SurfaceCapabilities2EXT const *>( &rhs )
180265 Возвращает *this
```

<a id="sym-1977800"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator VkSurfaceCapabilities2EXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180268 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator VkSurfaceCapabilities2EXT const&() const
```

Границы Ctags · строки 180268–180271

```
180270 Возвращает *reinterpret_cast<const VkSurfaceCapabilities2EXT *>( this )
```

<a id="sym-1977801"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator VkSurfaceCapabilities2EXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180273 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator VkSurfaceCapabilities2EXT&()
```

Границы Ctags · строки 180273–180276

```
180275 Возвращает *reinterpret_cast<VkSurfaceCapabilities2EXT *>( this )
```

<a id="sym-1977802"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator VkSurfaceCapabilities2EXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180278 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator VkSurfaceCapabilities2EXT const*() const
```

Границы Ctags · строки 180278–180281

```
180280 Возвращает reinterpret_cast<const VkSurfaceCapabilities2EXT *>( this )
```

<a id="sym-1977803"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator VkSurfaceCapabilities2EXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180283 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator VkSurfaceCapabilities2EXT*()
```

Границы Ctags · строки 180283–180286

```
180285 Возвращает reinterpret_cast<VkSurfaceCapabilities2EXT *>( this )
```

<a id="sym-1977804"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180302 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, minImageCount, maxImageCount, currentExtent, minImageExtent, maxImageExtent, maxImageArrayLayers, supportedTransforms, currentTransform, supportedCompositeAlpha, supportedUsageFlags, supportedSurfaceCounters . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180302–180317

```
180304 Возвращает std::tie( sType, pNext, minImageCount, maxImageCount, currentExtent, minImageExtent, maxImageExtent, maxImageArrayLayers, supportedTransforms, currentTransform, supportedCompositeAlpha, supportedUsageFlags, supportedSurfaceCounters )
```

<a id="sym-1977805"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180321 · prototype

```
auto VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator <=>(SurfaceCapabilities2EXT const &) const
```

Явное объявление · строки 180321–180321

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977806"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180323 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator ==(SurfaceCapabilities2EXT const & rhs) const
```

AST · строки 180323–180334

```
180325 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
180326   Возвращает this->reflect() == rhs.reflect()
180327   Ветка препроцессора — # else
180328     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( minImageCount == rhs.minImageCount ) && ( maxImageCount == rhs.maxImageCount ) && ( currentExtent == rhs.currentExtent ) && ( minImageExtent == rhs.minImageExtent ) && ( maxImageExtent == rhs.maxImageExtent ) && ( maxImageArrayLayers == rhs.maxImageArrayLayers ) && ( supportedTransforms == rhs.supportedTransforms ) && ( currentTransform == rhs.currentTransform ) && ( supportedCompositeAlpha == rhs.supportedCompositeAlpha ) && ( supportedUsageFlags == rhs.supportedUsageFlags ) && ( supportedSurfaceCounters == rhs.supportedSurfaceCounters )
```

<a id="sym-1977807"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180336 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT::operator !=(SurfaceCapabilities2EXT const & rhs) const
```

AST · строки 180336–180339

```
180338 Возвращает !operator==( rhs )
```

<a id="sym-1977808"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::SurfaceCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180378 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::SurfaceCapabilitiesKHR(uint32_t minImageCount_={},uint32_t maxImageCount_={},Extent2D currentExtent_={},Extent2D minImageExtent_={},Extent2D maxImageExtent_={},uint32_t maxImageArrayLayers_={},SurfaceTransformFlagsKHR supportedTransforms_={},SurfaceTransformFlagBitsKHR currentTransform_=SurfaceTransformFlagBitsKHR::eIdentity,CompositeAlphaFlagsKHR supportedCompositeAlpha_={},ImageUsageFlags supportedUsageFlags_={} )
```

Границы Ctags · строки 180378–180399

```
180398 Пустое тело функции.
```

<a id="sym-1977809"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::SurfaceCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180401 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::SurfaceCapabilitiesKHR(SurfaceCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977810"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::SurfaceCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180403 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::SurfaceCapabilitiesKHR(VkSurfaceCapabilitiesKHR const & rhs)
```

AST · строки 180403–180406

```
180404 Инициализирует — : SurfaceCapabilitiesKHR( *reinterpret_cast<SurfaceCapabilitiesKHR const *>( &rhs ) )
180405 Пустое тело функции.
```

<a id="sym-1977811"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180408 · prototype

```
SurfaceCapabilitiesKHR & VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator =(SurfaceCapabilitiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977812"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180411 · function

```
SurfaceCapabilitiesKHR & VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator =(VkSurfaceCapabilitiesKHR const & rhs)
```

Границы Ctags · строки 180411–180415

```
180413 Записывает в *this значение *reinterpret_cast<SurfaceCapabilitiesKHR const *>( &rhs )
180414 Возвращает *this
```

<a id="sym-1977813"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator VkSurfaceCapabilitiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180417 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator VkSurfaceCapabilitiesKHR const&() const
```

Границы Ctags · строки 180417–180420

```
180419 Возвращает *reinterpret_cast<const VkSurfaceCapabilitiesKHR *>( this )
```

<a id="sym-1977814"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator VkSurfaceCapabilitiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180422 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator VkSurfaceCapabilitiesKHR&()
```

Границы Ctags · строки 180422–180425

```
180424 Возвращает *reinterpret_cast<VkSurfaceCapabilitiesKHR *>( this )
```

<a id="sym-1977815"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator VkSurfaceCapabilitiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180427 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator VkSurfaceCapabilitiesKHR const*() const
```

Границы Ctags · строки 180427–180430

```
180429 Возвращает reinterpret_cast<const VkSurfaceCapabilitiesKHR *>( this )
```

<a id="sym-1977816"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator VkSurfaceCapabilitiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180432 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator VkSurfaceCapabilitiesKHR*()
```

Границы Ctags · строки 180432–180435

```
180434 Возвращает reinterpret_cast<VkSurfaceCapabilitiesKHR *>( this )
```

<a id="sym-1977817"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180448 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  minImageCount, maxImageCount, currentExtent, minImageExtent, maxImageExtent, maxImageArrayLayers, supportedTransforms, currentTransform, supportedCompositeAlpha, supportedUsageFlags . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180448–180460

```
180450 Возвращает std::tie( minImageCount, maxImageCount, currentExtent, minImageExtent, maxImageExtent, maxImageArrayLayers, supportedTransforms, currentTransform, supportedCompositeAlpha, supportedUsageFlags )
```

<a id="sym-1977818"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180464 · prototype

```
auto VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator <=>(SurfaceCapabilitiesKHR const &) const
```

Явное объявление · строки 180464–180464

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977819"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180466 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator ==(SurfaceCapabilitiesKHR const & rhs) const
```

AST · строки 180466–180476

```
180468 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
180469   Возвращает this->reflect() == rhs.reflect()
180470   Ветка препроцессора — # else
180471     Возвращает ( minImageCount == rhs.minImageCount ) && ( maxImageCount == rhs.maxImageCount ) && ( currentExtent == rhs.currentExtent ) && ( minImageExtent == rhs.minImageExtent ) && ( maxImageExtent == rhs.maxImageExtent ) && ( maxImageArrayLayers == rhs.maxImageArrayLayers ) && ( supportedTransforms == rhs.supportedTransforms ) && ( currentTransform == rhs.currentTransform ) && ( supportedCompositeAlpha == rhs.supportedCompositeAlpha ) && ( supportedUsageFlags == rhs.supportedUsageFlags )
```

<a id="sym-1977820"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180478 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR::operator !=(SurfaceCapabilitiesKHR const & rhs) const
```

AST · строки 180478–180481

```
180480 Возвращает !operator==( rhs )
```

<a id="sym-1977821"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::SurfaceCapabilities2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180514 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::SurfaceCapabilities2KHR(SurfaceCapabilitiesKHR surfaceCapabilities_={},void * pNext_=nullptr)
```

Границы Ctags · строки 180514–180518

```
180517 Пустое тело функции.
```

<a id="sym-1977822"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::SurfaceCapabilities2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180520 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::SurfaceCapabilities2KHR(SurfaceCapabilities2KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977823"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::SurfaceCapabilities2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180522 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::SurfaceCapabilities2KHR(VkSurfaceCapabilities2KHR const & rhs)
```

AST · строки 180522–180525

```
180523 Инициализирует — : SurfaceCapabilities2KHR( *reinterpret_cast<SurfaceCapabilities2KHR const *>( &rhs ) )
180524 Пустое тело функции.
```

<a id="sym-1977824"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180527 · prototype

```
SurfaceCapabilities2KHR & VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator =(SurfaceCapabilities2KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977825"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180530 · function

```
SurfaceCapabilities2KHR & VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator =(VkSurfaceCapabilities2KHR const & rhs)
```

Границы Ctags · строки 180530–180534

```
180532 Записывает в *this значение *reinterpret_cast<SurfaceCapabilities2KHR const *>( &rhs )
180533 Возвращает *this
```

<a id="sym-1977826"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator VkSurfaceCapabilities2KHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180536 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator VkSurfaceCapabilities2KHR const&() const
```

Границы Ctags · строки 180536–180539

```
180538 Возвращает *reinterpret_cast<const VkSurfaceCapabilities2KHR *>( this )
```

<a id="sym-1977827"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator VkSurfaceCapabilities2KHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180541 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator VkSurfaceCapabilities2KHR&()
```

Границы Ctags · строки 180541–180544

```
180543 Возвращает *reinterpret_cast<VkSurfaceCapabilities2KHR *>( this )
```

<a id="sym-1977828"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator VkSurfaceCapabilities2KHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180546 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator VkSurfaceCapabilities2KHR const*() const
```

Границы Ctags · строки 180546–180549

```
180548 Возвращает reinterpret_cast<const VkSurfaceCapabilities2KHR *>( this )
```

<a id="sym-1977829"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator VkSurfaceCapabilities2KHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180551 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator VkSurfaceCapabilities2KHR*()
```

Границы Ctags · строки 180551–180554

```
180553 Возвращает reinterpret_cast<VkSurfaceCapabilities2KHR *>( this )
```

<a id="sym-1977830"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180557 · function

```
std::tuple<StructureType const &,void * const &,SurfaceCapabilitiesKHR const &> VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, surfaceCapabilities . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 180557–180560

```
180559 Возвращает std::tie( sType, pNext, surfaceCapabilities )
```

<a id="sym-1977831"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180564 · prototype

```
auto VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator <=>(SurfaceCapabilities2KHR const &) const
```

Явное объявление · строки 180564–180564

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977832"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180566 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator ==(SurfaceCapabilities2KHR const & rhs) const
```

AST · строки 180566–180573

```
180568 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
180569   Возвращает this->reflect() == rhs.reflect()
180570   Ветка препроцессора — # else
180571     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( surfaceCapabilities == rhs.surfaceCapabilities )
```

<a id="sym-1977833"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180575 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR::operator !=(SurfaceCapabilities2KHR const & rhs) const
```

AST · строки 180575–180578

```
180577 Возвращает !operator==( rhs )
```

<a id="sym-1977834"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::SurfaceCapabilitiesFullScreenExclusiveEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180612 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::SurfaceCapabilitiesFullScreenExclusiveEXT(Bool32 fullScreenExclusiveSupported_={},void * pNext_=nullptr)
```

Границы Ctags · строки 180612–180616

```
180615 Пустое тело функции.
```

<a id="sym-1977835"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::SurfaceCapabilitiesFullScreenExclusiveEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180618 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::SurfaceCapabilitiesFullScreenExclusiveEXT(SurfaceCapabilitiesFullScreenExclusiveEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977836"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::SurfaceCapabilitiesFullScreenExclusiveEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180620 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::SurfaceCapabilitiesFullScreenExclusiveEXT(VkSurfaceCapabilitiesFullScreenExclusiveEXT const & rhs)
```

AST · строки 180620–180623

```
180621 Инициализирует — : SurfaceCapabilitiesFullScreenExclusiveEXT( *reinterpret_cast<SurfaceCapabilitiesFullScreenExclusiveEXT const *>( &rhs ) )
180622 Пустое тело функции.
```

<a id="sym-1977837"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180625 · prototype

```
SurfaceCapabilitiesFullScreenExclusiveEXT & VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator =(SurfaceCapabilitiesFullScreenExclusiveEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977838"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180628 · function

```
SurfaceCapabilitiesFullScreenExclusiveEXT & VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator =(VkSurfaceCapabilitiesFullScreenExclusiveEXT const & rhs)
```

Границы Ctags · строки 180628–180632

```
180630 Записывает в *this значение *reinterpret_cast<SurfaceCapabilitiesFullScreenExclusiveEXT const *>( &rhs )
180631 Возвращает *this
```

<a id="sym-1977839"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator VkSurfaceCapabilitiesFullScreenExclusiveEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180634 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator VkSurfaceCapabilitiesFullScreenExclusiveEXT const&() const
```

Границы Ctags · строки 180634–180637

```
180636 Возвращает *reinterpret_cast<const VkSurfaceCapabilitiesFullScreenExclusiveEXT *>( this )
```

<a id="sym-1977840"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator VkSurfaceCapabilitiesFullScreenExclusiveEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180639 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator VkSurfaceCapabilitiesFullScreenExclusiveEXT&()
```

Границы Ctags · строки 180639–180642

```
180641 Возвращает *reinterpret_cast<VkSurfaceCapabilitiesFullScreenExclusiveEXT *>( this )
```

<a id="sym-1977841"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator VkSurfaceCapabilitiesFullScreenExclusiveEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180644 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator VkSurfaceCapabilitiesFullScreenExclusiveEXT const*() const
```

Границы Ctags · строки 180644–180647

```
180646 Возвращает reinterpret_cast<const VkSurfaceCapabilitiesFullScreenExclusiveEXT *>( this )
```

<a id="sym-1977842"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator VkSurfaceCapabilitiesFullScreenExclusiveEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180649 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator VkSurfaceCapabilitiesFullScreenExclusiveEXT*()
```

Границы Ctags · строки 180649–180652

```
180651 Возвращает reinterpret_cast<VkSurfaceCapabilitiesFullScreenExclusiveEXT *>( this )
```

<a id="sym-1977843"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180655 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, fullScreenExclusiveSupported . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 180655–180658

```
180657 Возвращает std::tie( sType, pNext, fullScreenExclusiveSupported )
```

<a id="sym-1977844"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180662 · prototype

```
auto VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator <=>(SurfaceCapabilitiesFullScreenExclusiveEXT const &) const
```

Явное объявление · строки 180662–180662

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977845"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180664 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator ==(SurfaceCapabilitiesFullScreenExclusiveEXT const & rhs) const
```

AST · строки 180664–180671

```
180666 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
180667   Возвращает this->reflect() == rhs.reflect()
180668   Ветка препроцессора — # else
180669     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( fullScreenExclusiveSupported == rhs.fullScreenExclusiveSupported )
```

<a id="sym-1977846"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180673 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT::operator !=(SurfaceCapabilitiesFullScreenExclusiveEXT const & rhs) const
```

AST · строки 180673–180676

```
180675 Возвращает !operator==( rhs )
```

<a id="sym-1977847"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::SurfaceCapabilitiesPresentBarrierNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180710 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::SurfaceCapabilitiesPresentBarrierNV(Bool32 presentBarrierSupported_={},void * pNext_=nullptr)
```

Границы Ctags · строки 180710–180714

```
180713 Пустое тело функции.
```

<a id="sym-1977848"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::SurfaceCapabilitiesPresentBarrierNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180716 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::SurfaceCapabilitiesPresentBarrierNV(SurfaceCapabilitiesPresentBarrierNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977849"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::SurfaceCapabilitiesPresentBarrierNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180718 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::SurfaceCapabilitiesPresentBarrierNV(VkSurfaceCapabilitiesPresentBarrierNV const & rhs)
```

AST · строки 180718–180721

```
180719 Инициализирует — : SurfaceCapabilitiesPresentBarrierNV( *reinterpret_cast<SurfaceCapabilitiesPresentBarrierNV const *>( &rhs ) )
180720 Пустое тело функции.
```

<a id="sym-1977850"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180723 · prototype

```
SurfaceCapabilitiesPresentBarrierNV & VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator =(SurfaceCapabilitiesPresentBarrierNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977851"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180726 · function

```
SurfaceCapabilitiesPresentBarrierNV & VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator =(VkSurfaceCapabilitiesPresentBarrierNV const & rhs)
```

Границы Ctags · строки 180726–180730

```
180728 Записывает в *this значение *reinterpret_cast<SurfaceCapabilitiesPresentBarrierNV const *>( &rhs )
180729 Возвращает *this
```

<a id="sym-1977852"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator VkSurfaceCapabilitiesPresentBarrierNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180732 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator VkSurfaceCapabilitiesPresentBarrierNV const&() const
```

Границы Ctags · строки 180732–180735

```
180734 Возвращает *reinterpret_cast<const VkSurfaceCapabilitiesPresentBarrierNV *>( this )
```

<a id="sym-1977853"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator VkSurfaceCapabilitiesPresentBarrierNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180737 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator VkSurfaceCapabilitiesPresentBarrierNV&()
```

Границы Ctags · строки 180737–180740

```
180739 Возвращает *reinterpret_cast<VkSurfaceCapabilitiesPresentBarrierNV *>( this )
```

<a id="sym-1977854"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator VkSurfaceCapabilitiesPresentBarrierNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180742 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator VkSurfaceCapabilitiesPresentBarrierNV const*() const
```

Границы Ctags · строки 180742–180745

```
180744 Возвращает reinterpret_cast<const VkSurfaceCapabilitiesPresentBarrierNV *>( this )
```

<a id="sym-1977855"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator VkSurfaceCapabilitiesPresentBarrierNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180747 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator VkSurfaceCapabilitiesPresentBarrierNV*()
```

Границы Ctags · строки 180747–180750

```
180749 Возвращает reinterpret_cast<VkSurfaceCapabilitiesPresentBarrierNV *>( this )
```

<a id="sym-1977856"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180753 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, presentBarrierSupported . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 180753–180756

```
180755 Возвращает std::tie( sType, pNext, presentBarrierSupported )
```

<a id="sym-1977857"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180760 · prototype

```
auto VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator <=>(SurfaceCapabilitiesPresentBarrierNV const &) const
```

Явное объявление · строки 180760–180760

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977858"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180762 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator ==(SurfaceCapabilitiesPresentBarrierNV const & rhs) const
```

AST · строки 180762–180769

```
180764 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
180765   Возвращает this->reflect() == rhs.reflect()
180766   Ветка препроцессора — # else
180767     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( presentBarrierSupported == rhs.presentBarrierSupported )
```

<a id="sym-1977859"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180771 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV::operator !=(SurfaceCapabilitiesPresentBarrierNV const & rhs) const
```

AST · строки 180771–180774

```
180773 Возвращает !operator==( rhs )
```

<a id="sym-1977860"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::SurfaceCapabilitiesPresentId2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180807 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::SurfaceCapabilitiesPresentId2KHR(Bool32 presentId2Supported_={},void * pNext_=nullptr)
```

Границы Ctags · строки 180807–180811

```
180810 Пустое тело функции.
```

<a id="sym-1977861"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::SurfaceCapabilitiesPresentId2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180813 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::SurfaceCapabilitiesPresentId2KHR(SurfaceCapabilitiesPresentId2KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977862"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::SurfaceCapabilitiesPresentId2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180815 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::SurfaceCapabilitiesPresentId2KHR(VkSurfaceCapabilitiesPresentId2KHR const & rhs)
```

AST · строки 180815–180818

```
180816 Инициализирует — : SurfaceCapabilitiesPresentId2KHR( *reinterpret_cast<SurfaceCapabilitiesPresentId2KHR const *>( &rhs ) )
180817 Пустое тело функции.
```

<a id="sym-1977863"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180820 · prototype

```
SurfaceCapabilitiesPresentId2KHR & VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator =(SurfaceCapabilitiesPresentId2KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977864"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180823 · function

```
SurfaceCapabilitiesPresentId2KHR & VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator =(VkSurfaceCapabilitiesPresentId2KHR const & rhs)
```

Границы Ctags · строки 180823–180827

```
180825 Записывает в *this значение *reinterpret_cast<SurfaceCapabilitiesPresentId2KHR const *>( &rhs )
180826 Возвращает *this
```

<a id="sym-1977865"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180830 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceCapabilitiesPresentId2KHR & VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::setPNext(void * pNext_)
```

Границы Ctags · строки 180830–180834

```
180832 Записывает в pNext значение pNext_
180833 Возвращает *this
```

<a id="sym-1977866"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180836 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceCapabilitiesPresentId2KHR && VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::setPNext(void * pNext_)
```

Границы Ctags · строки 180836–180840

```
180838 Записывает в pNext значение pNext_
180839 Возвращает std::move( *this )
```

<a id="sym-1977867"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::setPresentId2Supported

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180842 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceCapabilitiesPresentId2KHR & VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::setPresentId2Supported(Bool32 presentId2Supported_)
```

Границы Ctags · строки 180842–180846

```
180844 Записывает в presentId2Supported значение presentId2Supported_
180845 Возвращает *this
```

<a id="sym-1977868"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::setPresentId2Supported

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180848 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceCapabilitiesPresentId2KHR && VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::setPresentId2Supported(Bool32 presentId2Supported_)
```

Границы Ctags · строки 180848–180852

```
180850 Записывает в presentId2Supported значение presentId2Supported_
180851 Возвращает std::move( *this )
```

<a id="sym-1977869"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator VkSurfaceCapabilitiesPresentId2KHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180855 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator VkSurfaceCapabilitiesPresentId2KHR const&() const
```

Границы Ctags · строки 180855–180858

```
180857 Возвращает *reinterpret_cast<const VkSurfaceCapabilitiesPresentId2KHR *>( this )
```

<a id="sym-1977870"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator VkSurfaceCapabilitiesPresentId2KHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180860 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator VkSurfaceCapabilitiesPresentId2KHR&()
```

Границы Ctags · строки 180860–180863

```
180862 Возвращает *reinterpret_cast<VkSurfaceCapabilitiesPresentId2KHR *>( this )
```

<a id="sym-1977871"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator VkSurfaceCapabilitiesPresentId2KHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180865 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator VkSurfaceCapabilitiesPresentId2KHR const*() const
```

Границы Ctags · строки 180865–180868

```
180867 Возвращает reinterpret_cast<const VkSurfaceCapabilitiesPresentId2KHR *>( this )
```

<a id="sym-1977872"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator VkSurfaceCapabilitiesPresentId2KHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180870 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator VkSurfaceCapabilitiesPresentId2KHR*()
```

Границы Ctags · строки 180870–180873

```
180872 Возвращает reinterpret_cast<VkSurfaceCapabilitiesPresentId2KHR *>( this )
```

<a id="sym-1977873"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180876 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, presentId2Supported . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 180876–180879

```
180878 Возвращает std::tie( sType, pNext, presentId2Supported )
```

<a id="sym-1977874"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180883 · prototype

```
auto VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator <=>(SurfaceCapabilitiesPresentId2KHR const &) const
```

Явное объявление · строки 180883–180883

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977875"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180885 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator ==(SurfaceCapabilitiesPresentId2KHR const & rhs) const
```

AST · строки 180885–180892

```
180887 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
180888   Возвращает this->reflect() == rhs.reflect()
180889   Ветка препроцессора — # else
180890     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( presentId2Supported == rhs.presentId2Supported )
```

<a id="sym-1977876"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180894 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR::operator !=(SurfaceCapabilitiesPresentId2KHR const & rhs) const
```

AST · строки 180894–180897

```
180896 Возвращает !operator==( rhs )
```

<a id="sym-1977877"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::SurfaceCapabilitiesPresentWait2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180930 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::SurfaceCapabilitiesPresentWait2KHR(Bool32 presentWait2Supported_={},void * pNext_=nullptr)
```

Границы Ctags · строки 180930–180934

```
180933 Пустое тело функции.
```

<a id="sym-1977878"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::SurfaceCapabilitiesPresentWait2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180936 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::SurfaceCapabilitiesPresentWait2KHR(SurfaceCapabilitiesPresentWait2KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977879"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::SurfaceCapabilitiesPresentWait2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180938 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::SurfaceCapabilitiesPresentWait2KHR(VkSurfaceCapabilitiesPresentWait2KHR const & rhs)
```

AST · строки 180938–180941

```
180939 Инициализирует — : SurfaceCapabilitiesPresentWait2KHR( *reinterpret_cast<SurfaceCapabilitiesPresentWait2KHR const *>( &rhs ) )
180940 Пустое тело функции.
```

<a id="sym-1977880"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180943 · prototype

```
SurfaceCapabilitiesPresentWait2KHR & VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator =(SurfaceCapabilitiesPresentWait2KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977881"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180946 · function

```
SurfaceCapabilitiesPresentWait2KHR & VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator =(VkSurfaceCapabilitiesPresentWait2KHR const & rhs)
```

Границы Ctags · строки 180946–180950

```
180948 Записывает в *this значение *reinterpret_cast<SurfaceCapabilitiesPresentWait2KHR const *>( &rhs )
180949 Возвращает *this
```

<a id="sym-1977882"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180953 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceCapabilitiesPresentWait2KHR & VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::setPNext(void * pNext_)
```

Границы Ctags · строки 180953–180957

```
180955 Записывает в pNext значение pNext_
180956 Возвращает *this
```

<a id="sym-1977883"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180959 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceCapabilitiesPresentWait2KHR && VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::setPNext(void * pNext_)
```

Границы Ctags · строки 180959–180963

```
180961 Записывает в pNext значение pNext_
180962 Возвращает std::move( *this )
```

<a id="sym-1977884"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::setPresentWait2Supported

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180965 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceCapabilitiesPresentWait2KHR & VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::setPresentWait2Supported(Bool32 presentWait2Supported_)
```

Границы Ctags · строки 180965–180969

```
180967 Записывает в presentWait2Supported значение presentWait2Supported_
180968 Возвращает *this
```

<a id="sym-1977885"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::setPresentWait2Supported

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180971 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceCapabilitiesPresentWait2KHR && VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::setPresentWait2Supported(Bool32 presentWait2Supported_)
```

Границы Ctags · строки 180971–180975

```
180973 Записывает в presentWait2Supported значение presentWait2Supported_
180974 Возвращает std::move( *this )
```

<a id="sym-1977886"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator VkSurfaceCapabilitiesPresentWait2KHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180978 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator VkSurfaceCapabilitiesPresentWait2KHR const&() const
```

Границы Ctags · строки 180978–180981

```
180980 Возвращает *reinterpret_cast<const VkSurfaceCapabilitiesPresentWait2KHR *>( this )
```

<a id="sym-1977887"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator VkSurfaceCapabilitiesPresentWait2KHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180983 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator VkSurfaceCapabilitiesPresentWait2KHR&()
```

Границы Ctags · строки 180983–180986

```
180985 Возвращает *reinterpret_cast<VkSurfaceCapabilitiesPresentWait2KHR *>( this )
```

<a id="sym-1977888"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator VkSurfaceCapabilitiesPresentWait2KHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180988 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator VkSurfaceCapabilitiesPresentWait2KHR const*() const
```

Границы Ctags · строки 180988–180991

```
180990 Возвращает reinterpret_cast<const VkSurfaceCapabilitiesPresentWait2KHR *>( this )
```

<a id="sym-1977889"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator VkSurfaceCapabilitiesPresentWait2KHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180993 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator VkSurfaceCapabilitiesPresentWait2KHR*()
```

Границы Ctags · строки 180993–180996

```
180995 Возвращает reinterpret_cast<VkSurfaceCapabilitiesPresentWait2KHR *>( this )
```

<a id="sym-1977890"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 180999 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, presentWait2Supported . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 180999–181002

```
181001 Возвращает std::tie( sType, pNext, presentWait2Supported )
```

<a id="sym-1977891"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181006 · prototype

```
auto VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator <=>(SurfaceCapabilitiesPresentWait2KHR const &) const
```

Явное объявление · строки 181006–181006

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977892"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181008 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator ==(SurfaceCapabilitiesPresentWait2KHR const & rhs) const
```

AST · строки 181008–181015

```
181010 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
181011   Возвращает this->reflect() == rhs.reflect()
181012   Ветка препроцессора — # else
181013     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( presentWait2Supported == rhs.presentWait2Supported )
```

<a id="sym-1977893"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181017 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR::operator !=(SurfaceCapabilitiesPresentWait2KHR const & rhs) const
```

AST · строки 181017–181020

```
181019 Возвращает !operator==( rhs )
```

<a id="sym-1977894"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::SurfaceCreateInfoOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181054 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::SurfaceCreateInfoOHOS(SurfaceCreateFlagsOHOS flags_={},OHNativeWindow * window_={},const void * pNext_=nullptr)
```

AST · строки 181054–181059

```
181055 Инициализирует — : pNext{ pNext_ } , flags{ flags_ } , window{ window_ }
181058 Пустое тело функции.
```

<a id="sym-1977895"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::SurfaceCreateInfoOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181061 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::SurfaceCreateInfoOHOS(SurfaceCreateInfoOHOS const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977896"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::SurfaceCreateInfoOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181063 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::SurfaceCreateInfoOHOS(VkSurfaceCreateInfoOHOS const & rhs)
```

AST · строки 181063–181066

```
181064 Инициализирует — : SurfaceCreateInfoOHOS( *reinterpret_cast<SurfaceCreateInfoOHOS const *>( &rhs ) )
181065 Пустое тело функции.
```

<a id="sym-1977897"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181068 · prototype

```
SurfaceCreateInfoOHOS & VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator =(SurfaceCreateInfoOHOS const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977898"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181071 · function

```
SurfaceCreateInfoOHOS & VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator =(VkSurfaceCreateInfoOHOS const & rhs)
```

Границы Ctags · строки 181071–181075

```
181073 Записывает в *this значение *reinterpret_cast<SurfaceCreateInfoOHOS const *>( &rhs )
181074 Возвращает *this
```

<a id="sym-1977899"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181078 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceCreateInfoOHOS & VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::setPNext(const void * pNext_)
```

Границы Ctags · строки 181078–181082

```
181080 Записывает в pNext значение pNext_
181081 Возвращает *this
```

<a id="sym-1977900"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181084 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceCreateInfoOHOS && VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::setPNext(const void * pNext_)
```

Границы Ctags · строки 181084–181088

```
181086 Записывает в pNext значение pNext_
181087 Возвращает std::move( *this )
```

<a id="sym-1977901"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181090 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceCreateInfoOHOS & VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::setFlags(SurfaceCreateFlagsOHOS flags_)
```

Границы Ctags · строки 181090–181094

```
181092 Записывает в flags значение flags_
181093 Возвращает *this
```

<a id="sym-1977902"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181096 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceCreateInfoOHOS && VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::setFlags(SurfaceCreateFlagsOHOS flags_)
```

Границы Ctags · строки 181096–181100

```
181098 Записывает в flags значение flags_
181099 Возвращает std::move( *this )
```

<a id="sym-1977903"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::setWindow

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181102 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceCreateInfoOHOS & VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::setWindow(OHNativeWindow * window_)
```

Границы Ctags · строки 181102–181106

```
181104 Записывает в window значение window_
181105 Возвращает *this
```

<a id="sym-1977904"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::setWindow

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181108 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceCreateInfoOHOS && VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::setWindow(OHNativeWindow * window_)
```

Границы Ctags · строки 181108–181112

```
181110 Записывает в window значение window_
181111 Возвращает std::move( *this )
```

<a id="sym-1977905"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator VkSurfaceCreateInfoOHOS const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181115 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator VkSurfaceCreateInfoOHOS const&() const
```

Границы Ctags · строки 181115–181118

```
181117 Возвращает *reinterpret_cast<const VkSurfaceCreateInfoOHOS *>( this )
```

<a id="sym-1977906"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator VkSurfaceCreateInfoOHOS&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181120 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator VkSurfaceCreateInfoOHOS&()
```

Границы Ctags · строки 181120–181123

```
181122 Возвращает *reinterpret_cast<VkSurfaceCreateInfoOHOS *>( this )
```

<a id="sym-1977907"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator VkSurfaceCreateInfoOHOS const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181125 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator VkSurfaceCreateInfoOHOS const*() const
```

Границы Ctags · строки 181125–181128

```
181127 Возвращает reinterpret_cast<const VkSurfaceCreateInfoOHOS *>( this )
```

<a id="sym-1977908"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator VkSurfaceCreateInfoOHOS*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181130 · function

```
VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator VkSurfaceCreateInfoOHOS*()
```

Границы Ctags · строки 181130–181133

```
181132 Возвращает reinterpret_cast<VkSurfaceCreateInfoOHOS *>( this )
```

<a id="sym-1977909"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181136 · function

```
std::tuple<StructureType const &,const void * const &,SurfaceCreateFlagsOHOS const &,OHNativeWindow * const &> VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, window . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 181136–181139

```
181138 Возвращает std::tie( sType, pNext, flags, window )
```

<a id="sym-1977910"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181143 · prototype

```
auto VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator <=>(SurfaceCreateInfoOHOS const &) const
```

Явное объявление · строки 181143–181143

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977911"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181145 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator ==(SurfaceCreateInfoOHOS const & rhs) const
```

AST · строки 181145–181152

```
181147 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
181148   Возвращает this->reflect() == rhs.reflect()
181149   Ветка препроцессора — # else
181150     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( window == rhs.window )
```

<a id="sym-1977912"></a>

## VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181154 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS::operator !=(SurfaceCreateInfoOHOS const & rhs) const
```

AST · строки 181154–181157

```
181156 Возвращает !operator==( rhs )
```

<a id="sym-1977913"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::SurfaceFormatKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181188 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::SurfaceFormatKHR(Format format_=Format::eUndefined,ColorSpaceKHR colorSpace_=ColorSpaceKHR::eSrgbNonlinear)
```

Границы Ctags · строки 181188–181192

```
181191 Пустое тело функции.
```

<a id="sym-1977914"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::SurfaceFormatKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181194 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::SurfaceFormatKHR(SurfaceFormatKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977915"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::SurfaceFormatKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181196 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::SurfaceFormatKHR(VkSurfaceFormatKHR const & rhs)
```

AST · строки 181196–181196

```
181196 Инициализирует — : SurfaceFormatKHR( *reinterpret_cast<SurfaceFormatKHR const *>( &rhs ) )
181196 Пустое тело функции.
```

<a id="sym-1977916"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181198 · prototype

```
SurfaceFormatKHR & VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator =(SurfaceFormatKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977917"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181201 · function

```
SurfaceFormatKHR & VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator =(VkSurfaceFormatKHR const & rhs)
```

Границы Ctags · строки 181201–181205

```
181203 Записывает в *this значение *reinterpret_cast<SurfaceFormatKHR const *>( &rhs )
181204 Возвращает *this
```

<a id="sym-1977918"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator VkSurfaceFormatKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181207 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator VkSurfaceFormatKHR const&() const
```

Границы Ctags · строки 181207–181210

```
181209 Возвращает *reinterpret_cast<const VkSurfaceFormatKHR *>( this )
```

<a id="sym-1977919"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator VkSurfaceFormatKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181212 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator VkSurfaceFormatKHR&()
```

Границы Ctags · строки 181212–181215

```
181214 Возвращает *reinterpret_cast<VkSurfaceFormatKHR *>( this )
```

<a id="sym-1977920"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator VkSurfaceFormatKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181217 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator VkSurfaceFormatKHR const*() const
```

Границы Ctags · строки 181217–181220

```
181219 Возвращает reinterpret_cast<const VkSurfaceFormatKHR *>( this )
```

<a id="sym-1977921"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator VkSurfaceFormatKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181222 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator VkSurfaceFormatKHR*()
```

Границы Ctags · строки 181222–181225

```
181224 Возвращает reinterpret_cast<VkSurfaceFormatKHR *>( this )
```

<a id="sym-1977922"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181228 · function

```
std::tuple<Format const &,ColorSpaceKHR const &> VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::reflect() const
```

Возвращает результат std::tie с аргументами  format, colorSpace . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 181228–181231

```
181230 Возвращает std::tie( format, colorSpace )
```

<a id="sym-1977923"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181235 · prototype

```
auto VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator <=>(SurfaceFormatKHR const &) const
```

Явное объявление · строки 181235–181235

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977924"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181237 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator ==(SurfaceFormatKHR const & rhs) const
```

AST · строки 181237–181244

```
181239 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
181240   Возвращает this->reflect() == rhs.reflect()
181241   Ветка препроцессора — # else
181242     Возвращает ( format == rhs.format ) && ( colorSpace == rhs.colorSpace )
```

<a id="sym-1977925"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181246 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceFormatKHR::operator !=(SurfaceFormatKHR const & rhs) const
```

AST · строки 181246–181249

```
181248 Возвращает !operator==( rhs )
```

<a id="sym-1977926"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::SurfaceFormat2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181274 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::SurfaceFormat2KHR(SurfaceFormatKHR surfaceFormat_={},void * pNext_=nullptr)
```

Границы Ctags · строки 181274–181278

```
181277 Пустое тело функции.
```

<a id="sym-1977927"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::SurfaceFormat2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181280 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::SurfaceFormat2KHR(SurfaceFormat2KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977928"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::SurfaceFormat2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181282 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::SurfaceFormat2KHR(VkSurfaceFormat2KHR const & rhs)
```

AST · строки 181282–181282

```
181282 Инициализирует — : SurfaceFormat2KHR( *reinterpret_cast<SurfaceFormat2KHR const *>( &rhs ) )
181282 Пустое тело функции.
```

<a id="sym-1977929"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181284 · prototype

```
SurfaceFormat2KHR & VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator =(SurfaceFormat2KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977930"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181287 · function

```
SurfaceFormat2KHR & VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator =(VkSurfaceFormat2KHR const & rhs)
```

Границы Ctags · строки 181287–181291

```
181289 Записывает в *this значение *reinterpret_cast<SurfaceFormat2KHR const *>( &rhs )
181290 Возвращает *this
```

<a id="sym-1977931"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator VkSurfaceFormat2KHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181293 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator VkSurfaceFormat2KHR const&() const
```

Границы Ctags · строки 181293–181296

```
181295 Возвращает *reinterpret_cast<const VkSurfaceFormat2KHR *>( this )
```

<a id="sym-1977932"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator VkSurfaceFormat2KHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181298 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator VkSurfaceFormat2KHR&()
```

Границы Ctags · строки 181298–181301

```
181300 Возвращает *reinterpret_cast<VkSurfaceFormat2KHR *>( this )
```

<a id="sym-1977933"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator VkSurfaceFormat2KHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181303 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator VkSurfaceFormat2KHR const*() const
```

Границы Ctags · строки 181303–181306

```
181305 Возвращает reinterpret_cast<const VkSurfaceFormat2KHR *>( this )
```

<a id="sym-1977934"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator VkSurfaceFormat2KHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181308 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator VkSurfaceFormat2KHR*()
```

Границы Ctags · строки 181308–181311

```
181310 Возвращает reinterpret_cast<VkSurfaceFormat2KHR *>( this )
```

<a id="sym-1977935"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181314 · function

```
std::tuple<StructureType const &,void * const &,SurfaceFormatKHR const &> VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, surfaceFormat . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 181314–181317

```
181316 Возвращает std::tie( sType, pNext, surfaceFormat )
```

<a id="sym-1977936"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181321 · prototype

```
auto VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator <=>(SurfaceFormat2KHR const &) const
```

Явное объявление · строки 181321–181321

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977937"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181323 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator ==(SurfaceFormat2KHR const & rhs) const
```

AST · строки 181323–181330

```
181325 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
181326   Возвращает this->reflect() == rhs.reflect()
181327   Ветка препроцессора — # else
181328     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( surfaceFormat == rhs.surfaceFormat )
```

<a id="sym-1977938"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181332 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR::operator !=(SurfaceFormat2KHR const & rhs) const
```

AST · строки 181332–181335

```
181334 Возвращает !operator==( rhs )
```

<a id="sym-1977939"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::SurfaceFullScreenExclusiveInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181369 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::SurfaceFullScreenExclusiveInfoEXT(FullScreenExclusiveEXT fullScreenExclusive_=FullScreenExclusiveEXT::eDefault,void * pNext_=nullptr)
```

Границы Ctags · строки 181369–181374

```
181373 Пустое тело функции.
```

<a id="sym-1977940"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::SurfaceFullScreenExclusiveInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181376 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::SurfaceFullScreenExclusiveInfoEXT(SurfaceFullScreenExclusiveInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977941"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::SurfaceFullScreenExclusiveInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181378 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::SurfaceFullScreenExclusiveInfoEXT(VkSurfaceFullScreenExclusiveInfoEXT const & rhs)
```

AST · строки 181378–181381

```
181379 Инициализирует — : SurfaceFullScreenExclusiveInfoEXT( *reinterpret_cast<SurfaceFullScreenExclusiveInfoEXT const *>( &rhs ) )
181380 Пустое тело функции.
```

<a id="sym-1977942"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181383 · prototype

```
SurfaceFullScreenExclusiveInfoEXT & VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator =(SurfaceFullScreenExclusiveInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977943"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181386 · function

```
SurfaceFullScreenExclusiveInfoEXT & VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator =(VkSurfaceFullScreenExclusiveInfoEXT const & rhs)
```

Границы Ctags · строки 181386–181390

```
181388 Записывает в *this значение *reinterpret_cast<SurfaceFullScreenExclusiveInfoEXT const *>( &rhs )
181389 Возвращает *this
```

<a id="sym-1977944"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181393 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceFullScreenExclusiveInfoEXT & VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 181393–181397

```
181395 Записывает в pNext значение pNext_
181396 Возвращает *this
```

<a id="sym-1977945"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181399 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceFullScreenExclusiveInfoEXT && VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 181399–181403

```
181401 Записывает в pNext значение pNext_
181402 Возвращает std::move( *this )
```

<a id="sym-1977946"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::setFullScreenExclusive

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181405 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceFullScreenExclusiveInfoEXT & VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::setFullScreenExclusive(FullScreenExclusiveEXT fullScreenExclusive_)
```

Границы Ctags · строки 181405–181409

```
181407 Записывает в fullScreenExclusive значение fullScreenExclusive_
181408 Возвращает *this
```

<a id="sym-1977947"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::setFullScreenExclusive

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181411 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceFullScreenExclusiveInfoEXT && VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::setFullScreenExclusive(FullScreenExclusiveEXT fullScreenExclusive_)
```

Границы Ctags · строки 181411–181415

```
181413 Записывает в fullScreenExclusive значение fullScreenExclusive_
181414 Возвращает std::move( *this )
```

<a id="sym-1977948"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator VkSurfaceFullScreenExclusiveInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181418 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator VkSurfaceFullScreenExclusiveInfoEXT const&() const
```

Границы Ctags · строки 181418–181421

```
181420 Возвращает *reinterpret_cast<const VkSurfaceFullScreenExclusiveInfoEXT *>( this )
```

<a id="sym-1977949"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator VkSurfaceFullScreenExclusiveInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181423 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator VkSurfaceFullScreenExclusiveInfoEXT&()
```

Границы Ctags · строки 181423–181426

```
181425 Возвращает *reinterpret_cast<VkSurfaceFullScreenExclusiveInfoEXT *>( this )
```

<a id="sym-1977950"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator VkSurfaceFullScreenExclusiveInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181428 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator VkSurfaceFullScreenExclusiveInfoEXT const*() const
```

Границы Ctags · строки 181428–181431

```
181430 Возвращает reinterpret_cast<const VkSurfaceFullScreenExclusiveInfoEXT *>( this )
```

<a id="sym-1977951"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator VkSurfaceFullScreenExclusiveInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181433 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator VkSurfaceFullScreenExclusiveInfoEXT*()
```

Границы Ctags · строки 181433–181436

```
181435 Возвращает reinterpret_cast<VkSurfaceFullScreenExclusiveInfoEXT *>( this )
```

<a id="sym-1977952"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181439 · function

```
std::tuple<StructureType const &,void * const &,FullScreenExclusiveEXT const &> VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, fullScreenExclusive . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 181439–181442

```
181441 Возвращает std::tie( sType, pNext, fullScreenExclusive )
```

<a id="sym-1977953"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181446 · prototype

```
auto VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator <=>(SurfaceFullScreenExclusiveInfoEXT const &) const
```

Явное объявление · строки 181446–181446

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977954"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181448 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator ==(SurfaceFullScreenExclusiveInfoEXT const & rhs) const
```

AST · строки 181448–181455

```
181450 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
181451   Возвращает this->reflect() == rhs.reflect()
181452   Ветка препроцессора — # else
181453     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( fullScreenExclusive == rhs.fullScreenExclusive )
```

<a id="sym-1977955"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181457 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT::operator !=(SurfaceFullScreenExclusiveInfoEXT const & rhs) const
```

AST · строки 181457–181460

```
181459 Возвращает !operator==( rhs )
```

<a id="sym-1977956"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::SurfaceFullScreenExclusiveWin32InfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181495 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::SurfaceFullScreenExclusiveWin32InfoEXT(HMONITOR hmonitor_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 181495–181499

```
181498 Пустое тело функции.
```

<a id="sym-1977957"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::SurfaceFullScreenExclusiveWin32InfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181501 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::SurfaceFullScreenExclusiveWin32InfoEXT(SurfaceFullScreenExclusiveWin32InfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977958"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::SurfaceFullScreenExclusiveWin32InfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181503 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::SurfaceFullScreenExclusiveWin32InfoEXT(VkSurfaceFullScreenExclusiveWin32InfoEXT const & rhs)
```

AST · строки 181503–181506

```
181504 Инициализирует — : SurfaceFullScreenExclusiveWin32InfoEXT( *reinterpret_cast<SurfaceFullScreenExclusiveWin32InfoEXT const *>( &rhs ) )
181505 Пустое тело функции.
```

<a id="sym-1977959"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181508 · prototype

```
SurfaceFullScreenExclusiveWin32InfoEXT & VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator =(SurfaceFullScreenExclusiveWin32InfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977960"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181511 · function

```
SurfaceFullScreenExclusiveWin32InfoEXT & VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator =(VkSurfaceFullScreenExclusiveWin32InfoEXT const & rhs)
```

Границы Ctags · строки 181511–181515

```
181513 Записывает в *this значение *reinterpret_cast<SurfaceFullScreenExclusiveWin32InfoEXT const *>( &rhs )
181514 Возвращает *this
```

<a id="sym-1977961"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181518 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceFullScreenExclusiveWin32InfoEXT & VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 181518–181522

```
181520 Записывает в pNext значение pNext_
181521 Возвращает *this
```

<a id="sym-1977962"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181524 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceFullScreenExclusiveWin32InfoEXT && VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 181524–181528

```
181526 Записывает в pNext значение pNext_
181527 Возвращает std::move( *this )
```

<a id="sym-1977963"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::setHmonitor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181530 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceFullScreenExclusiveWin32InfoEXT & VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::setHmonitor(HMONITOR hmonitor_)
```

Границы Ctags · строки 181530–181534

```
181532 Записывает в hmonitor значение hmonitor_
181533 Возвращает *this
```

<a id="sym-1977964"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::setHmonitor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181536 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfaceFullScreenExclusiveWin32InfoEXT && VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::setHmonitor(HMONITOR hmonitor_)
```

Границы Ctags · строки 181536–181540

```
181538 Записывает в hmonitor значение hmonitor_
181539 Возвращает std::move( *this )
```

<a id="sym-1977965"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator VkSurfaceFullScreenExclusiveWin32InfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181543 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator VkSurfaceFullScreenExclusiveWin32InfoEXT const&() const
```

Границы Ctags · строки 181543–181546

```
181545 Возвращает *reinterpret_cast<const VkSurfaceFullScreenExclusiveWin32InfoEXT *>( this )
```

<a id="sym-1977966"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator VkSurfaceFullScreenExclusiveWin32InfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181548 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator VkSurfaceFullScreenExclusiveWin32InfoEXT&()
```

Границы Ctags · строки 181548–181551

```
181550 Возвращает *reinterpret_cast<VkSurfaceFullScreenExclusiveWin32InfoEXT *>( this )
```

<a id="sym-1977967"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator VkSurfaceFullScreenExclusiveWin32InfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181553 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator VkSurfaceFullScreenExclusiveWin32InfoEXT const*() const
```

Границы Ctags · строки 181553–181556

```
181555 Возвращает reinterpret_cast<const VkSurfaceFullScreenExclusiveWin32InfoEXT *>( this )
```

<a id="sym-1977968"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator VkSurfaceFullScreenExclusiveWin32InfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181558 · function

```
VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator VkSurfaceFullScreenExclusiveWin32InfoEXT*()
```

Границы Ctags · строки 181558–181561

```
181560 Возвращает reinterpret_cast<VkSurfaceFullScreenExclusiveWin32InfoEXT *>( this )
```

<a id="sym-1977969"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181564 · function

```
std::tuple<StructureType const &,const void * const &,HMONITOR const &> VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, hmonitor . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 181564–181567

```
181566 Возвращает std::tie( sType, pNext, hmonitor )
```

<a id="sym-1977970"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181571 · prototype

```
auto VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator <=>(SurfaceFullScreenExclusiveWin32InfoEXT const &) const
```

Явное объявление · строки 181571–181571

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977971"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181573 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator ==(SurfaceFullScreenExclusiveWin32InfoEXT const & rhs) const
```

AST · строки 181573–181580

```
181575 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
181576   Возвращает this->reflect() == rhs.reflect()
181577   Ветка препроцессора — # else
181578     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( hmonitor == rhs.hmonitor )
```

<a id="sym-1977972"></a>

## VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181582 · function

```
bool VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT::operator !=(SurfaceFullScreenExclusiveWin32InfoEXT const & rhs) const
```

AST · строки 181582–181585

```
181584 Возвращает !operator==( rhs )
```

<a id="sym-1977973"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::SurfacePresentModeCompatibilityKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181620 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::SurfacePresentModeCompatibilityKHR(uint32_t presentModeCount_={},PresentModeKHR * pPresentModes_={},void * pNext_=nullptr)
```

AST · строки 181620–181625

```
181621 Инициализирует — : pNext{ pNext_ } , presentModeCount{ presentModeCount_ } , pPresentModes{ pPresentModes_ }
181624 Пустое тело функции.
```

<a id="sym-1977974"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::SurfacePresentModeCompatibilityKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181627 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::SurfacePresentModeCompatibilityKHR(SurfacePresentModeCompatibilityKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977975"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::SurfacePresentModeCompatibilityKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181629 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::SurfacePresentModeCompatibilityKHR(VkSurfacePresentModeCompatibilityKHR const & rhs)
```

AST · строки 181629–181632

```
181630 Инициализирует — : SurfacePresentModeCompatibilityKHR( *reinterpret_cast<SurfacePresentModeCompatibilityKHR const *>( &rhs ) )
181631 Пустое тело функции.
```

<a id="sym-1977976"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::SurfacePresentModeCompatibilityKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181635 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::SurfacePresentModeCompatibilityKHR(ArrayProxyNoTemporaries<PresentModeKHR> const & presentModes_,void * pNext_=nullptr)
```

AST · строки 181635–181638

```
181636 Инициализирует — : pNext( pNext_ ), presentModeCount( static_cast<uint32_t>( presentModes_.size() ) ), pPresentModes( presentModes_.data() )
181637 Пустое тело функции.
```

<a id="sym-1977977"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181641 · prototype

```
SurfacePresentModeCompatibilityKHR & VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator =(SurfacePresentModeCompatibilityKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977978"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181644 · function

```
SurfacePresentModeCompatibilityKHR & VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator =(VkSurfacePresentModeCompatibilityKHR const & rhs)
```

Границы Ctags · строки 181644–181648

```
181646 Записывает в *this значение *reinterpret_cast<SurfacePresentModeCompatibilityKHR const *>( &rhs )
181647 Возвращает *this
```

<a id="sym-1977979"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181651 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentModeCompatibilityKHR & VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 181651–181655

```
181653 Записывает в pNext значение pNext_
181654 Возвращает *this
```

<a id="sym-1977980"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181657 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentModeCompatibilityKHR && VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 181657–181661

```
181659 Записывает в pNext значение pNext_
181660 Возвращает std::move( *this )
```

<a id="sym-1977981"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::setPresentModeCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181663 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentModeCompatibilityKHR & VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::setPresentModeCount(uint32_t presentModeCount_)
```

Границы Ctags · строки 181663–181667

```
181665 Записывает в presentModeCount значение presentModeCount_
181666 Возвращает *this
```

<a id="sym-1977982"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::setPresentModeCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181669 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentModeCompatibilityKHR && VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::setPresentModeCount(uint32_t presentModeCount_)
```

Границы Ctags · строки 181669–181673

```
181671 Записывает в presentModeCount значение presentModeCount_
181672 Возвращает std::move( *this )
```

<a id="sym-1977983"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::setPPresentModes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181675 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentModeCompatibilityKHR & VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::setPPresentModes(PresentModeKHR * pPresentModes_)
```

Границы Ctags · строки 181675–181679

```
181677 Записывает в pPresentModes значение pPresentModes_
181678 Возвращает *this
```

<a id="sym-1977984"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::setPPresentModes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181681 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentModeCompatibilityKHR && VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::setPPresentModes(PresentModeKHR * pPresentModes_)
```

Границы Ctags · строки 181681–181685

```
181683 Записывает в pPresentModes значение pPresentModes_
181684 Возвращает std::move( *this )
```

<a id="sym-1977985"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::setPresentModes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181688 · function

```
SurfacePresentModeCompatibilityKHR & VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::setPresentModes(ArrayProxyNoTemporaries<PresentModeKHR> const & presentModes_)
```

Границы Ctags · строки 181688–181693

```
181690 Записывает в presentModeCount значение static_cast<uint32_t>( presentModes_.size() )
181691 Записывает в pPresentModes значение presentModes_.data()
181692 Возвращает *this
```

<a id="sym-1977986"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator VkSurfacePresentModeCompatibilityKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181697 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator VkSurfacePresentModeCompatibilityKHR const&() const
```

Границы Ctags · строки 181697–181700

```
181699 Возвращает *reinterpret_cast<const VkSurfacePresentModeCompatibilityKHR *>( this )
```

<a id="sym-1977987"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator VkSurfacePresentModeCompatibilityKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181702 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator VkSurfacePresentModeCompatibilityKHR&()
```

Границы Ctags · строки 181702–181705

```
181704 Возвращает *reinterpret_cast<VkSurfacePresentModeCompatibilityKHR *>( this )
```

<a id="sym-1977988"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator VkSurfacePresentModeCompatibilityKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181707 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator VkSurfacePresentModeCompatibilityKHR const*() const
```

Границы Ctags · строки 181707–181710

```
181709 Возвращает reinterpret_cast<const VkSurfacePresentModeCompatibilityKHR *>( this )
```

<a id="sym-1977989"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator VkSurfacePresentModeCompatibilityKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181712 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator VkSurfacePresentModeCompatibilityKHR*()
```

Границы Ctags · строки 181712–181715

```
181714 Возвращает reinterpret_cast<VkSurfacePresentModeCompatibilityKHR *>( this )
```

<a id="sym-1977990"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181718 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,PresentModeKHR * const &> VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, presentModeCount, pPresentModes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 181718–181721

```
181720 Возвращает std::tie( sType, pNext, presentModeCount, pPresentModes )
```

<a id="sym-1977991"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181725 · prototype

```
auto VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator <=>(SurfacePresentModeCompatibilityKHR const &) const
```

Явное объявление · строки 181725–181725

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1977992"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181727 · function

```
bool VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator ==(SurfacePresentModeCompatibilityKHR const & rhs) const
```

AST · строки 181727–181734

```
181729 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
181730   Возвращает this->reflect() == rhs.reflect()
181731   Ветка препроцессора — # else
181732     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( presentModeCount == rhs.presentModeCount ) && ( pPresentModes == rhs.pPresentModes )
```

<a id="sym-1977993"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181736 · function

```
bool VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR::operator !=(SurfacePresentModeCompatibilityKHR const & rhs) const
```

AST · строки 181736–181739

```
181738 Возвращает !operator==( rhs )
```

<a id="sym-1977994"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::SurfacePresentModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181774 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::SurfacePresentModeKHR(PresentModeKHR presentMode_=PresentModeKHR::eImmediate,void * pNext_=nullptr)
```

Границы Ctags · строки 181774–181778

```
181777 Пустое тело функции.
```

<a id="sym-1977995"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::SurfacePresentModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181780 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::SurfacePresentModeKHR(SurfacePresentModeKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977996"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::SurfacePresentModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181782 · function

```
VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::SurfacePresentModeKHR(VkSurfacePresentModeKHR const & rhs)
```

AST · строки 181782–181785

```
181783 Инициализирует — : SurfacePresentModeKHR( *reinterpret_cast<SurfacePresentModeKHR const *>( &rhs ) )
181784 Пустое тело функции.
```

<a id="sym-1977997"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181787 · prototype

```
SurfacePresentModeKHR & VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator =(SurfacePresentModeKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1977998"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181790 · function

```
SurfacePresentModeKHR & VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::operator =(VkSurfacePresentModeKHR const & rhs)
```

Границы Ctags · строки 181790–181794

```
181792 Записывает в *this значение *reinterpret_cast<SurfacePresentModeKHR const *>( &rhs )
181793 Возвращает *this
```

<a id="sym-1977999"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181797 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentModeKHR & VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 181797–181801

```
181799 Записывает в pNext значение pNext_
181800 Возвращает *this
```

<a id="sym-1978000"></a>

## VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 181803 · function

```
VULKAN_HPP_CONSTEXPR_14 SurfacePresentModeKHR && VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 181803–181807

```
181805 Записывает в pNext значение pNext_
181806 Возвращает std::move( *this )
```

