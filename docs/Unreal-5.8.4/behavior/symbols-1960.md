# Записи 1959001–1960000

[По модулям](README.md) · [Предыдущий том](symbols-1959.md) · [Следующий том](symbols-1961.md)

<a id="sym-1959001"></a>

## VULKAN_HPP_NAMESPACE::CopyTensorInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 32986 · function

```
VULKAN_HPP_NAMESPACE::CopyTensorInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, srcTensor, dstTensor, regionCount, pRegions . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32986–32989

```
32988 Возвращает std::tie( sType, pNext, srcTensor, dstTensor, regionCount, pRegions )
```

<a id="sym-1959002"></a>

## VULKAN_HPP_NAMESPACE::CopyTensorInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 32993 · prototype

```
auto VULKAN_HPP_NAMESPACE::CopyTensorInfoARM::operator <=>(CopyTensorInfoARM const &) const
```

Явное объявление · строки 32993–32993

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959003"></a>

## VULKAN_HPP_NAMESPACE::CopyTensorInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 32995 · function

```
bool VULKAN_HPP_NAMESPACE::CopyTensorInfoARM::operator ==(CopyTensorInfoARM const & rhs) const
```

AST · строки 32995–33003

```
32997 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
32998   Возвращает this->reflect() == rhs.reflect()
32999   Ветка препроцессора — # else
33000     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( srcTensor == rhs.srcTensor ) && ( dstTensor == rhs.dstTensor ) && ( regionCount == rhs.regionCount ) && ( pRegions == rhs.pRegions )
```

<a id="sym-1959004"></a>

## VULKAN_HPP_NAMESPACE::CopyTensorInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33005 · function

```
bool VULKAN_HPP_NAMESPACE::CopyTensorInfoARM::operator !=(CopyTensorInfoARM const & rhs) const
```

AST · строки 33005–33008

```
33007 Возвращает !operator==( rhs )
```

<a id="sym-1959005"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::CuFunctionCreateInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33043 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::CuFunctionCreateInfoNVX(CuModuleNVX module_={},const char * pName_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 33043–33048

```
33047 Пустое тело функции.
```

<a id="sym-1959006"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::CuFunctionCreateInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33050 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::CuFunctionCreateInfoNVX(CuFunctionCreateInfoNVX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959007"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::CuFunctionCreateInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33052 · function

```
VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::CuFunctionCreateInfoNVX(VkCuFunctionCreateInfoNVX const & rhs)
```

AST · строки 33052–33055

```
33053 Инициализирует — : CuFunctionCreateInfoNVX( *reinterpret_cast<CuFunctionCreateInfoNVX const *>( &rhs ) )
33054 Пустое тело функции.
```

<a id="sym-1959008"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33057 · prototype

```
CuFunctionCreateInfoNVX & VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator =(CuFunctionCreateInfoNVX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959009"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33060 · function

```
CuFunctionCreateInfoNVX & VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator =(VkCuFunctionCreateInfoNVX const & rhs)
```

Границы Ctags · строки 33060–33064

```
33062 Записывает в *this значение *reinterpret_cast<CuFunctionCreateInfoNVX const *>( &rhs )
33063 Возвращает *this
```

<a id="sym-1959010"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33067 · function

```
VULKAN_HPP_CONSTEXPR_14 CuFunctionCreateInfoNVX & VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::setPNext(const void * pNext_)
```

Границы Ctags · строки 33067–33071

```
33069 Записывает в pNext значение pNext_
33070 Возвращает *this
```

<a id="sym-1959011"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33073 · function

```
VULKAN_HPP_CONSTEXPR_14 CuFunctionCreateInfoNVX && VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::setPNext(const void * pNext_)
```

Границы Ctags · строки 33073–33077

```
33075 Записывает в pNext значение pNext_
33076 Возвращает std::move( *this )
```

<a id="sym-1959012"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::setModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33079 · function

```
VULKAN_HPP_CONSTEXPR_14 CuFunctionCreateInfoNVX & VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::setModule(CuModuleNVX module_)
```

Границы Ctags · строки 33079–33083

```
33081 Записывает в module значение module_
33082 Возвращает *this
```

<a id="sym-1959013"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::setModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33085 · function

```
VULKAN_HPP_CONSTEXPR_14 CuFunctionCreateInfoNVX && VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::setModule(CuModuleNVX module_)
```

Границы Ctags · строки 33085–33089

```
33087 Записывает в module значение module_
33088 Возвращает std::move( *this )
```

<a id="sym-1959014"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::setPName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33091 · function

```
VULKAN_HPP_CONSTEXPR_14 CuFunctionCreateInfoNVX & VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::setPName(const char * pName_)
```

Границы Ctags · строки 33091–33095

```
33093 Записывает в pName значение pName_
33094 Возвращает *this
```

<a id="sym-1959015"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::setPName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33097 · function

```
VULKAN_HPP_CONSTEXPR_14 CuFunctionCreateInfoNVX && VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::setPName(const char * pName_)
```

Границы Ctags · строки 33097–33101

```
33099 Записывает в pName значение pName_
33100 Возвращает std::move( *this )
```

<a id="sym-1959016"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator VkCuFunctionCreateInfoNVX const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33104 · function

```
VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator VkCuFunctionCreateInfoNVX const&() const
```

Границы Ctags · строки 33104–33107

```
33106 Возвращает *reinterpret_cast<const VkCuFunctionCreateInfoNVX *>( this )
```

<a id="sym-1959017"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator VkCuFunctionCreateInfoNVX&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33109 · function

```
VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator VkCuFunctionCreateInfoNVX&()
```

Границы Ctags · строки 33109–33112

```
33111 Возвращает *reinterpret_cast<VkCuFunctionCreateInfoNVX *>( this )
```

<a id="sym-1959018"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator VkCuFunctionCreateInfoNVX const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33114 · function

```
VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator VkCuFunctionCreateInfoNVX const*() const
```

Границы Ctags · строки 33114–33117

```
33116 Возвращает reinterpret_cast<const VkCuFunctionCreateInfoNVX *>( this )
```

<a id="sym-1959019"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator VkCuFunctionCreateInfoNVX*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33119 · function

```
VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator VkCuFunctionCreateInfoNVX*()
```

Границы Ctags · строки 33119–33122

```
33121 Возвращает reinterpret_cast<VkCuFunctionCreateInfoNVX *>( this )
```

<a id="sym-1959020"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33125 · function

```
std::tuple<StructureType const &,const void * const &,CuModuleNVX const &,const char * const &> VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, module, pName . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 33125–33128

```
33127 Возвращает std::tie( sType, pNext, module, pName )
```

<a id="sym-1959021"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33132 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator <=>(CuFunctionCreateInfoNVX const & rhs) const
```

AST · строки 33132–33145

```
33134 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
33135   Возвращает cmp
33136 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
33137   Возвращает cmp
33138 Если ( auto cmp = module <=> rhs.module; cmp != 0 )
33139   Возвращает cmp
33140 Если ( pName != rhs.pName )
33141   Если ( auto cmp = strcmp( pName, rhs.pName ); cmp != 0 )
33142     Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
33144 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1959022"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33148 · function

```
bool VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator ==(CuFunctionCreateInfoNVX const & rhs) const
```

AST · строки 33148–33151

```
33150 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( module == rhs.module ) && ( ( pName == rhs.pName ) || ( strcmp( pName, rhs.pName ) == 0 ) )
```

<a id="sym-1959023"></a>

## VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33153 · function

```
bool VULKAN_HPP_NAMESPACE::CuFunctionCreateInfoNVX::operator !=(CuFunctionCreateInfoNVX const & rhs) const
```

AST · строки 33153–33156

```
33155 Возвращает !operator==( rhs )
```

<a id="sym-1959024"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::CuLaunchInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33188 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::CuLaunchInfoNVX(CuFunctionNVX function_={},uint32_t gridDimX_={},uint32_t gridDimY_={},uint32_t gridDimZ_={},uint32_t blockDimX_={},uint32_t blockDimY_={},uint32_t blockDimZ_={},uint32_t sharedMemBytes_={},size_t paramCount_={},const void * const * pParams_={},size_t extraCount_={},const void * const * pExtras_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 33188–33215

```
33214 Пустое тело функции.
```

<a id="sym-1959025"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::CuLaunchInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33217 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::CuLaunchInfoNVX(CuLaunchInfoNVX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959026"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::CuLaunchInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33219 · function

```
VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::CuLaunchInfoNVX(VkCuLaunchInfoNVX const & rhs)
```

AST · строки 33219–33219

```
33219 Инициализирует — : CuLaunchInfoNVX( *reinterpret_cast<CuLaunchInfoNVX const *>( &rhs ) )
33219 Пустое тело функции.
```

<a id="sym-1959027"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::CuLaunchInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33222 · function

```
VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::CuLaunchInfoNVX(CuFunctionNVX function_,uint32_t gridDimX_,uint32_t gridDimY_,uint32_t gridDimZ_,uint32_t blockDimX_,uint32_t blockDimY_,uint32_t blockDimZ_,uint32_t sharedMemBytes_,ArrayProxyNoTemporaries<const void * const> const & params_,ArrayProxyNoTemporaries<const void * const> const & extras_={},const void * pNext_=nullptr)
```

AST · строки 33222–33247

```
33233 Инициализирует — : pNext( pNext_ ) , function( function_ ) , gridDimX( gridDimX_ ) , gridDimY( gridDimY_ ) , gridDimZ( gridDimZ_ ) , blockDimX( blockDimX_ ) , blockDimY( blockDimY_ ) , blockDimZ( blockDimZ_ ) , sharedMemBytes( sharedMemBytes_ ) , paramCount( params_.size() ) , pParams( params_.data() ) , extraCount( extras_.size() ) , pExtras( extras_.data() )
33246 Пустое тело функции.
```

<a id="sym-1959028"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33250 · prototype

```
CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator =(CuLaunchInfoNVX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959029"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33253 · function

```
CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator =(VkCuLaunchInfoNVX const & rhs)
```

Границы Ctags · строки 33253–33257

```
33255 Записывает в *this значение *reinterpret_cast<CuLaunchInfoNVX const *>( &rhs )
33256 Возвращает *this
```

<a id="sym-1959030"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33260 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setPNext(const void * pNext_)
```

Границы Ctags · строки 33260–33264

```
33262 Записывает в pNext значение pNext_
33263 Возвращает *this
```

<a id="sym-1959031"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33266 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX && VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setPNext(const void * pNext_)
```

Границы Ctags · строки 33266–33270

```
33268 Записывает в pNext значение pNext_
33269 Возвращает std::move( *this )
```

<a id="sym-1959032"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setFunction

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33272 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setFunction(CuFunctionNVX function_)
```

Границы Ctags · строки 33272–33276

```
33274 Записывает в function значение function_
33275 Возвращает *this
```

<a id="sym-1959033"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setFunction

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33278 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX && VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setFunction(CuFunctionNVX function_)
```

Границы Ctags · строки 33278–33282

```
33280 Записывает в function значение function_
33281 Возвращает std::move( *this )
```

<a id="sym-1959034"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setGridDimX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33284 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setGridDimX(uint32_t gridDimX_)
```

Границы Ctags · строки 33284–33288

```
33286 Записывает в gridDimX значение gridDimX_
33287 Возвращает *this
```

<a id="sym-1959035"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setGridDimX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33290 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX && VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setGridDimX(uint32_t gridDimX_)
```

Границы Ctags · строки 33290–33294

```
33292 Записывает в gridDimX значение gridDimX_
33293 Возвращает std::move( *this )
```

<a id="sym-1959036"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setGridDimY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33296 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setGridDimY(uint32_t gridDimY_)
```

Границы Ctags · строки 33296–33300

```
33298 Записывает в gridDimY значение gridDimY_
33299 Возвращает *this
```

<a id="sym-1959037"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setGridDimY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33302 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX && VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setGridDimY(uint32_t gridDimY_)
```

Границы Ctags · строки 33302–33306

```
33304 Записывает в gridDimY значение gridDimY_
33305 Возвращает std::move( *this )
```

<a id="sym-1959038"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setGridDimZ

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33308 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setGridDimZ(uint32_t gridDimZ_)
```

Границы Ctags · строки 33308–33312

```
33310 Записывает в gridDimZ значение gridDimZ_
33311 Возвращает *this
```

<a id="sym-1959039"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setGridDimZ

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33314 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX && VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setGridDimZ(uint32_t gridDimZ_)
```

Границы Ctags · строки 33314–33318

```
33316 Записывает в gridDimZ значение gridDimZ_
33317 Возвращает std::move( *this )
```

<a id="sym-1959040"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setBlockDimX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33320 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setBlockDimX(uint32_t blockDimX_)
```

Границы Ctags · строки 33320–33324

```
33322 Записывает в blockDimX значение blockDimX_
33323 Возвращает *this
```

<a id="sym-1959041"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setBlockDimX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33326 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX && VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setBlockDimX(uint32_t blockDimX_)
```

Границы Ctags · строки 33326–33330

```
33328 Записывает в blockDimX значение blockDimX_
33329 Возвращает std::move( *this )
```

<a id="sym-1959042"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setBlockDimY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33332 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setBlockDimY(uint32_t blockDimY_)
```

Границы Ctags · строки 33332–33336

```
33334 Записывает в blockDimY значение blockDimY_
33335 Возвращает *this
```

<a id="sym-1959043"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setBlockDimY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33338 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX && VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setBlockDimY(uint32_t blockDimY_)
```

Границы Ctags · строки 33338–33342

```
33340 Записывает в blockDimY значение blockDimY_
33341 Возвращает std::move( *this )
```

<a id="sym-1959044"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setBlockDimZ

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33344 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setBlockDimZ(uint32_t blockDimZ_)
```

Границы Ctags · строки 33344–33348

```
33346 Записывает в blockDimZ значение blockDimZ_
33347 Возвращает *this
```

<a id="sym-1959045"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setBlockDimZ

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33350 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX && VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setBlockDimZ(uint32_t blockDimZ_)
```

Границы Ctags · строки 33350–33354

```
33352 Записывает в blockDimZ значение blockDimZ_
33353 Возвращает std::move( *this )
```

<a id="sym-1959046"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setSharedMemBytes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33356 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setSharedMemBytes(uint32_t sharedMemBytes_)
```

Границы Ctags · строки 33356–33360

```
33358 Записывает в sharedMemBytes значение sharedMemBytes_
33359 Возвращает *this
```

<a id="sym-1959047"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setSharedMemBytes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33362 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX && VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setSharedMemBytes(uint32_t sharedMemBytes_)
```

Границы Ctags · строки 33362–33366

```
33364 Записывает в sharedMemBytes значение sharedMemBytes_
33365 Возвращает std::move( *this )
```

<a id="sym-1959048"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setParamCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33368 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setParamCount(size_t paramCount_)
```

Границы Ctags · строки 33368–33372

```
33370 Записывает в paramCount значение paramCount_
33371 Возвращает *this
```

<a id="sym-1959049"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setParamCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33374 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX && VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setParamCount(size_t paramCount_)
```

Границы Ctags · строки 33374–33378

```
33376 Записывает в paramCount значение paramCount_
33377 Возвращает std::move( *this )
```

<a id="sym-1959050"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setPParams

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33380 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setPParams(const void * const * pParams_)
```

Границы Ctags · строки 33380–33384

```
33382 Записывает в pParams значение pParams_
33383 Возвращает *this
```

<a id="sym-1959051"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setPParams

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33386 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX && VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setPParams(const void * const * pParams_)
```

Границы Ctags · строки 33386–33390

```
33388 Записывает в pParams значение pParams_
33389 Возвращает std::move( *this )
```

<a id="sym-1959052"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setParams

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33393 · function

```
CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setParams(ArrayProxyNoTemporaries<const void * const> const & params_)
```

Границы Ctags · строки 33393–33398

```
33395 Записывает в paramCount значение params_.size()
33396 Записывает в pParams значение params_.data()
33397 Возвращает *this
```

<a id="sym-1959053"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setExtraCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33401 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setExtraCount(size_t extraCount_)
```

Границы Ctags · строки 33401–33405

```
33403 Записывает в extraCount значение extraCount_
33404 Возвращает *this
```

<a id="sym-1959054"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setExtraCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33407 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX && VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setExtraCount(size_t extraCount_)
```

Границы Ctags · строки 33407–33411

```
33409 Записывает в extraCount значение extraCount_
33410 Возвращает std::move( *this )
```

<a id="sym-1959055"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setPExtras

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33413 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setPExtras(const void * const * pExtras_)
```

Границы Ctags · строки 33413–33417

```
33415 Записывает в pExtras значение pExtras_
33416 Возвращает *this
```

<a id="sym-1959056"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setPExtras

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33419 · function

```
VULKAN_HPP_CONSTEXPR_14 CuLaunchInfoNVX && VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setPExtras(const void * const * pExtras_)
```

Границы Ctags · строки 33419–33423

```
33421 Записывает в pExtras значение pExtras_
33422 Возвращает std::move( *this )
```

<a id="sym-1959057"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setExtras

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33426 · function

```
CuLaunchInfoNVX & VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::setExtras(ArrayProxyNoTemporaries<const void * const> const & extras_)
```

Границы Ctags · строки 33426–33431

```
33428 Записывает в extraCount значение extras_.size()
33429 Записывает в pExtras значение extras_.data()
33430 Возвращает *this
```

<a id="sym-1959058"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator VkCuLaunchInfoNVX const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33435 · function

```
VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator VkCuLaunchInfoNVX const&() const
```

Границы Ctags · строки 33435–33438

```
33437 Возвращает *reinterpret_cast<const VkCuLaunchInfoNVX *>( this )
```

<a id="sym-1959059"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator VkCuLaunchInfoNVX&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33440 · function

```
VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator VkCuLaunchInfoNVX&()
```

Границы Ctags · строки 33440–33443

```
33442 Возвращает *reinterpret_cast<VkCuLaunchInfoNVX *>( this )
```

<a id="sym-1959060"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator VkCuLaunchInfoNVX const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33445 · function

```
VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator VkCuLaunchInfoNVX const*() const
```

Границы Ctags · строки 33445–33448

```
33447 Возвращает reinterpret_cast<const VkCuLaunchInfoNVX *>( this )
```

<a id="sym-1959061"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator VkCuLaunchInfoNVX*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33450 · function

```
VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator VkCuLaunchInfoNVX*()
```

Границы Ctags · строки 33450–33453

```
33452 Возвращает reinterpret_cast<VkCuLaunchInfoNVX *>( this )
```

<a id="sym-1959062"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33470 · function

```
VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, function, gridDimX, gridDimY, gridDimZ, blockDimX, blockDimY, blockDimZ, sharedMemBytes, paramCount, pParams, extraCount, pExtras . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33470–33474

```
33472 Возвращает std::tie( sType, pNext, function, gridDimX, gridDimY, gridDimZ, blockDimX, blockDimY, blockDimZ, sharedMemBytes, paramCount, pParams, extraCount, pExtras )
```

<a id="sym-1959063"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33478 · prototype

```
auto VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator <=>(CuLaunchInfoNVX const &) const
```

Явное объявление · строки 33478–33478

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959064"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33480 · function

```
bool VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator ==(CuLaunchInfoNVX const & rhs) const
```

AST · строки 33480–33490

```
33482 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
33483   Возвращает this->reflect() == rhs.reflect()
33484   Ветка препроцессора — # else
33485     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( function == rhs.function ) && ( gridDimX == rhs.gridDimX ) && ( gridDimY == rhs.gridDimY ) && ( gridDimZ == rhs.gridDimZ ) && ( blockDimX == rhs.blockDimX ) && ( blockDimY == rhs.blockDimY ) && ( blockDimZ == rhs.blockDimZ ) && ( sharedMemBytes == rhs.sharedMemBytes ) && ( paramCount == rhs.paramCount ) && ( pParams == rhs.pParams ) && ( extraCount == rhs.extraCount ) && ( pExtras == rhs.pExtras )
```

<a id="sym-1959065"></a>

## VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33492 · function

```
bool VULKAN_HPP_NAMESPACE::CuLaunchInfoNVX::operator !=(CuLaunchInfoNVX const & rhs) const
```

AST · строки 33492–33495

```
33494 Возвращает !operator==( rhs )
```

<a id="sym-1959066"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::CuModuleCreateInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33538 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::CuModuleCreateInfoNVX(size_t dataSize_={},const void * pData_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 33538–33543

```
33542 Пустое тело функции.
```

<a id="sym-1959067"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::CuModuleCreateInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33545 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::CuModuleCreateInfoNVX(CuModuleCreateInfoNVX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959068"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::CuModuleCreateInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33547 · function

```
VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::CuModuleCreateInfoNVX(VkCuModuleCreateInfoNVX const & rhs)
```

AST · строки 33547–33550

```
33548 Инициализирует — : CuModuleCreateInfoNVX( *reinterpret_cast<CuModuleCreateInfoNVX const *>( &rhs ) )
33549 Пустое тело функции.
```

<a id="sym-1959069"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::CuModuleCreateInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33554 · function

```
VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::CuModuleCreateInfoNVX(ArrayProxyNoTemporaries<const T> const & data_,const void * pNext_=nullptr)
```

AST · строки 33554–33557

```
33555 Инициализирует — : pNext( pNext_ ), dataSize( data_.size() * sizeof( T ) ), pData( data_.data() )
33556 Пустое тело функции.
```

<a id="sym-1959070"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33560 · prototype

```
CuModuleCreateInfoNVX & VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator =(CuModuleCreateInfoNVX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959071"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33563 · function

```
CuModuleCreateInfoNVX & VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator =(VkCuModuleCreateInfoNVX const & rhs)
```

Границы Ctags · строки 33563–33567

```
33565 Записывает в *this значение *reinterpret_cast<CuModuleCreateInfoNVX const *>( &rhs )
33566 Возвращает *this
```

<a id="sym-1959072"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33570 · function

```
VULKAN_HPP_CONSTEXPR_14 CuModuleCreateInfoNVX & VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::setPNext(const void * pNext_)
```

Границы Ctags · строки 33570–33574

```
33572 Записывает в pNext значение pNext_
33573 Возвращает *this
```

<a id="sym-1959073"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33576 · function

```
VULKAN_HPP_CONSTEXPR_14 CuModuleCreateInfoNVX && VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::setPNext(const void * pNext_)
```

Границы Ctags · строки 33576–33580

```
33578 Записывает в pNext значение pNext_
33579 Возвращает std::move( *this )
```

<a id="sym-1959074"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::setDataSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33582 · function

```
VULKAN_HPP_CONSTEXPR_14 CuModuleCreateInfoNVX & VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::setDataSize(size_t dataSize_)
```

Границы Ctags · строки 33582–33586

```
33584 Записывает в dataSize значение dataSize_
33585 Возвращает *this
```

<a id="sym-1959075"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::setDataSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33588 · function

```
VULKAN_HPP_CONSTEXPR_14 CuModuleCreateInfoNVX && VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::setDataSize(size_t dataSize_)
```

Границы Ctags · строки 33588–33592

```
33590 Записывает в dataSize значение dataSize_
33591 Возвращает std::move( *this )
```

<a id="sym-1959076"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::setPData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33594 · function

```
VULKAN_HPP_CONSTEXPR_14 CuModuleCreateInfoNVX & VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::setPData(const void * pData_)
```

Границы Ctags · строки 33594–33598

```
33596 Записывает в pData значение pData_
33597 Возвращает *this
```

<a id="sym-1959077"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::setPData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33600 · function

```
VULKAN_HPP_CONSTEXPR_14 CuModuleCreateInfoNVX && VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::setPData(const void * pData_)
```

Границы Ctags · строки 33600–33604

```
33602 Записывает в pData значение pData_
33603 Возвращает std::move( *this )
```

<a id="sym-1959078"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33608 · function

```
CuModuleCreateInfoNVX & VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::setData(ArrayProxyNoTemporaries<const T> const & data_)
```

Границы Ctags · строки 33608–33613

```
33610 Записывает в dataSize значение data_.size() * sizeof( T )
33611 Записывает в pData значение data_.data()
33612 Возвращает *this
```

<a id="sym-1959079"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator VkCuModuleCreateInfoNVX const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33617 · function

```
VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator VkCuModuleCreateInfoNVX const&() const
```

Границы Ctags · строки 33617–33620

```
33619 Возвращает *reinterpret_cast<const VkCuModuleCreateInfoNVX *>( this )
```

<a id="sym-1959080"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator VkCuModuleCreateInfoNVX&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33622 · function

```
VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator VkCuModuleCreateInfoNVX&()
```

Границы Ctags · строки 33622–33625

```
33624 Возвращает *reinterpret_cast<VkCuModuleCreateInfoNVX *>( this )
```

<a id="sym-1959081"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator VkCuModuleCreateInfoNVX const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33627 · function

```
VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator VkCuModuleCreateInfoNVX const*() const
```

Границы Ctags · строки 33627–33630

```
33629 Возвращает reinterpret_cast<const VkCuModuleCreateInfoNVX *>( this )
```

<a id="sym-1959082"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator VkCuModuleCreateInfoNVX*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33632 · function

```
VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator VkCuModuleCreateInfoNVX*()
```

Границы Ctags · строки 33632–33635

```
33634 Возвращает reinterpret_cast<VkCuModuleCreateInfoNVX *>( this )
```

<a id="sym-1959083"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33638 · function

```
std::tuple<StructureType const &,const void * const &,size_t const &,const void * const &> VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, dataSize, pData . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 33638–33641

```
33640 Возвращает std::tie( sType, pNext, dataSize, pData )
```

<a id="sym-1959084"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33645 · prototype

```
auto VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator <=>(CuModuleCreateInfoNVX const &) const
```

Явное объявление · строки 33645–33645

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959085"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33647 · function

```
bool VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator ==(CuModuleCreateInfoNVX const & rhs) const
```

AST · строки 33647–33654

```
33649 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
33650   Возвращает this->reflect() == rhs.reflect()
33651   Ветка препроцессора — # else
33652     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( dataSize == rhs.dataSize ) && ( pData == rhs.pData )
```

<a id="sym-1959086"></a>

## VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33656 · function

```
bool VULKAN_HPP_NAMESPACE::CuModuleCreateInfoNVX::operator !=(CuModuleCreateInfoNVX const & rhs) const
```

AST · строки 33656–33659

```
33658 Возвращает !operator==( rhs )
```

<a id="sym-1959087"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::CuModuleTexturingModeCreateInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33693 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::CuModuleTexturingModeCreateInfoNVX(Bool32 use64bitTexturing_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 33693–33697

```
33696 Пустое тело функции.
```

<a id="sym-1959088"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::CuModuleTexturingModeCreateInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33699 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::CuModuleTexturingModeCreateInfoNVX(CuModuleTexturingModeCreateInfoNVX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959089"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::CuModuleTexturingModeCreateInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33701 · function

```
VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::CuModuleTexturingModeCreateInfoNVX(VkCuModuleTexturingModeCreateInfoNVX const & rhs)
```

AST · строки 33701–33704

```
33702 Инициализирует — : CuModuleTexturingModeCreateInfoNVX( *reinterpret_cast<CuModuleTexturingModeCreateInfoNVX const *>( &rhs ) )
33703 Пустое тело функции.
```

<a id="sym-1959090"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33706 · prototype

```
CuModuleTexturingModeCreateInfoNVX & VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator =(CuModuleTexturingModeCreateInfoNVX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959091"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33709 · function

```
CuModuleTexturingModeCreateInfoNVX & VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator =(VkCuModuleTexturingModeCreateInfoNVX const & rhs)
```

Границы Ctags · строки 33709–33713

```
33711 Записывает в *this значение *reinterpret_cast<CuModuleTexturingModeCreateInfoNVX const *>( &rhs )
33712 Возвращает *this
```

<a id="sym-1959092"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33716 · function

```
VULKAN_HPP_CONSTEXPR_14 CuModuleTexturingModeCreateInfoNVX & VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::setPNext(const void * pNext_)
```

Границы Ctags · строки 33716–33720

```
33718 Записывает в pNext значение pNext_
33719 Возвращает *this
```

<a id="sym-1959093"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33722 · function

```
VULKAN_HPP_CONSTEXPR_14 CuModuleTexturingModeCreateInfoNVX && VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::setPNext(const void * pNext_)
```

Границы Ctags · строки 33722–33726

```
33724 Записывает в pNext значение pNext_
33725 Возвращает std::move( *this )
```

<a id="sym-1959094"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::setUse64bitTexturing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33728 · function

```
VULKAN_HPP_CONSTEXPR_14 CuModuleTexturingModeCreateInfoNVX & VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::setUse64bitTexturing(Bool32 use64bitTexturing_)
```

Границы Ctags · строки 33728–33732

```
33730 Записывает в use64bitTexturing значение use64bitTexturing_
33731 Возвращает *this
```

<a id="sym-1959095"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::setUse64bitTexturing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33734 · function

```
VULKAN_HPP_CONSTEXPR_14 CuModuleTexturingModeCreateInfoNVX && VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::setUse64bitTexturing(Bool32 use64bitTexturing_)
```

Границы Ctags · строки 33734–33738

```
33736 Записывает в use64bitTexturing значение use64bitTexturing_
33737 Возвращает std::move( *this )
```

<a id="sym-1959096"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator VkCuModuleTexturingModeCreateInfoNVX const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33741 · function

```
VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator VkCuModuleTexturingModeCreateInfoNVX const&() const
```

Границы Ctags · строки 33741–33744

```
33743 Возвращает *reinterpret_cast<const VkCuModuleTexturingModeCreateInfoNVX *>( this )
```

<a id="sym-1959097"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator VkCuModuleTexturingModeCreateInfoNVX&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33746 · function

```
VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator VkCuModuleTexturingModeCreateInfoNVX&()
```

Границы Ctags · строки 33746–33749

```
33748 Возвращает *reinterpret_cast<VkCuModuleTexturingModeCreateInfoNVX *>( this )
```

<a id="sym-1959098"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator VkCuModuleTexturingModeCreateInfoNVX const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33751 · function

```
VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator VkCuModuleTexturingModeCreateInfoNVX const*() const
```

Границы Ctags · строки 33751–33754

```
33753 Возвращает reinterpret_cast<const VkCuModuleTexturingModeCreateInfoNVX *>( this )
```

<a id="sym-1959099"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator VkCuModuleTexturingModeCreateInfoNVX*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33756 · function

```
VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator VkCuModuleTexturingModeCreateInfoNVX*()
```

Границы Ctags · строки 33756–33759

```
33758 Возвращает reinterpret_cast<VkCuModuleTexturingModeCreateInfoNVX *>( this )
```

<a id="sym-1959100"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33762 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, use64bitTexturing . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 33762–33765

```
33764 Возвращает std::tie( sType, pNext, use64bitTexturing )
```

<a id="sym-1959101"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33769 · prototype

```
auto VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator <=>(CuModuleTexturingModeCreateInfoNVX const &) const
```

Явное объявление · строки 33769–33769

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959102"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33771 · function

```
bool VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator ==(CuModuleTexturingModeCreateInfoNVX const & rhs) const
```

AST · строки 33771–33778

```
33773 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
33774   Возвращает this->reflect() == rhs.reflect()
33775   Ветка препроцессора — # else
33776     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( use64bitTexturing == rhs.use64bitTexturing )
```

<a id="sym-1959103"></a>

## VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33780 · function

```
bool VULKAN_HPP_NAMESPACE::CuModuleTexturingModeCreateInfoNVX::operator !=(CuModuleTexturingModeCreateInfoNVX const & rhs) const
```

AST · строки 33780–33783

```
33782 Возвращает !operator==( rhs )
```

<a id="sym-1959104"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::CudaFunctionCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33816 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::CudaFunctionCreateInfoNV(CudaModuleNV module_={},const char * pName_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 33816–33821

```
33820 Пустое тело функции.
```

<a id="sym-1959105"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::CudaFunctionCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33823 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::CudaFunctionCreateInfoNV(CudaFunctionCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959106"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::CudaFunctionCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33825 · function

```
VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::CudaFunctionCreateInfoNV(VkCudaFunctionCreateInfoNV const & rhs)
```

AST · строки 33825–33828

```
33826 Инициализирует — : CudaFunctionCreateInfoNV( *reinterpret_cast<CudaFunctionCreateInfoNV const *>( &rhs ) )
33827 Пустое тело функции.
```

<a id="sym-1959107"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33830 · prototype

```
CudaFunctionCreateInfoNV & VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator =(CudaFunctionCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959108"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33833 · function

```
CudaFunctionCreateInfoNV & VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator =(VkCudaFunctionCreateInfoNV const & rhs)
```

Границы Ctags · строки 33833–33837

```
33835 Записывает в *this значение *reinterpret_cast<CudaFunctionCreateInfoNV const *>( &rhs )
33836 Возвращает *this
```

<a id="sym-1959109"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33840 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaFunctionCreateInfoNV & VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 33840–33844

```
33842 Записывает в pNext значение pNext_
33843 Возвращает *this
```

<a id="sym-1959110"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33846 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaFunctionCreateInfoNV && VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 33846–33850

```
33848 Записывает в pNext значение pNext_
33849 Возвращает std::move( *this )
```

<a id="sym-1959111"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::setModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33852 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaFunctionCreateInfoNV & VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::setModule(CudaModuleNV module_)
```

Границы Ctags · строки 33852–33856

```
33854 Записывает в module значение module_
33855 Возвращает *this
```

<a id="sym-1959112"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::setModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33858 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaFunctionCreateInfoNV && VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::setModule(CudaModuleNV module_)
```

Границы Ctags · строки 33858–33862

```
33860 Записывает в module значение module_
33861 Возвращает std::move( *this )
```

<a id="sym-1959113"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::setPName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33864 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaFunctionCreateInfoNV & VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::setPName(const char * pName_)
```

Границы Ctags · строки 33864–33868

```
33866 Записывает в pName значение pName_
33867 Возвращает *this
```

<a id="sym-1959114"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::setPName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33870 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaFunctionCreateInfoNV && VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::setPName(const char * pName_)
```

Границы Ctags · строки 33870–33874

```
33872 Записывает в pName значение pName_
33873 Возвращает std::move( *this )
```

<a id="sym-1959115"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator VkCudaFunctionCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33877 · function

```
VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator VkCudaFunctionCreateInfoNV const&() const
```

Границы Ctags · строки 33877–33880

```
33879 Возвращает *reinterpret_cast<const VkCudaFunctionCreateInfoNV *>( this )
```

<a id="sym-1959116"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator VkCudaFunctionCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33882 · function

```
VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator VkCudaFunctionCreateInfoNV&()
```

Границы Ctags · строки 33882–33885

```
33884 Возвращает *reinterpret_cast<VkCudaFunctionCreateInfoNV *>( this )
```

<a id="sym-1959117"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator VkCudaFunctionCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33887 · function

```
VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator VkCudaFunctionCreateInfoNV const*() const
```

Границы Ctags · строки 33887–33890

```
33889 Возвращает reinterpret_cast<const VkCudaFunctionCreateInfoNV *>( this )
```

<a id="sym-1959118"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator VkCudaFunctionCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33892 · function

```
VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator VkCudaFunctionCreateInfoNV*()
```

Границы Ctags · строки 33892–33895

```
33894 Возвращает reinterpret_cast<VkCudaFunctionCreateInfoNV *>( this )
```

<a id="sym-1959119"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33898 · function

```
std::tuple<StructureType const &,const void * const &,CudaModuleNV const &,const char * const &> VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, module, pName . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 33898–33901

```
33900 Возвращает std::tie( sType, pNext, module, pName )
```

<a id="sym-1959120"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33905 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator <=>(CudaFunctionCreateInfoNV const & rhs) const
```

AST · строки 33905–33918

```
33907 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
33908   Возвращает cmp
33909 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
33910   Возвращает cmp
33911 Если ( auto cmp = module <=> rhs.module; cmp != 0 )
33912   Возвращает cmp
33913 Если ( pName != rhs.pName )
33914   Если ( auto cmp = strcmp( pName, rhs.pName ); cmp != 0 )
33915     Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
33917 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1959121"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33921 · function

```
bool VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator ==(CudaFunctionCreateInfoNV const & rhs) const
```

AST · строки 33921–33924

```
33923 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( module == rhs.module ) && ( ( pName == rhs.pName ) || ( strcmp( pName, rhs.pName ) == 0 ) )
```

<a id="sym-1959122"></a>

## VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33926 · function

```
bool VULKAN_HPP_NAMESPACE::CudaFunctionCreateInfoNV::operator !=(CudaFunctionCreateInfoNV const & rhs) const
```

AST · строки 33926–33929

```
33928 Возвращает !operator==( rhs )
```

<a id="sym-1959123"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::CudaLaunchInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33963 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::CudaLaunchInfoNV(CudaFunctionNV function_={},uint32_t gridDimX_={},uint32_t gridDimY_={},uint32_t gridDimZ_={},uint32_t blockDimX_={},uint32_t blockDimY_={},uint32_t blockDimZ_={},uint32_t sharedMemBytes_={},size_t paramCount_={},const void * const * pParams_={},size_t extraCount_={},const void * const * pExtras_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 33963–33990

```
33989 Пустое тело функции.
```

<a id="sym-1959124"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::CudaLaunchInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33992 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::CudaLaunchInfoNV(CudaLaunchInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959125"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::CudaLaunchInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33994 · function

```
VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::CudaLaunchInfoNV(VkCudaLaunchInfoNV const & rhs)
```

AST · строки 33994–33994

```
33994 Инициализирует — : CudaLaunchInfoNV( *reinterpret_cast<CudaLaunchInfoNV const *>( &rhs ) )
33994 Пустое тело функции.
```

<a id="sym-1959126"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::CudaLaunchInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 33997 · function

```
VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::CudaLaunchInfoNV(CudaFunctionNV function_,uint32_t gridDimX_,uint32_t gridDimY_,uint32_t gridDimZ_,uint32_t blockDimX_,uint32_t blockDimY_,uint32_t blockDimZ_,uint32_t sharedMemBytes_,ArrayProxyNoTemporaries<const void * const> const & params_,ArrayProxyNoTemporaries<const void * const> const & extras_={},const void * pNext_=nullptr)
```

AST · строки 33997–34022

```
34008 Инициализирует — : pNext( pNext_ ) , function( function_ ) , gridDimX( gridDimX_ ) , gridDimY( gridDimY_ ) , gridDimZ( gridDimZ_ ) , blockDimX( blockDimX_ ) , blockDimY( blockDimY_ ) , blockDimZ( blockDimZ_ ) , sharedMemBytes( sharedMemBytes_ ) , paramCount( params_.size() ) , pParams( params_.data() ) , extraCount( extras_.size() ) , pExtras( extras_.data() )
34021 Пустое тело функции.
```

<a id="sym-1959127"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34025 · prototype

```
CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator =(CudaLaunchInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959128"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34028 · function

```
CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator =(VkCudaLaunchInfoNV const & rhs)
```

Границы Ctags · строки 34028–34032

```
34030 Записывает в *this значение *reinterpret_cast<CudaLaunchInfoNV const *>( &rhs )
34031 Возвращает *this
```

<a id="sym-1959129"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34035 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 34035–34039

```
34037 Записывает в pNext значение pNext_
34038 Возвращает *this
```

<a id="sym-1959130"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34041 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV && VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 34041–34045

```
34043 Записывает в pNext значение pNext_
34044 Возвращает std::move( *this )
```

<a id="sym-1959131"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setFunction

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34047 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setFunction(CudaFunctionNV function_)
```

Границы Ctags · строки 34047–34051

```
34049 Записывает в function значение function_
34050 Возвращает *this
```

<a id="sym-1959132"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setFunction

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34053 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV && VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setFunction(CudaFunctionNV function_)
```

Границы Ctags · строки 34053–34057

```
34055 Записывает в function значение function_
34056 Возвращает std::move( *this )
```

<a id="sym-1959133"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setGridDimX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34059 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setGridDimX(uint32_t gridDimX_)
```

Границы Ctags · строки 34059–34063

```
34061 Записывает в gridDimX значение gridDimX_
34062 Возвращает *this
```

<a id="sym-1959134"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setGridDimX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34065 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV && VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setGridDimX(uint32_t gridDimX_)
```

Границы Ctags · строки 34065–34069

```
34067 Записывает в gridDimX значение gridDimX_
34068 Возвращает std::move( *this )
```

<a id="sym-1959135"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setGridDimY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34071 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setGridDimY(uint32_t gridDimY_)
```

Границы Ctags · строки 34071–34075

```
34073 Записывает в gridDimY значение gridDimY_
34074 Возвращает *this
```

<a id="sym-1959136"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setGridDimY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34077 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV && VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setGridDimY(uint32_t gridDimY_)
```

Границы Ctags · строки 34077–34081

```
34079 Записывает в gridDimY значение gridDimY_
34080 Возвращает std::move( *this )
```

<a id="sym-1959137"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setGridDimZ

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34083 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setGridDimZ(uint32_t gridDimZ_)
```

Границы Ctags · строки 34083–34087

```
34085 Записывает в gridDimZ значение gridDimZ_
34086 Возвращает *this
```

<a id="sym-1959138"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setGridDimZ

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34089 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV && VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setGridDimZ(uint32_t gridDimZ_)
```

Границы Ctags · строки 34089–34093

```
34091 Записывает в gridDimZ значение gridDimZ_
34092 Возвращает std::move( *this )
```

<a id="sym-1959139"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setBlockDimX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34095 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setBlockDimX(uint32_t blockDimX_)
```

Границы Ctags · строки 34095–34099

```
34097 Записывает в blockDimX значение blockDimX_
34098 Возвращает *this
```

<a id="sym-1959140"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setBlockDimX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34101 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV && VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setBlockDimX(uint32_t blockDimX_)
```

Границы Ctags · строки 34101–34105

```
34103 Записывает в blockDimX значение blockDimX_
34104 Возвращает std::move( *this )
```

<a id="sym-1959141"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setBlockDimY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34107 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setBlockDimY(uint32_t blockDimY_)
```

Границы Ctags · строки 34107–34111

```
34109 Записывает в blockDimY значение blockDimY_
34110 Возвращает *this
```

<a id="sym-1959142"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setBlockDimY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34113 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV && VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setBlockDimY(uint32_t blockDimY_)
```

Границы Ctags · строки 34113–34117

```
34115 Записывает в blockDimY значение blockDimY_
34116 Возвращает std::move( *this )
```

<a id="sym-1959143"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setBlockDimZ

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34119 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setBlockDimZ(uint32_t blockDimZ_)
```

Границы Ctags · строки 34119–34123

```
34121 Записывает в blockDimZ значение blockDimZ_
34122 Возвращает *this
```

<a id="sym-1959144"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setBlockDimZ

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34125 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV && VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setBlockDimZ(uint32_t blockDimZ_)
```

Границы Ctags · строки 34125–34129

```
34127 Записывает в blockDimZ значение blockDimZ_
34128 Возвращает std::move( *this )
```

<a id="sym-1959145"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setSharedMemBytes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34131 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setSharedMemBytes(uint32_t sharedMemBytes_)
```

Границы Ctags · строки 34131–34135

```
34133 Записывает в sharedMemBytes значение sharedMemBytes_
34134 Возвращает *this
```

<a id="sym-1959146"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setSharedMemBytes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34137 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV && VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setSharedMemBytes(uint32_t sharedMemBytes_)
```

Границы Ctags · строки 34137–34141

```
34139 Записывает в sharedMemBytes значение sharedMemBytes_
34140 Возвращает std::move( *this )
```

<a id="sym-1959147"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setParamCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34143 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setParamCount(size_t paramCount_)
```

Границы Ctags · строки 34143–34147

```
34145 Записывает в paramCount значение paramCount_
34146 Возвращает *this
```

<a id="sym-1959148"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setParamCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34149 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV && VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setParamCount(size_t paramCount_)
```

Границы Ctags · строки 34149–34153

```
34151 Записывает в paramCount значение paramCount_
34152 Возвращает std::move( *this )
```

<a id="sym-1959149"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setPParams

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34155 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setPParams(const void * const * pParams_)
```

Границы Ctags · строки 34155–34159

```
34157 Записывает в pParams значение pParams_
34158 Возвращает *this
```

<a id="sym-1959150"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setPParams

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34161 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV && VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setPParams(const void * const * pParams_)
```

Границы Ctags · строки 34161–34165

```
34163 Записывает в pParams значение pParams_
34164 Возвращает std::move( *this )
```

<a id="sym-1959151"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setParams

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34168 · function

```
CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setParams(ArrayProxyNoTemporaries<const void * const> const & params_)
```

Границы Ctags · строки 34168–34173

```
34170 Записывает в paramCount значение params_.size()
34171 Записывает в pParams значение params_.data()
34172 Возвращает *this
```

<a id="sym-1959152"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setExtraCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34176 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setExtraCount(size_t extraCount_)
```

Границы Ctags · строки 34176–34180

```
34178 Записывает в extraCount значение extraCount_
34179 Возвращает *this
```

<a id="sym-1959153"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setExtraCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34182 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV && VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setExtraCount(size_t extraCount_)
```

Границы Ctags · строки 34182–34186

```
34184 Записывает в extraCount значение extraCount_
34185 Возвращает std::move( *this )
```

<a id="sym-1959154"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setPExtras

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34188 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setPExtras(const void * const * pExtras_)
```

Границы Ctags · строки 34188–34192

```
34190 Записывает в pExtras значение pExtras_
34191 Возвращает *this
```

<a id="sym-1959155"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setPExtras

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34194 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaLaunchInfoNV && VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setPExtras(const void * const * pExtras_)
```

Границы Ctags · строки 34194–34198

```
34196 Записывает в pExtras значение pExtras_
34197 Возвращает std::move( *this )
```

<a id="sym-1959156"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setExtras

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34201 · function

```
CudaLaunchInfoNV & VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::setExtras(ArrayProxyNoTemporaries<const void * const> const & extras_)
```

Границы Ctags · строки 34201–34206

```
34203 Записывает в extraCount значение extras_.size()
34204 Записывает в pExtras значение extras_.data()
34205 Возвращает *this
```

<a id="sym-1959157"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator VkCudaLaunchInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34210 · function

```
VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator VkCudaLaunchInfoNV const&() const
```

Границы Ctags · строки 34210–34213

```
34212 Возвращает *reinterpret_cast<const VkCudaLaunchInfoNV *>( this )
```

<a id="sym-1959158"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator VkCudaLaunchInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34215 · function

```
VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator VkCudaLaunchInfoNV&()
```

Границы Ctags · строки 34215–34218

```
34217 Возвращает *reinterpret_cast<VkCudaLaunchInfoNV *>( this )
```

<a id="sym-1959159"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator VkCudaLaunchInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34220 · function

```
VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator VkCudaLaunchInfoNV const*() const
```

Границы Ctags · строки 34220–34223

```
34222 Возвращает reinterpret_cast<const VkCudaLaunchInfoNV *>( this )
```

<a id="sym-1959160"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator VkCudaLaunchInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34225 · function

```
VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator VkCudaLaunchInfoNV*()
```

Границы Ctags · строки 34225–34228

```
34227 Возвращает reinterpret_cast<VkCudaLaunchInfoNV *>( this )
```

<a id="sym-1959161"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34245 · function

```
VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, function, gridDimX, gridDimY, gridDimZ, blockDimX, blockDimY, blockDimZ, sharedMemBytes, paramCount, pParams, extraCount, pExtras . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34245–34249

```
34247 Возвращает std::tie( sType, pNext, function, gridDimX, gridDimY, gridDimZ, blockDimX, blockDimY, blockDimZ, sharedMemBytes, paramCount, pParams, extraCount, pExtras )
```

<a id="sym-1959162"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34253 · prototype

```
auto VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator <=>(CudaLaunchInfoNV const &) const
```

Явное объявление · строки 34253–34253

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959163"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34255 · function

```
bool VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator ==(CudaLaunchInfoNV const & rhs) const
```

AST · строки 34255–34265

```
34257 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
34258   Возвращает this->reflect() == rhs.reflect()
34259   Ветка препроцессора — # else
34260     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( function == rhs.function ) && ( gridDimX == rhs.gridDimX ) && ( gridDimY == rhs.gridDimY ) && ( gridDimZ == rhs.gridDimZ ) && ( blockDimX == rhs.blockDimX ) && ( blockDimY == rhs.blockDimY ) && ( blockDimZ == rhs.blockDimZ ) && ( sharedMemBytes == rhs.sharedMemBytes ) && ( paramCount == rhs.paramCount ) && ( pParams == rhs.pParams ) && ( extraCount == rhs.extraCount ) && ( pExtras == rhs.pExtras )
```

<a id="sym-1959164"></a>

## VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34267 · function

```
bool VULKAN_HPP_NAMESPACE::CudaLaunchInfoNV::operator !=(CudaLaunchInfoNV const & rhs) const
```

AST · строки 34267–34270

```
34269 Возвращает !operator==( rhs )
```

<a id="sym-1959165"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::CudaModuleCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34315 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::CudaModuleCreateInfoNV(size_t dataSize_={},const void * pData_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 34315–34320

```
34319 Пустое тело функции.
```

<a id="sym-1959166"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::CudaModuleCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34322 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::CudaModuleCreateInfoNV(CudaModuleCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959167"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::CudaModuleCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34324 · function

```
VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::CudaModuleCreateInfoNV(VkCudaModuleCreateInfoNV const & rhs)
```

AST · строки 34324–34327

```
34325 Инициализирует — : CudaModuleCreateInfoNV( *reinterpret_cast<CudaModuleCreateInfoNV const *>( &rhs ) )
34326 Пустое тело функции.
```

<a id="sym-1959168"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::CudaModuleCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34331 · function

```
VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::CudaModuleCreateInfoNV(ArrayProxyNoTemporaries<const T> const & data_,const void * pNext_=nullptr)
```

AST · строки 34331–34334

```
34332 Инициализирует — : pNext( pNext_ ), dataSize( data_.size() * sizeof( T ) ), pData( data_.data() )
34333 Пустое тело функции.
```

<a id="sym-1959169"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34337 · prototype

```
CudaModuleCreateInfoNV & VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator =(CudaModuleCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959170"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34340 · function

```
CudaModuleCreateInfoNV & VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator =(VkCudaModuleCreateInfoNV const & rhs)
```

Границы Ctags · строки 34340–34344

```
34342 Записывает в *this значение *reinterpret_cast<CudaModuleCreateInfoNV const *>( &rhs )
34343 Возвращает *this
```

<a id="sym-1959171"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34347 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaModuleCreateInfoNV & VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 34347–34351

```
34349 Записывает в pNext значение pNext_
34350 Возвращает *this
```

<a id="sym-1959172"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34353 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaModuleCreateInfoNV && VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 34353–34357

```
34355 Записывает в pNext значение pNext_
34356 Возвращает std::move( *this )
```

<a id="sym-1959173"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::setDataSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34359 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaModuleCreateInfoNV & VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::setDataSize(size_t dataSize_)
```

Границы Ctags · строки 34359–34363

```
34361 Записывает в dataSize значение dataSize_
34362 Возвращает *this
```

<a id="sym-1959174"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::setDataSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34365 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaModuleCreateInfoNV && VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::setDataSize(size_t dataSize_)
```

Границы Ctags · строки 34365–34369

```
34367 Записывает в dataSize значение dataSize_
34368 Возвращает std::move( *this )
```

<a id="sym-1959175"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::setPData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34371 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaModuleCreateInfoNV & VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::setPData(const void * pData_)
```

Границы Ctags · строки 34371–34375

```
34373 Записывает в pData значение pData_
34374 Возвращает *this
```

<a id="sym-1959176"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::setPData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34377 · function

```
VULKAN_HPP_CONSTEXPR_14 CudaModuleCreateInfoNV && VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::setPData(const void * pData_)
```

Границы Ctags · строки 34377–34381

```
34379 Записывает в pData значение pData_
34380 Возвращает std::move( *this )
```

<a id="sym-1959177"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34385 · function

```
CudaModuleCreateInfoNV & VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::setData(ArrayProxyNoTemporaries<const T> const & data_)
```

Границы Ctags · строки 34385–34390

```
34387 Записывает в dataSize значение data_.size() * sizeof( T )
34388 Записывает в pData значение data_.data()
34389 Возвращает *this
```

<a id="sym-1959178"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator VkCudaModuleCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34394 · function

```
VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator VkCudaModuleCreateInfoNV const&() const
```

Границы Ctags · строки 34394–34397

```
34396 Возвращает *reinterpret_cast<const VkCudaModuleCreateInfoNV *>( this )
```

<a id="sym-1959179"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator VkCudaModuleCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34399 · function

```
VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator VkCudaModuleCreateInfoNV&()
```

Границы Ctags · строки 34399–34402

```
34401 Возвращает *reinterpret_cast<VkCudaModuleCreateInfoNV *>( this )
```

<a id="sym-1959180"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator VkCudaModuleCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34404 · function

```
VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator VkCudaModuleCreateInfoNV const*() const
```

Границы Ctags · строки 34404–34407

```
34406 Возвращает reinterpret_cast<const VkCudaModuleCreateInfoNV *>( this )
```

<a id="sym-1959181"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator VkCudaModuleCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34409 · function

```
VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator VkCudaModuleCreateInfoNV*()
```

Границы Ctags · строки 34409–34412

```
34411 Возвращает reinterpret_cast<VkCudaModuleCreateInfoNV *>( this )
```

<a id="sym-1959182"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34415 · function

```
std::tuple<StructureType const &,const void * const &,size_t const &,const void * const &> VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, dataSize, pData . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 34415–34418

```
34417 Возвращает std::tie( sType, pNext, dataSize, pData )
```

<a id="sym-1959183"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34422 · prototype

```
auto VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator <=>(CudaModuleCreateInfoNV const &) const
```

Явное объявление · строки 34422–34422

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959184"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34424 · function

```
bool VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator ==(CudaModuleCreateInfoNV const & rhs) const
```

AST · строки 34424–34431

```
34426 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
34427   Возвращает this->reflect() == rhs.reflect()
34428   Ветка препроцессора — # else
34429     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( dataSize == rhs.dataSize ) && ( pData == rhs.pData )
```

<a id="sym-1959185"></a>

## VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34433 · function

```
bool VULKAN_HPP_NAMESPACE::CudaModuleCreateInfoNV::operator !=(CudaModuleCreateInfoNV const & rhs) const
```

AST · строки 34433–34436

```
34435 Возвращает !operator==( rhs )
```

<a id="sym-1959186"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::CustomResolveCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34470 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::CustomResolveCreateInfoEXT(Bool32 customResolve_={},uint32_t colorAttachmentCount_={},const Format * pColorAttachmentFormats_={},Format depthAttachmentFormat_=Format::eUndefined,Format stencilAttachmentFormat_=Format::eUndefined,const void * pNext_=nullptr)
```

Границы Ctags · строки 34470–34483

```
34482 Пустое тело функции.
```

<a id="sym-1959187"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::CustomResolveCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34485 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::CustomResolveCreateInfoEXT(CustomResolveCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959188"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::CustomResolveCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34487 · function

```
VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::CustomResolveCreateInfoEXT(VkCustomResolveCreateInfoEXT const & rhs)
```

AST · строки 34487–34490

```
34488 Инициализирует — : CustomResolveCreateInfoEXT( *reinterpret_cast<CustomResolveCreateInfoEXT const *>( &rhs ) )
34489 Пустое тело функции.
```

<a id="sym-1959189"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::CustomResolveCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34493 · function

```
VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::CustomResolveCreateInfoEXT(Bool32 customResolve_,ArrayProxyNoTemporaries<const Format> const & colorAttachmentFormats_,Format depthAttachmentFormat_=Format::eUndefined,Format stencilAttachmentFormat_=Format::eUndefined,const void * pNext_=nullptr)
```

AST · строки 34493–34505

```
34498 Инициализирует — : pNext( pNext_ ) , customResolve( customResolve_ ) , colorAttachmentCount( static_cast<uint32_t>( colorAttachmentFormats_.size() ) ) , pColorAttachmentFormats( colorAttachmentFormats_.data() ) , depthAttachmentFormat( depthAttachmentFormat_ ) , stencilAttachmentFormat( stencilAttachmentFormat_ )
34504 Пустое тело функции.
```

<a id="sym-1959190"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34508 · prototype

```
CustomResolveCreateInfoEXT & VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator =(CustomResolveCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959191"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34511 · function

```
CustomResolveCreateInfoEXT & VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator =(VkCustomResolveCreateInfoEXT const & rhs)
```

Границы Ctags · строки 34511–34515

```
34513 Записывает в *this значение *reinterpret_cast<CustomResolveCreateInfoEXT const *>( &rhs )
34514 Возвращает *this
```

<a id="sym-1959192"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34518 · function

```
VULKAN_HPP_CONSTEXPR_14 CustomResolveCreateInfoEXT & VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 34518–34522

```
34520 Записывает в pNext значение pNext_
34521 Возвращает *this
```

<a id="sym-1959193"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34524 · function

```
VULKAN_HPP_CONSTEXPR_14 CustomResolveCreateInfoEXT && VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 34524–34528

```
34526 Записывает в pNext значение pNext_
34527 Возвращает std::move( *this )
```

<a id="sym-1959194"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setCustomResolve

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34530 · function

```
VULKAN_HPP_CONSTEXPR_14 CustomResolveCreateInfoEXT & VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setCustomResolve(Bool32 customResolve_)
```

Границы Ctags · строки 34530–34534

```
34532 Записывает в customResolve значение customResolve_
34533 Возвращает *this
```

<a id="sym-1959195"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setCustomResolve

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34536 · function

```
VULKAN_HPP_CONSTEXPR_14 CustomResolveCreateInfoEXT && VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setCustomResolve(Bool32 customResolve_)
```

Границы Ctags · строки 34536–34540

```
34538 Записывает в customResolve значение customResolve_
34539 Возвращает std::move( *this )
```

<a id="sym-1959196"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setColorAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34542 · function

```
VULKAN_HPP_CONSTEXPR_14 CustomResolveCreateInfoEXT & VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setColorAttachmentCount(uint32_t colorAttachmentCount_)
```

Границы Ctags · строки 34542–34546

```
34544 Записывает в colorAttachmentCount значение colorAttachmentCount_
34545 Возвращает *this
```

<a id="sym-1959197"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setColorAttachmentCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34548 · function

```
VULKAN_HPP_CONSTEXPR_14 CustomResolveCreateInfoEXT && VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setColorAttachmentCount(uint32_t colorAttachmentCount_)
```

Границы Ctags · строки 34548–34552

```
34550 Записывает в colorAttachmentCount значение colorAttachmentCount_
34551 Возвращает std::move( *this )
```

<a id="sym-1959198"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setPColorAttachmentFormats

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34554 · function

```
VULKAN_HPP_CONSTEXPR_14 CustomResolveCreateInfoEXT & VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setPColorAttachmentFormats(const Format * pColorAttachmentFormats_)
```

Границы Ctags · строки 34554–34558

```
34556 Записывает в pColorAttachmentFormats значение pColorAttachmentFormats_
34557 Возвращает *this
```

<a id="sym-1959199"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setPColorAttachmentFormats

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34560 · function

```
VULKAN_HPP_CONSTEXPR_14 CustomResolveCreateInfoEXT && VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setPColorAttachmentFormats(const Format * pColorAttachmentFormats_)
```

Границы Ctags · строки 34560–34564

```
34562 Записывает в pColorAttachmentFormats значение pColorAttachmentFormats_
34563 Возвращает std::move( *this )
```

<a id="sym-1959200"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setColorAttachmentFormats

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34567 · function

```
CustomResolveCreateInfoEXT & VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setColorAttachmentFormats(ArrayProxyNoTemporaries<const Format> const & colorAttachmentFormats_)
```

Границы Ctags · строки 34567–34572

```
34569 Записывает в colorAttachmentCount значение static_cast<uint32_t>( colorAttachmentFormats_.size() )
34570 Записывает в pColorAttachmentFormats значение colorAttachmentFormats_.data()
34571 Возвращает *this
```

<a id="sym-1959201"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setDepthAttachmentFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34575 · function

```
VULKAN_HPP_CONSTEXPR_14 CustomResolveCreateInfoEXT & VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setDepthAttachmentFormat(Format depthAttachmentFormat_)
```

Границы Ctags · строки 34575–34579

```
34577 Записывает в depthAttachmentFormat значение depthAttachmentFormat_
34578 Возвращает *this
```

<a id="sym-1959202"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setDepthAttachmentFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34581 · function

```
VULKAN_HPP_CONSTEXPR_14 CustomResolveCreateInfoEXT && VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setDepthAttachmentFormat(Format depthAttachmentFormat_)
```

Границы Ctags · строки 34581–34585

```
34583 Записывает в depthAttachmentFormat значение depthAttachmentFormat_
34584 Возвращает std::move( *this )
```

<a id="sym-1959203"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setStencilAttachmentFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34587 · function

```
VULKAN_HPP_CONSTEXPR_14 CustomResolveCreateInfoEXT & VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setStencilAttachmentFormat(Format stencilAttachmentFormat_)
```

Границы Ctags · строки 34587–34591

```
34589 Записывает в stencilAttachmentFormat значение stencilAttachmentFormat_
34590 Возвращает *this
```

<a id="sym-1959204"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setStencilAttachmentFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34593 · function

```
VULKAN_HPP_CONSTEXPR_14 CustomResolveCreateInfoEXT && VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::setStencilAttachmentFormat(Format stencilAttachmentFormat_)
```

Границы Ctags · строки 34593–34597

```
34595 Записывает в stencilAttachmentFormat значение stencilAttachmentFormat_
34596 Возвращает std::move( *this )
```

<a id="sym-1959205"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator VkCustomResolveCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34600 · function

```
VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator VkCustomResolveCreateInfoEXT const&() const
```

Границы Ctags · строки 34600–34603

```
34602 Возвращает *reinterpret_cast<const VkCustomResolveCreateInfoEXT *>( this )
```

<a id="sym-1959206"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator VkCustomResolveCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34605 · function

```
VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator VkCustomResolveCreateInfoEXT&()
```

Границы Ctags · строки 34605–34608

```
34607 Возвращает *reinterpret_cast<VkCustomResolveCreateInfoEXT *>( this )
```

<a id="sym-1959207"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator VkCustomResolveCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34610 · function

```
VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator VkCustomResolveCreateInfoEXT const*() const
```

Границы Ctags · строки 34610–34613

```
34612 Возвращает reinterpret_cast<const VkCustomResolveCreateInfoEXT *>( this )
```

<a id="sym-1959208"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator VkCustomResolveCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34615 · function

```
VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator VkCustomResolveCreateInfoEXT*()
```

Границы Ctags · строки 34615–34618

```
34617 Возвращает reinterpret_cast<VkCustomResolveCreateInfoEXT *>( this )
```

<a id="sym-1959209"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34622 · function

```
VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, customResolve, colorAttachmentCount, pColorAttachmentFormats, depthAttachmentFormat, stencilAttachmentFormat . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34622–34625

```
34624 Возвращает std::tie( sType, pNext, customResolve, colorAttachmentCount, pColorAttachmentFormats, depthAttachmentFormat, stencilAttachmentFormat )
```

<a id="sym-1959210"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34629 · prototype

```
auto VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator <=>(CustomResolveCreateInfoEXT const &) const
```

Явное объявление · строки 34629–34629

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959211"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34631 · function

```
bool VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator ==(CustomResolveCreateInfoEXT const & rhs) const
```

AST · строки 34631–34640

```
34633 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
34634   Возвращает this->reflect() == rhs.reflect()
34635   Ветка препроцессора — # else
34636     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( customResolve == rhs.customResolve ) && ( colorAttachmentCount == rhs.colorAttachmentCount ) && ( pColorAttachmentFormats == rhs.pColorAttachmentFormats ) && ( depthAttachmentFormat == rhs.depthAttachmentFormat ) && ( stencilAttachmentFormat == rhs.stencilAttachmentFormat )
```

<a id="sym-1959212"></a>

## VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34642 · function

```
bool VULKAN_HPP_NAMESPACE::CustomResolveCreateInfoEXT::operator !=(CustomResolveCreateInfoEXT const & rhs) const
```

AST · строки 34642–34645

```
34644 Возвращает !operator==( rhs )
```

<a id="sym-1959213"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::D3D12FenceSubmitInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34682 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::D3D12FenceSubmitInfoKHR(uint32_t waitSemaphoreValuesCount_={},const uint64_t * pWaitSemaphoreValues_={},uint32_t signalSemaphoreValuesCount_={},const uint64_t * pSignalSemaphoreValues_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 34682–34693

```
34692 Пустое тело функции.
```

<a id="sym-1959214"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::D3D12FenceSubmitInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34695 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::D3D12FenceSubmitInfoKHR(D3D12FenceSubmitInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959215"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::D3D12FenceSubmitInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34697 · function

```
VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::D3D12FenceSubmitInfoKHR(VkD3D12FenceSubmitInfoKHR const & rhs)
```

AST · строки 34697–34700

```
34698 Инициализирует — : D3D12FenceSubmitInfoKHR( *reinterpret_cast<D3D12FenceSubmitInfoKHR const *>( &rhs ) )
34699 Пустое тело функции.
```

<a id="sym-1959216"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::D3D12FenceSubmitInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34703 · function

```
VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::D3D12FenceSubmitInfoKHR(ArrayProxyNoTemporaries<const uint64_t> const & waitSemaphoreValues_,ArrayProxyNoTemporaries<const uint64_t> const & signalSemaphoreValues_={},const void * pNext_=nullptr)
```

AST · строки 34703–34712

```
34706 Инициализирует — : pNext( pNext_ ) , waitSemaphoreValuesCount( static_cast<uint32_t>( waitSemaphoreValues_.size() ) ) , pWaitSemaphoreValues( waitSemaphoreValues_.data() ) , signalSemaphoreValuesCount( static_cast<uint32_t>( signalSemaphoreValues_.size() ) ) , pSignalSemaphoreValues( signalSemaphoreValues_.data() )
34711 Пустое тело функции.
```

<a id="sym-1959217"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34715 · prototype

```
D3D12FenceSubmitInfoKHR & VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator =(D3D12FenceSubmitInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959218"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34718 · function

```
D3D12FenceSubmitInfoKHR & VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator =(VkD3D12FenceSubmitInfoKHR const & rhs)
```

Границы Ctags · строки 34718–34722

```
34720 Записывает в *this значение *reinterpret_cast<D3D12FenceSubmitInfoKHR const *>( &rhs )
34721 Возвращает *this
```

<a id="sym-1959219"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34725 · function

```
VULKAN_HPP_CONSTEXPR_14 D3D12FenceSubmitInfoKHR & VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 34725–34729

```
34727 Записывает в pNext значение pNext_
34728 Возвращает *this
```

<a id="sym-1959220"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34731 · function

```
VULKAN_HPP_CONSTEXPR_14 D3D12FenceSubmitInfoKHR && VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 34731–34735

```
34733 Записывает в pNext значение pNext_
34734 Возвращает std::move( *this )
```

<a id="sym-1959221"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setWaitSemaphoreValuesCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34737 · function

```
VULKAN_HPP_CONSTEXPR_14 D3D12FenceSubmitInfoKHR & VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setWaitSemaphoreValuesCount(uint32_t waitSemaphoreValuesCount_)
```

Границы Ctags · строки 34737–34741

```
34739 Записывает в waitSemaphoreValuesCount значение waitSemaphoreValuesCount_
34740 Возвращает *this
```

<a id="sym-1959222"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setWaitSemaphoreValuesCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34743 · function

```
VULKAN_HPP_CONSTEXPR_14 D3D12FenceSubmitInfoKHR && VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setWaitSemaphoreValuesCount(uint32_t waitSemaphoreValuesCount_)
```

Границы Ctags · строки 34743–34747

```
34745 Записывает в waitSemaphoreValuesCount значение waitSemaphoreValuesCount_
34746 Возвращает std::move( *this )
```

<a id="sym-1959223"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setPWaitSemaphoreValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34749 · function

```
VULKAN_HPP_CONSTEXPR_14 D3D12FenceSubmitInfoKHR & VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setPWaitSemaphoreValues(const uint64_t * pWaitSemaphoreValues_)
```

Границы Ctags · строки 34749–34753

```
34751 Записывает в pWaitSemaphoreValues значение pWaitSemaphoreValues_
34752 Возвращает *this
```

<a id="sym-1959224"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setPWaitSemaphoreValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34755 · function

```
VULKAN_HPP_CONSTEXPR_14 D3D12FenceSubmitInfoKHR && VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setPWaitSemaphoreValues(const uint64_t * pWaitSemaphoreValues_)
```

Границы Ctags · строки 34755–34759

```
34757 Записывает в pWaitSemaphoreValues значение pWaitSemaphoreValues_
34758 Возвращает std::move( *this )
```

<a id="sym-1959225"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setWaitSemaphoreValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34762 · function

```
D3D12FenceSubmitInfoKHR & VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setWaitSemaphoreValues(ArrayProxyNoTemporaries<const uint64_t> const & waitSemaphoreValues_)
```

Границы Ctags · строки 34762–34767

```
34764 Записывает в waitSemaphoreValuesCount значение static_cast<uint32_t>( waitSemaphoreValues_.size() )
34765 Записывает в pWaitSemaphoreValues значение waitSemaphoreValues_.data()
34766 Возвращает *this
```

<a id="sym-1959226"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setSignalSemaphoreValuesCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34770 · function

```
VULKAN_HPP_CONSTEXPR_14 D3D12FenceSubmitInfoKHR & VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setSignalSemaphoreValuesCount(uint32_t signalSemaphoreValuesCount_)
```

Границы Ctags · строки 34770–34774

```
34772 Записывает в signalSemaphoreValuesCount значение signalSemaphoreValuesCount_
34773 Возвращает *this
```

<a id="sym-1959227"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setSignalSemaphoreValuesCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34776 · function

```
VULKAN_HPP_CONSTEXPR_14 D3D12FenceSubmitInfoKHR && VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setSignalSemaphoreValuesCount(uint32_t signalSemaphoreValuesCount_)
```

Границы Ctags · строки 34776–34780

```
34778 Записывает в signalSemaphoreValuesCount значение signalSemaphoreValuesCount_
34779 Возвращает std::move( *this )
```

<a id="sym-1959228"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setPSignalSemaphoreValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34782 · function

```
VULKAN_HPP_CONSTEXPR_14 D3D12FenceSubmitInfoKHR & VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setPSignalSemaphoreValues(const uint64_t * pSignalSemaphoreValues_)
```

Границы Ctags · строки 34782–34786

```
34784 Записывает в pSignalSemaphoreValues значение pSignalSemaphoreValues_
34785 Возвращает *this
```

<a id="sym-1959229"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setPSignalSemaphoreValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34788 · function

```
VULKAN_HPP_CONSTEXPR_14 D3D12FenceSubmitInfoKHR && VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setPSignalSemaphoreValues(const uint64_t * pSignalSemaphoreValues_)
```

Границы Ctags · строки 34788–34792

```
34790 Записывает в pSignalSemaphoreValues значение pSignalSemaphoreValues_
34791 Возвращает std::move( *this )
```

<a id="sym-1959230"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setSignalSemaphoreValues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34795 · function

```
D3D12FenceSubmitInfoKHR & VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::setSignalSemaphoreValues(ArrayProxyNoTemporaries<const uint64_t> const & signalSemaphoreValues_)
```

Границы Ctags · строки 34795–34800

```
34797 Записывает в signalSemaphoreValuesCount значение static_cast<uint32_t>( signalSemaphoreValues_.size() )
34798 Записывает в pSignalSemaphoreValues значение signalSemaphoreValues_.data()
34799 Возвращает *this
```

<a id="sym-1959231"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator VkD3D12FenceSubmitInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34804 · function

```
VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator VkD3D12FenceSubmitInfoKHR const&() const
```

Границы Ctags · строки 34804–34807

```
34806 Возвращает *reinterpret_cast<const VkD3D12FenceSubmitInfoKHR *>( this )
```

<a id="sym-1959232"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator VkD3D12FenceSubmitInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34809 · function

```
VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator VkD3D12FenceSubmitInfoKHR&()
```

Границы Ctags · строки 34809–34812

```
34811 Возвращает *reinterpret_cast<VkD3D12FenceSubmitInfoKHR *>( this )
```

<a id="sym-1959233"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator VkD3D12FenceSubmitInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34814 · function

```
VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator VkD3D12FenceSubmitInfoKHR const*() const
```

Границы Ctags · строки 34814–34817

```
34816 Возвращает reinterpret_cast<const VkD3D12FenceSubmitInfoKHR *>( this )
```

<a id="sym-1959234"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator VkD3D12FenceSubmitInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34819 · function

```
VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator VkD3D12FenceSubmitInfoKHR*()
```

Границы Ctags · строки 34819–34822

```
34821 Возвращает reinterpret_cast<VkD3D12FenceSubmitInfoKHR *>( this )
```

<a id="sym-1959235"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34826 · function

```
VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, waitSemaphoreValuesCount, pWaitSemaphoreValues, signalSemaphoreValuesCount, pSignalSemaphoreValues . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34826–34829

```
34828 Возвращает std::tie( sType, pNext, waitSemaphoreValuesCount, pWaitSemaphoreValues, signalSemaphoreValuesCount, pSignalSemaphoreValues )
```

<a id="sym-1959236"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34833 · prototype

```
auto VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator <=>(D3D12FenceSubmitInfoKHR const &) const
```

Явное объявление · строки 34833–34833

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959237"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34835 · function

```
bool VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator ==(D3D12FenceSubmitInfoKHR const & rhs) const
```

AST · строки 34835–34844

```
34837 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
34838   Возвращает this->reflect() == rhs.reflect()
34839   Ветка препроцессора — # else
34840     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( waitSemaphoreValuesCount == rhs.waitSemaphoreValuesCount ) && ( pWaitSemaphoreValues == rhs.pWaitSemaphoreValues ) && ( signalSemaphoreValuesCount == rhs.signalSemaphoreValuesCount ) && ( pSignalSemaphoreValues == rhs.pSignalSemaphoreValues )
```

<a id="sym-1959238"></a>

## VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34846 · function

```
bool VULKAN_HPP_NAMESPACE::D3D12FenceSubmitInfoKHR::operator !=(D3D12FenceSubmitInfoKHR const & rhs) const
```

AST · строки 34846–34849

```
34848 Возвращает !operator==( rhs )
```

<a id="sym-1959239"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::PhysicalDeviceDataGraphOperationSupportARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34883 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::PhysicalDeviceDataGraphOperationSupportARM(PhysicalDeviceDataGraphOperationTypeARM operationType_=PhysicalDeviceDataGraphOperationTypeARM::eSpirvExtendedInstructionSet,std::array<char,VK_MAX_PHYSICAL_DEVICE_DATA_GRAPH_OPERATION_SET_NAME_SIZE_ARM> const & name_={},uint32_t version_={} )
```

Границы Ctags · строки 34883–34891

```
34890 Пустое тело функции.
```

<a id="sym-1959240"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::PhysicalDeviceDataGraphOperationSupportARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34893 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::PhysicalDeviceDataGraphOperationSupportARM(PhysicalDeviceDataGraphOperationSupportARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959241"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::PhysicalDeviceDataGraphOperationSupportARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34895 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::PhysicalDeviceDataGraphOperationSupportARM(VkPhysicalDeviceDataGraphOperationSupportARM const & rhs)
```

AST · строки 34895–34898

```
34896 Инициализирует — : PhysicalDeviceDataGraphOperationSupportARM( *reinterpret_cast<PhysicalDeviceDataGraphOperationSupportARM const *>( &rhs ) )
34897 Пустое тело функции.
```

<a id="sym-1959242"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::PhysicalDeviceDataGraphOperationSupportARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34901 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::PhysicalDeviceDataGraphOperationSupportARM(PhysicalDeviceDataGraphOperationTypeARM operationType_,std::string const & name_,uint32_t version_={} )
```

AST · строки 34901–34910

```
34902 Инициализирует — : operationType( operationType_ ), version( version_ )
34904 Вызывает VULKAN_HPP_ASSERT( name_.size() < VK_MAX_PHYSICAL_DEVICE_DATA_GRAPH_OPERATION_SET_NAME_SIZE_ARM )
34905 Ветка препроцессора — # if defined( _WIN32 )
34906   Вызывает strncpy_s( name, VK_MAX_PHYSICAL_DEVICE_DATA_GRAPH_OPERATION_SET_NAME_SIZE_ARM, name_.data(), name_.size() )
34907   Ветка препроцессора — # else
34908     Вызывает strncpy( name, name_.data(), std::min<size_t>( VK_MAX_PHYSICAL_DEVICE_DATA_GRAPH_OPERATION_SET_NAME_SIZE_ARM, name_.size() ) )
```

<a id="sym-1959243"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34913 · prototype

```
PhysicalDeviceDataGraphOperationSupportARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator =(PhysicalDeviceDataGraphOperationSupportARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959244"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34916 · function

```
PhysicalDeviceDataGraphOperationSupportARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator =(VkPhysicalDeviceDataGraphOperationSupportARM const & rhs)
```

Границы Ctags · строки 34916–34920

```
34918 Записывает в *this значение *reinterpret_cast<PhysicalDeviceDataGraphOperationSupportARM const *>( &rhs )
34919 Возвращает *this
```

<a id="sym-1959245"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::setOperationType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34923 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphOperationSupportARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::setOperationType(PhysicalDeviceDataGraphOperationTypeARM operationType_)
```

Границы Ctags · строки 34923–34928

```
34926 Записывает в operationType значение operationType_
34927 Возвращает *this
```

<a id="sym-1959246"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::setOperationType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34930 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphOperationSupportARM && VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::setOperationType(PhysicalDeviceDataGraphOperationTypeARM operationType_)
```

Границы Ctags · строки 34930–34935

```
34933 Записывает в operationType значение operationType_
34934 Возвращает std::move( *this )
```

<a id="sym-1959247"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::setName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34938 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphOperationSupportARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::setName(std::array<char,VK_MAX_PHYSICAL_DEVICE_DATA_GRAPH_OPERATION_SET_NAME_SIZE_ARM> name_)
```

AST · строки 34938–34943

```
34941 Записывает в name значение name_
34942 Возвращает *this
```

<a id="sym-1959248"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::setName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34946 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphOperationSupportARM && VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::setName(std::array<char,VK_MAX_PHYSICAL_DEVICE_DATA_GRAPH_OPERATION_SET_NAME_SIZE_ARM> name_)
```

AST · строки 34946–34951

```
34949 Записывает в name значение name_
34950 Возвращает std::move( *this )
```

<a id="sym-1959249"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::setName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34954 · function

```
PhysicalDeviceDataGraphOperationSupportARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::setName(std::string const & name_)
```

Границы Ctags · строки 34954–34963

```
34956 Вызывает VULKAN_HPP_ASSERT( name_.size() < VK_MAX_PHYSICAL_DEVICE_DATA_GRAPH_OPERATION_SET_NAME_SIZE_ARM )
34957 Ветка препроцессора — # if defined( _WIN32 )
34958   Вызывает strncpy_s( name, VK_MAX_PHYSICAL_DEVICE_DATA_GRAPH_OPERATION_SET_NAME_SIZE_ARM, name_.data(), name_.size() )
34959   Ветка препроцессора — # else
34960     Вызывает strncpy( name, name_.data(), std::min<size_t>( VK_MAX_PHYSICAL_DEVICE_DATA_GRAPH_OPERATION_SET_NAME_SIZE_ARM, name_.size() ) )
34962 Возвращает *this
```

<a id="sym-1959250"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::setVersion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34966 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphOperationSupportARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::setVersion(uint32_t version_)
```

Границы Ctags · строки 34966–34970

```
34968 Записывает в version значение version_
34969 Возвращает *this
```

<a id="sym-1959251"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::setVersion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34972 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphOperationSupportARM && VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::setVersion(uint32_t version_)
```

Границы Ctags · строки 34972–34976

```
34974 Записывает в version значение version_
34975 Возвращает std::move( *this )
```

<a id="sym-1959252"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator VkPhysicalDeviceDataGraphOperationSupportARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34979 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator VkPhysicalDeviceDataGraphOperationSupportARM const&() const
```

Границы Ctags · строки 34979–34982

```
34981 Возвращает *reinterpret_cast<const VkPhysicalDeviceDataGraphOperationSupportARM *>( this )
```

<a id="sym-1959253"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator VkPhysicalDeviceDataGraphOperationSupportARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34984 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator VkPhysicalDeviceDataGraphOperationSupportARM&()
```

Границы Ctags · строки 34984–34987

```
34986 Возвращает *reinterpret_cast<VkPhysicalDeviceDataGraphOperationSupportARM *>( this )
```

<a id="sym-1959254"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator VkPhysicalDeviceDataGraphOperationSupportARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34989 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator VkPhysicalDeviceDataGraphOperationSupportARM const*() const
```

Границы Ctags · строки 34989–34992

```
34991 Возвращает reinterpret_cast<const VkPhysicalDeviceDataGraphOperationSupportARM *>( this )
```

<a id="sym-1959255"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator VkPhysicalDeviceDataGraphOperationSupportARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 34994 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator VkPhysicalDeviceDataGraphOperationSupportARM*()
```

Границы Ctags · строки 34994–34997

```
34996 Возвращает reinterpret_cast<VkPhysicalDeviceDataGraphOperationSupportARM *>( this )
```

<a id="sym-1959256"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35003 · function

```
std::tuple<PhysicalDeviceDataGraphOperationTypeARM const &,ArrayWrapper1D<char,VK_MAX_PHYSICAL_DEVICE_DATA_GRAPH_OPERATION_SET_NAME_SIZE_ARM> const &,uint32_t const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::reflect() const
```

Возвращает результат std::tie с аргументами  operationType, name, version . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35003–35006

```
35005 Возвращает std::tie( operationType, name, version )
```

<a id="sym-1959257"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35010 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator <=>(PhysicalDeviceDataGraphOperationSupportARM const & rhs) const
```

AST · строки 35010–35020

```
35012 Если ( auto cmp = operationType <=> rhs.operationType; cmp != 0 )
35013   Возвращает cmp
35014 Если ( auto cmp = strcmp( name, rhs.name ); cmp != 0 )
35015   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
35016 Если ( auto cmp = version <=> rhs.version; cmp != 0 )
35017   Возвращает cmp
35019 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1959258"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35023 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator ==(PhysicalDeviceDataGraphOperationSupportARM const & rhs) const
```

AST · строки 35023–35026

```
35025 Возвращает ( operationType == rhs.operationType ) && ( strcmp( name, rhs.name ) == 0 ) && ( version == rhs.version )
```

<a id="sym-1959259"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35028 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphOperationSupportARM::operator !=(PhysicalDeviceDataGraphOperationSupportARM const & rhs) const
```

AST · строки 35028–35031

```
35030 Возвращает !operator==( rhs )
```

<a id="sym-1959260"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::DataGraphPipelineBuiltinModelCreateInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35057 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::DataGraphPipelineBuiltinModelCreateInfoQCOM(const PhysicalDeviceDataGraphOperationSupportARM * pOperation_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 35057–35062

```
35061 Пустое тело функции.
```

<a id="sym-1959261"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::DataGraphPipelineBuiltinModelCreateInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35065 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::DataGraphPipelineBuiltinModelCreateInfoQCOM(DataGraphPipelineBuiltinModelCreateInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959262"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::DataGraphPipelineBuiltinModelCreateInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35067 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::DataGraphPipelineBuiltinModelCreateInfoQCOM(VkDataGraphPipelineBuiltinModelCreateInfoQCOM const & rhs)
```

AST · строки 35067–35070

```
35068 Инициализирует — : DataGraphPipelineBuiltinModelCreateInfoQCOM( *reinterpret_cast<DataGraphPipelineBuiltinModelCreateInfoQCOM const *>( &rhs ) )
35069 Пустое тело функции.
```

<a id="sym-1959263"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35072 · prototype

```
DataGraphPipelineBuiltinModelCreateInfoQCOM & VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator =(DataGraphPipelineBuiltinModelCreateInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959264"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35075 · function

```
DataGraphPipelineBuiltinModelCreateInfoQCOM & VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator =(VkDataGraphPipelineBuiltinModelCreateInfoQCOM const & rhs)
```

Границы Ctags · строки 35075–35079

```
35077 Записывает в *this значение *reinterpret_cast<DataGraphPipelineBuiltinModelCreateInfoQCOM const *>( &rhs )
35078 Возвращает *this
```

<a id="sym-1959265"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35082 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineBuiltinModelCreateInfoQCOM & VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 35082–35086

```
35084 Записывает в pNext значение pNext_
35085 Возвращает *this
```

<a id="sym-1959266"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35088 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineBuiltinModelCreateInfoQCOM && VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 35088–35092

```
35090 Записывает в pNext значение pNext_
35091 Возвращает std::move( *this )
```

<a id="sym-1959267"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::setPOperation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35094 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineBuiltinModelCreateInfoQCOM & VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::setPOperation(const PhysicalDeviceDataGraphOperationSupportARM * pOperation_)
```

Границы Ctags · строки 35094–35099

```
35097 Записывает в pOperation значение pOperation_
35098 Возвращает *this
```

<a id="sym-1959268"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::setPOperation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35101 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineBuiltinModelCreateInfoQCOM && VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::setPOperation(const PhysicalDeviceDataGraphOperationSupportARM * pOperation_)
```

Границы Ctags · строки 35101–35106

```
35104 Записывает в pOperation значение pOperation_
35105 Возвращает std::move( *this )
```

<a id="sym-1959269"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator VkDataGraphPipelineBuiltinModelCreateInfoQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35109 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator VkDataGraphPipelineBuiltinModelCreateInfoQCOM const&() const
```

Границы Ctags · строки 35109–35112

```
35111 Возвращает *reinterpret_cast<const VkDataGraphPipelineBuiltinModelCreateInfoQCOM *>( this )
```

<a id="sym-1959270"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator VkDataGraphPipelineBuiltinModelCreateInfoQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35114 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator VkDataGraphPipelineBuiltinModelCreateInfoQCOM&()
```

Границы Ctags · строки 35114–35117

```
35116 Возвращает *reinterpret_cast<VkDataGraphPipelineBuiltinModelCreateInfoQCOM *>( this )
```

<a id="sym-1959271"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator VkDataGraphPipelineBuiltinModelCreateInfoQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35119 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator VkDataGraphPipelineBuiltinModelCreateInfoQCOM const*() const
```

Границы Ctags · строки 35119–35122

```
35121 Возвращает reinterpret_cast<const VkDataGraphPipelineBuiltinModelCreateInfoQCOM *>( this )
```

<a id="sym-1959272"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator VkDataGraphPipelineBuiltinModelCreateInfoQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35124 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator VkDataGraphPipelineBuiltinModelCreateInfoQCOM*()
```

Границы Ctags · строки 35124–35127

```
35126 Возвращает reinterpret_cast<VkDataGraphPipelineBuiltinModelCreateInfoQCOM *>( this )
```

<a id="sym-1959273"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35130 · function

```
std::tuple<StructureType const &,const void * const &,const PhysicalDeviceDataGraphOperationSupportARM * const &> VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pOperation . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 35130–35133

```
35132 Возвращает std::tie( sType, pNext, pOperation )
```

<a id="sym-1959274"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35137 · prototype

```
auto VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator <=>(DataGraphPipelineBuiltinModelCreateInfoQCOM const &) const
```

Явное объявление · строки 35137–35137

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959275"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35139 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator ==(DataGraphPipelineBuiltinModelCreateInfoQCOM const & rhs) const
```

AST · строки 35139–35146

```
35141 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
35142   Возвращает this->reflect() == rhs.reflect()
35143   Ветка препроцессора — # else
35144     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pOperation == rhs.pOperation )
```

<a id="sym-1959276"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35148 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineBuiltinModelCreateInfoQCOM::operator !=(DataGraphPipelineBuiltinModelCreateInfoQCOM const & rhs) const
```

AST · строки 35148–35151

```
35150 Возвращает !operator==( rhs )
```

<a id="sym-1959277"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::DataGraphPipelineCompilerControlCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35184 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::DataGraphPipelineCompilerControlCreateInfoARM(const char * pVendorOptions_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 35184–35188

```
35187 Пустое тело функции.
```

<a id="sym-1959278"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::DataGraphPipelineCompilerControlCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35191 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::DataGraphPipelineCompilerControlCreateInfoARM(DataGraphPipelineCompilerControlCreateInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959279"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::DataGraphPipelineCompilerControlCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35193 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::DataGraphPipelineCompilerControlCreateInfoARM(VkDataGraphPipelineCompilerControlCreateInfoARM const & rhs)
```

AST · строки 35193–35196

```
35194 Инициализирует — : DataGraphPipelineCompilerControlCreateInfoARM( *reinterpret_cast<DataGraphPipelineCompilerControlCreateInfoARM const *>( &rhs ) )
35195 Пустое тело функции.
```

<a id="sym-1959280"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35198 · prototype

```
DataGraphPipelineCompilerControlCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator =(DataGraphPipelineCompilerControlCreateInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959281"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35201 · function

```
DataGraphPipelineCompilerControlCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator =(VkDataGraphPipelineCompilerControlCreateInfoARM const & rhs)
```

Границы Ctags · строки 35201–35205

```
35203 Записывает в *this значение *reinterpret_cast<DataGraphPipelineCompilerControlCreateInfoARM const *>( &rhs )
35204 Возвращает *this
```

<a id="sym-1959282"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35208 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineCompilerControlCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 35208–35212

```
35210 Записывает в pNext значение pNext_
35211 Возвращает *this
```

<a id="sym-1959283"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35214 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineCompilerControlCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 35214–35218

```
35216 Записывает в pNext значение pNext_
35217 Возвращает std::move( *this )
```

<a id="sym-1959284"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::setPVendorOptions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35220 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineCompilerControlCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::setPVendorOptions(const char * pVendorOptions_)
```

Границы Ctags · строки 35220–35224

```
35222 Записывает в pVendorOptions значение pVendorOptions_
35223 Возвращает *this
```

<a id="sym-1959285"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::setPVendorOptions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35226 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineCompilerControlCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::setPVendorOptions(const char * pVendorOptions_)
```

Границы Ctags · строки 35226–35230

```
35228 Записывает в pVendorOptions значение pVendorOptions_
35229 Возвращает std::move( *this )
```

<a id="sym-1959286"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator VkDataGraphPipelineCompilerControlCreateInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35233 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator VkDataGraphPipelineCompilerControlCreateInfoARM const&() const
```

Границы Ctags · строки 35233–35236

```
35235 Возвращает *reinterpret_cast<const VkDataGraphPipelineCompilerControlCreateInfoARM *>( this )
```

<a id="sym-1959287"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator VkDataGraphPipelineCompilerControlCreateInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35238 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator VkDataGraphPipelineCompilerControlCreateInfoARM&()
```

Границы Ctags · строки 35238–35241

```
35240 Возвращает *reinterpret_cast<VkDataGraphPipelineCompilerControlCreateInfoARM *>( this )
```

<a id="sym-1959288"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator VkDataGraphPipelineCompilerControlCreateInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35243 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator VkDataGraphPipelineCompilerControlCreateInfoARM const*() const
```

Границы Ctags · строки 35243–35246

```
35245 Возвращает reinterpret_cast<const VkDataGraphPipelineCompilerControlCreateInfoARM *>( this )
```

<a id="sym-1959289"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator VkDataGraphPipelineCompilerControlCreateInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35248 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator VkDataGraphPipelineCompilerControlCreateInfoARM*()
```

Границы Ctags · строки 35248–35251

```
35250 Возвращает reinterpret_cast<VkDataGraphPipelineCompilerControlCreateInfoARM *>( this )
```

<a id="sym-1959290"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35254 · function

```
std::tuple<StructureType const &,const void * const &,const char * const &> VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pVendorOptions . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 35254–35257

```
35256 Возвращает std::tie( sType, pNext, pVendorOptions )
```

<a id="sym-1959291"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35261 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator <=>(DataGraphPipelineCompilerControlCreateInfoARM const & rhs) const
```

AST · строки 35261–35272

```
35263 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
35264   Возвращает cmp
35265 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
35266   Возвращает cmp
35267 Если ( pVendorOptions != rhs.pVendorOptions )
35268   Если ( auto cmp = strcmp( pVendorOptions, rhs.pVendorOptions ); cmp != 0 )
35269     Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
35271 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1959292"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35275 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator ==(DataGraphPipelineCompilerControlCreateInfoARM const & rhs) const
```

AST · строки 35275–35279

```
35277 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( ( pVendorOptions == rhs.pVendorOptions ) || ( strcmp( pVendorOptions, rhs.pVendorOptions ) == 0 ) )
```

<a id="sym-1959293"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35281 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineCompilerControlCreateInfoARM::operator !=(DataGraphPipelineCompilerControlCreateInfoARM const & rhs) const
```

AST · строки 35281–35284

```
35283 Возвращает !operator==( rhs )
```

<a id="sym-1959294"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::DataGraphPipelineConstantARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35315 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::DataGraphPipelineConstantARM(uint32_t id_={},const void * pConstantData_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 35315–35320

```
35319 Пустое тело функции.
```

<a id="sym-1959295"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::DataGraphPipelineConstantARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35322 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::DataGraphPipelineConstantARM(DataGraphPipelineConstantARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959296"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::DataGraphPipelineConstantARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35324 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::DataGraphPipelineConstantARM(VkDataGraphPipelineConstantARM const & rhs)
```

AST · строки 35324–35327

```
35325 Инициализирует — : DataGraphPipelineConstantARM( *reinterpret_cast<DataGraphPipelineConstantARM const *>( &rhs ) )
35326 Пустое тело функции.
```

<a id="sym-1959297"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35329 · prototype

```
DataGraphPipelineConstantARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator =(DataGraphPipelineConstantARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959298"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35332 · function

```
DataGraphPipelineConstantARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator =(VkDataGraphPipelineConstantARM const & rhs)
```

Границы Ctags · строки 35332–35336

```
35334 Записывает в *this значение *reinterpret_cast<DataGraphPipelineConstantARM const *>( &rhs )
35335 Возвращает *this
```

<a id="sym-1959299"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35339 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineConstantARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 35339–35343

```
35341 Записывает в pNext значение pNext_
35342 Возвращает *this
```

<a id="sym-1959300"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35345 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineConstantARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 35345–35349

```
35347 Записывает в pNext значение pNext_
35348 Возвращает std::move( *this )
```

<a id="sym-1959301"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::setId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35351 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineConstantARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::setId(uint32_t id_)
```

Границы Ctags · строки 35351–35355

```
35353 Записывает в id значение id_
35354 Возвращает *this
```

<a id="sym-1959302"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::setId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35357 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineConstantARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::setId(uint32_t id_)
```

Границы Ctags · строки 35357–35361

```
35359 Записывает в id значение id_
35360 Возвращает std::move( *this )
```

<a id="sym-1959303"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::setPConstantData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35363 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineConstantARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::setPConstantData(const void * pConstantData_)
```

Границы Ctags · строки 35363–35367

```
35365 Записывает в pConstantData значение pConstantData_
35366 Возвращает *this
```

<a id="sym-1959304"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::setPConstantData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35369 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineConstantARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::setPConstantData(const void * pConstantData_)
```

Границы Ctags · строки 35369–35373

```
35371 Записывает в pConstantData значение pConstantData_
35372 Возвращает std::move( *this )
```

<a id="sym-1959305"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator VkDataGraphPipelineConstantARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35376 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator VkDataGraphPipelineConstantARM const&() const
```

Границы Ctags · строки 35376–35379

```
35378 Возвращает *reinterpret_cast<const VkDataGraphPipelineConstantARM *>( this )
```

<a id="sym-1959306"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator VkDataGraphPipelineConstantARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35381 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator VkDataGraphPipelineConstantARM&()
```

Границы Ctags · строки 35381–35384

```
35383 Возвращает *reinterpret_cast<VkDataGraphPipelineConstantARM *>( this )
```

<a id="sym-1959307"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator VkDataGraphPipelineConstantARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35386 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator VkDataGraphPipelineConstantARM const*() const
```

Границы Ctags · строки 35386–35389

```
35388 Возвращает reinterpret_cast<const VkDataGraphPipelineConstantARM *>( this )
```

<a id="sym-1959308"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator VkDataGraphPipelineConstantARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35391 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator VkDataGraphPipelineConstantARM*()
```

Границы Ctags · строки 35391–35394

```
35393 Возвращает reinterpret_cast<VkDataGraphPipelineConstantARM *>( this )
```

<a id="sym-1959309"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35397 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const void * const &> VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, id, pConstantData . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 35397–35400

```
35399 Возвращает std::tie( sType, pNext, id, pConstantData )
```

<a id="sym-1959310"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35404 · prototype

```
auto VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator <=>(DataGraphPipelineConstantARM const &) const
```

Явное объявление · строки 35404–35404

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959311"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35406 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator ==(DataGraphPipelineConstantARM const & rhs) const
```

AST · строки 35406–35413

```
35408 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
35409   Возвращает this->reflect() == rhs.reflect()
35410   Ветка препроцессора — # else
35411     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( id == rhs.id ) && ( pConstantData == rhs.pConstantData )
```

<a id="sym-1959312"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35415 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantARM::operator !=(DataGraphPipelineConstantARM const & rhs) const
```

AST · строки 35415–35418

```
35417 Возвращает !operator==( rhs )
```

<a id="sym-1959313"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35452 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM(uint32_t dimension_={},uint32_t zeroCount_={},uint32_t groupSize_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 35452–35461

```
35460 Пустое тело функции.
```

<a id="sym-1959314"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35463 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM(DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959315"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35466 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM(VkDataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM const & rhs)
```

AST · строки 35466–35471

```
35468 Инициализирует — : DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM( *reinterpret_cast<DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM const *>( &rhs ) )
35470 Пустое тело функции.
```

<a id="sym-1959316"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35474 · prototype

```
DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator =(DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959317"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35478 · function

```
DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator =(VkDataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM const & rhs)
```

AST · строки 35478–35482

```
35480 Записывает в *this значение *reinterpret_cast<DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM const *>( &rhs )
35481 Возвращает *this
```

<a id="sym-1959318"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35485 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 35485–35489

```
35487 Записывает в pNext значение pNext_
35488 Возвращает *this
```

<a id="sym-1959319"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35491 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 35491–35495

```
35493 Записывает в pNext значение pNext_
35494 Возвращает std::move( *this )
```

<a id="sym-1959320"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::setDimension

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35497 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::setDimension(uint32_t dimension_)
```

Границы Ctags · строки 35497–35501

```
35499 Записывает в dimension значение dimension_
35500 Возвращает *this
```

<a id="sym-1959321"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::setDimension

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35503 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::setDimension(uint32_t dimension_)
```

Границы Ctags · строки 35503–35507

```
35505 Записывает в dimension значение dimension_
35506 Возвращает std::move( *this )
```

<a id="sym-1959322"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::setZeroCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35509 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::setZeroCount(uint32_t zeroCount_)
```

Границы Ctags · строки 35509–35513

```
35511 Записывает в zeroCount значение zeroCount_
35512 Возвращает *this
```

<a id="sym-1959323"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::setZeroCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35515 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::setZeroCount(uint32_t zeroCount_)
```

Границы Ctags · строки 35515–35519

```
35517 Записывает в zeroCount значение zeroCount_
35518 Возвращает std::move( *this )
```

<a id="sym-1959324"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::setGroupSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35521 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::setGroupSize(uint32_t groupSize_)
```

Границы Ctags · строки 35521–35525

```
35523 Записывает в groupSize значение groupSize_
35524 Возвращает *this
```

<a id="sym-1959325"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::setGroupSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35527 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::setGroupSize(uint32_t groupSize_)
```

Границы Ctags · строки 35527–35531

```
35529 Записывает в groupSize значение groupSize_
35530 Возвращает std::move( *this )
```

<a id="sym-1959326"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator VkDataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35534 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator VkDataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM const&() const
```

Границы Ctags · строки 35534–35537

```
35536 Возвращает *reinterpret_cast<const VkDataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM *>( this )
```

<a id="sym-1959327"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator VkDataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35539 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator VkDataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM&()
```

Границы Ctags · строки 35539–35542

```
35541 Возвращает *reinterpret_cast<VkDataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM *>( this )
```

<a id="sym-1959328"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator VkDataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35544 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator VkDataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM const*() const
```

Границы Ctags · строки 35544–35547

```
35546 Возвращает reinterpret_cast<const VkDataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM *>( this )
```

<a id="sym-1959329"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator VkDataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35549 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator VkDataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM*()
```

Границы Ctags · строки 35549–35552

```
35551 Возвращает reinterpret_cast<VkDataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM *>( this )
```

<a id="sym-1959330"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35555 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, dimension, zeroCount, groupSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 35555–35558

```
35557 Возвращает std::tie( sType, pNext, dimension, zeroCount, groupSize )
```

<a id="sym-1959331"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35562 · prototype

```
auto VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator <=>(DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM const &) const
```

Явное объявление · строки 35562–35562

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959332"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35564 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator ==(DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM const & rhs) const
```

AST · строки 35564–35572

```
35566 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
35567   Возвращает this->reflect() == rhs.reflect()
35568   Ветка препроцессора — # else
35569     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( dimension == rhs.dimension ) && ( zeroCount == rhs.zeroCount ) && ( groupSize == rhs.groupSize )
```

<a id="sym-1959333"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35574 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM::operator !=(DataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM const & rhs) const
```

AST · строки 35574–35577

```
35576 Возвращает !operator==( rhs )
```

<a id="sym-1959334"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::DataGraphPipelineResourceInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35612 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::DataGraphPipelineResourceInfoARM(uint32_t descriptorSet_={},uint32_t binding_={},uint32_t arrayElement_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 35612–35621

```
35620 Пустое тело функции.
```

<a id="sym-1959335"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::DataGraphPipelineResourceInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35623 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::DataGraphPipelineResourceInfoARM(DataGraphPipelineResourceInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959336"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::DataGraphPipelineResourceInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35625 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::DataGraphPipelineResourceInfoARM(VkDataGraphPipelineResourceInfoARM const & rhs)
```

AST · строки 35625–35628

```
35626 Инициализирует — : DataGraphPipelineResourceInfoARM( *reinterpret_cast<DataGraphPipelineResourceInfoARM const *>( &rhs ) )
35627 Пустое тело функции.
```

<a id="sym-1959337"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35630 · prototype

```
DataGraphPipelineResourceInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator =(DataGraphPipelineResourceInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959338"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35633 · function

```
DataGraphPipelineResourceInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator =(VkDataGraphPipelineResourceInfoARM const & rhs)
```

Границы Ctags · строки 35633–35637

```
35635 Записывает в *this значение *reinterpret_cast<DataGraphPipelineResourceInfoARM const *>( &rhs )
35636 Возвращает *this
```

<a id="sym-1959339"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35640 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineResourceInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 35640–35644

```
35642 Записывает в pNext значение pNext_
35643 Возвращает *this
```

<a id="sym-1959340"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35646 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineResourceInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 35646–35650

```
35648 Записывает в pNext значение pNext_
35649 Возвращает std::move( *this )
```

<a id="sym-1959341"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::setDescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35652 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineResourceInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::setDescriptorSet(uint32_t descriptorSet_)
```

Границы Ctags · строки 35652–35656

```
35654 Записывает в descriptorSet значение descriptorSet_
35655 Возвращает *this
```

<a id="sym-1959342"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::setDescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35658 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineResourceInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::setDescriptorSet(uint32_t descriptorSet_)
```

Границы Ctags · строки 35658–35662

```
35660 Записывает в descriptorSet значение descriptorSet_
35661 Возвращает std::move( *this )
```

<a id="sym-1959343"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::setBinding

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35664 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineResourceInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::setBinding(uint32_t binding_)
```

Границы Ctags · строки 35664–35668

```
35666 Записывает в binding значение binding_
35667 Возвращает *this
```

<a id="sym-1959344"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::setBinding

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35670 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineResourceInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::setBinding(uint32_t binding_)
```

Границы Ctags · строки 35670–35674

```
35672 Записывает в binding значение binding_
35673 Возвращает std::move( *this )
```

<a id="sym-1959345"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::setArrayElement

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35676 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineResourceInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::setArrayElement(uint32_t arrayElement_)
```

Границы Ctags · строки 35676–35680

```
35678 Записывает в arrayElement значение arrayElement_
35679 Возвращает *this
```

<a id="sym-1959346"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::setArrayElement

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35682 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineResourceInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::setArrayElement(uint32_t arrayElement_)
```

Границы Ctags · строки 35682–35686

```
35684 Записывает в arrayElement значение arrayElement_
35685 Возвращает std::move( *this )
```

<a id="sym-1959347"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator VkDataGraphPipelineResourceInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35689 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator VkDataGraphPipelineResourceInfoARM const&() const
```

Границы Ctags · строки 35689–35692

```
35691 Возвращает *reinterpret_cast<const VkDataGraphPipelineResourceInfoARM *>( this )
```

<a id="sym-1959348"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator VkDataGraphPipelineResourceInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35694 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator VkDataGraphPipelineResourceInfoARM&()
```

Границы Ctags · строки 35694–35697

```
35696 Возвращает *reinterpret_cast<VkDataGraphPipelineResourceInfoARM *>( this )
```

<a id="sym-1959349"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator VkDataGraphPipelineResourceInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35699 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator VkDataGraphPipelineResourceInfoARM const*() const
```

Границы Ctags · строки 35699–35702

```
35701 Возвращает reinterpret_cast<const VkDataGraphPipelineResourceInfoARM *>( this )
```

<a id="sym-1959350"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator VkDataGraphPipelineResourceInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35704 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator VkDataGraphPipelineResourceInfoARM*()
```

Границы Ctags · строки 35704–35707

```
35706 Возвращает reinterpret_cast<VkDataGraphPipelineResourceInfoARM *>( this )
```

<a id="sym-1959351"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35710 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, descriptorSet, binding, arrayElement . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 35710–35713

```
35712 Возвращает std::tie( sType, pNext, descriptorSet, binding, arrayElement )
```

<a id="sym-1959352"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35717 · prototype

```
auto VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator <=>(DataGraphPipelineResourceInfoARM const &) const
```

Явное объявление · строки 35717–35717

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959353"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35719 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator ==(DataGraphPipelineResourceInfoARM const & rhs) const
```

AST · строки 35719–35727

```
35721 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
35722   Возвращает this->reflect() == rhs.reflect()
35723   Ветка препроцессора — # else
35724     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( descriptorSet == rhs.descriptorSet ) && ( binding == rhs.binding ) && ( arrayElement == rhs.arrayElement )
```

<a id="sym-1959354"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35729 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineResourceInfoARM::operator !=(DataGraphPipelineResourceInfoARM const & rhs) const
```

AST · строки 35729–35732

```
35731 Возвращает !operator==( rhs )
```

<a id="sym-1959355"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::DataGraphPipelineCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35767 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::DataGraphPipelineCreateInfoARM(PipelineCreateFlags2KHR flags_={},PipelineLayout layout_={},uint32_t resourceInfoCount_={},const DataGraphPipelineResourceInfoARM * pResourceInfos_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 35767–35778

```
35777 Пустое тело функции.
```

<a id="sym-1959356"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::DataGraphPipelineCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35780 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::DataGraphPipelineCreateInfoARM(DataGraphPipelineCreateInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959357"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::DataGraphPipelineCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35782 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::DataGraphPipelineCreateInfoARM(VkDataGraphPipelineCreateInfoARM const & rhs)
```

AST · строки 35782–35785

```
35783 Инициализирует — : DataGraphPipelineCreateInfoARM( *reinterpret_cast<DataGraphPipelineCreateInfoARM const *>( &rhs ) )
35784 Пустое тело функции.
```

<a id="sym-1959358"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::DataGraphPipelineCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35788 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::DataGraphPipelineCreateInfoARM(PipelineCreateFlags2KHR flags_,PipelineLayout layout_,ArrayProxyNoTemporaries<const DataGraphPipelineResourceInfoARM> const & resourceInfos_,const void * pNext_=nullptr)
```

AST · строки 35788–35798

```
35792 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , layout( layout_ ) , resourceInfoCount( static_cast<uint32_t>( resourceInfos_.size() ) ) , pResourceInfos( resourceInfos_.data() )
35797 Пустое тело функции.
```

<a id="sym-1959359"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35801 · prototype

```
DataGraphPipelineCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator =(DataGraphPipelineCreateInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959360"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35804 · function

```
DataGraphPipelineCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator =(VkDataGraphPipelineCreateInfoARM const & rhs)
```

Границы Ctags · строки 35804–35808

```
35806 Записывает в *this значение *reinterpret_cast<DataGraphPipelineCreateInfoARM const *>( &rhs )
35807 Возвращает *this
```

<a id="sym-1959361"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35811 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 35811–35815

```
35813 Записывает в pNext значение pNext_
35814 Возвращает *this
```

<a id="sym-1959362"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35817 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 35817–35821

```
35819 Записывает в pNext значение pNext_
35820 Возвращает std::move( *this )
```

<a id="sym-1959363"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35823 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setFlags(PipelineCreateFlags2KHR flags_)
```

Границы Ctags · строки 35823–35827

```
35825 Записывает в flags значение flags_
35826 Возвращает *this
```

<a id="sym-1959364"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35829 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setFlags(PipelineCreateFlags2KHR flags_)
```

Границы Ctags · строки 35829–35833

```
35831 Записывает в flags значение flags_
35832 Возвращает std::move( *this )
```

<a id="sym-1959365"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35835 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 35835–35839

```
35837 Записывает в layout значение layout_
35838 Возвращает *this
```

<a id="sym-1959366"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35841 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 35841–35845

```
35843 Записывает в layout значение layout_
35844 Возвращает std::move( *this )
```

<a id="sym-1959367"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setResourceInfoCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35847 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setResourceInfoCount(uint32_t resourceInfoCount_)
```

Границы Ctags · строки 35847–35851

```
35849 Записывает в resourceInfoCount значение resourceInfoCount_
35850 Возвращает *this
```

<a id="sym-1959368"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setResourceInfoCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35853 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setResourceInfoCount(uint32_t resourceInfoCount_)
```

Границы Ctags · строки 35853–35857

```
35855 Записывает в resourceInfoCount значение resourceInfoCount_
35856 Возвращает std::move( *this )
```

<a id="sym-1959369"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setPResourceInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35859 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setPResourceInfos(const DataGraphPipelineResourceInfoARM * pResourceInfos_)
```

Границы Ctags · строки 35859–35863

```
35861 Записывает в pResourceInfos значение pResourceInfos_
35862 Возвращает *this
```

<a id="sym-1959370"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setPResourceInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35865 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setPResourceInfos(const DataGraphPipelineResourceInfoARM * pResourceInfos_)
```

Границы Ctags · строки 35865–35870

```
35868 Записывает в pResourceInfos значение pResourceInfos_
35869 Возвращает std::move( *this )
```

<a id="sym-1959371"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setResourceInfos

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35874 · function

```
DataGraphPipelineCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::setResourceInfos(ArrayProxyNoTemporaries<const DataGraphPipelineResourceInfoARM> const & resourceInfos_)
```

AST · строки 35874–35879

```
35876 Записывает в resourceInfoCount значение static_cast<uint32_t>( resourceInfos_.size() )
35877 Записывает в pResourceInfos значение resourceInfos_.data()
35878 Возвращает *this
```

<a id="sym-1959372"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator VkDataGraphPipelineCreateInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35883 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator VkDataGraphPipelineCreateInfoARM const&() const
```

Границы Ctags · строки 35883–35886

```
35885 Возвращает *reinterpret_cast<const VkDataGraphPipelineCreateInfoARM *>( this )
```

<a id="sym-1959373"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator VkDataGraphPipelineCreateInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35888 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator VkDataGraphPipelineCreateInfoARM&()
```

Границы Ctags · строки 35888–35891

```
35890 Возвращает *reinterpret_cast<VkDataGraphPipelineCreateInfoARM *>( this )
```

<a id="sym-1959374"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator VkDataGraphPipelineCreateInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35893 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator VkDataGraphPipelineCreateInfoARM const*() const
```

Границы Ctags · строки 35893–35896

```
35895 Возвращает reinterpret_cast<const VkDataGraphPipelineCreateInfoARM *>( this )
```

<a id="sym-1959375"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator VkDataGraphPipelineCreateInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35898 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator VkDataGraphPipelineCreateInfoARM*()
```

Границы Ctags · строки 35898–35901

```
35900 Возвращает reinterpret_cast<VkDataGraphPipelineCreateInfoARM *>( this )
```

<a id="sym-1959376"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35910 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, layout, resourceInfoCount, pResourceInfos . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35910–35913

```
35912 Возвращает std::tie( sType, pNext, flags, layout, resourceInfoCount, pResourceInfos )
```

<a id="sym-1959377"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35917 · prototype

```
auto VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator <=>(DataGraphPipelineCreateInfoARM const &) const
```

Явное объявление · строки 35917–35917

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959378"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35919 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator ==(DataGraphPipelineCreateInfoARM const & rhs) const
```

AST · строки 35919–35927

```
35921 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
35922   Возвращает this->reflect() == rhs.reflect()
35923   Ветка препроцессора — # else
35924     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( layout == rhs.layout ) && ( resourceInfoCount == rhs.resourceInfoCount ) && ( pResourceInfos == rhs.pResourceInfos )
```

<a id="sym-1959379"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35929 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineCreateInfoARM::operator !=(DataGraphPipelineCreateInfoARM const & rhs) const
```

AST · строки 35929–35932

```
35931 Возвращает !operator==( rhs )
```

<a id="sym-1959380"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::DataGraphPipelineDispatchInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35968 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::DataGraphPipelineDispatchInfoARM(DataGraphPipelineDispatchFlagsARM flags_={},void * pNext_=nullptr)
```

Границы Ctags · строки 35968–35972

```
35971 Пустое тело функции.
```

<a id="sym-1959381"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::DataGraphPipelineDispatchInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35974 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::DataGraphPipelineDispatchInfoARM(DataGraphPipelineDispatchInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959382"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::DataGraphPipelineDispatchInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35976 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::DataGraphPipelineDispatchInfoARM(VkDataGraphPipelineDispatchInfoARM const & rhs)
```

AST · строки 35976–35979

```
35977 Инициализирует — : DataGraphPipelineDispatchInfoARM( *reinterpret_cast<DataGraphPipelineDispatchInfoARM const *>( &rhs ) )
35978 Пустое тело функции.
```

<a id="sym-1959383"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35981 · prototype

```
DataGraphPipelineDispatchInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator =(DataGraphPipelineDispatchInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959384"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35984 · function

```
DataGraphPipelineDispatchInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator =(VkDataGraphPipelineDispatchInfoARM const & rhs)
```

Границы Ctags · строки 35984–35988

```
35986 Записывает в *this значение *reinterpret_cast<DataGraphPipelineDispatchInfoARM const *>( &rhs )
35987 Возвращает *this
```

<a id="sym-1959385"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35991 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineDispatchInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::setPNext(void * pNext_)
```

Границы Ctags · строки 35991–35995

```
35993 Записывает в pNext значение pNext_
35994 Возвращает *this
```

<a id="sym-1959386"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 35997 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineDispatchInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::setPNext(void * pNext_)
```

Границы Ctags · строки 35997–36001

```
35999 Записывает в pNext значение pNext_
36000 Возвращает std::move( *this )
```

<a id="sym-1959387"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36003 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineDispatchInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::setFlags(DataGraphPipelineDispatchFlagsARM flags_)
```

Границы Ctags · строки 36003–36007

```
36005 Записывает в flags значение flags_
36006 Возвращает *this
```

<a id="sym-1959388"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36009 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineDispatchInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::setFlags(DataGraphPipelineDispatchFlagsARM flags_)
```

Границы Ctags · строки 36009–36013

```
36011 Записывает в flags значение flags_
36012 Возвращает std::move( *this )
```

<a id="sym-1959389"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator VkDataGraphPipelineDispatchInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36016 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator VkDataGraphPipelineDispatchInfoARM const&() const
```

Границы Ctags · строки 36016–36019

```
36018 Возвращает *reinterpret_cast<const VkDataGraphPipelineDispatchInfoARM *>( this )
```

<a id="sym-1959390"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator VkDataGraphPipelineDispatchInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36021 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator VkDataGraphPipelineDispatchInfoARM&()
```

Границы Ctags · строки 36021–36024

```
36023 Возвращает *reinterpret_cast<VkDataGraphPipelineDispatchInfoARM *>( this )
```

<a id="sym-1959391"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator VkDataGraphPipelineDispatchInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36026 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator VkDataGraphPipelineDispatchInfoARM const*() const
```

Границы Ctags · строки 36026–36029

```
36028 Возвращает reinterpret_cast<const VkDataGraphPipelineDispatchInfoARM *>( this )
```

<a id="sym-1959392"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator VkDataGraphPipelineDispatchInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36031 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator VkDataGraphPipelineDispatchInfoARM*()
```

Границы Ctags · строки 36031–36034

```
36033 Возвращает reinterpret_cast<VkDataGraphPipelineDispatchInfoARM *>( this )
```

<a id="sym-1959393"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36037 · function

```
std::tuple<StructureType const &,void * const &,DataGraphPipelineDispatchFlagsARM const &> VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 36037–36040

```
36039 Возвращает std::tie( sType, pNext, flags )
```

<a id="sym-1959394"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36044 · prototype

```
auto VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator <=>(DataGraphPipelineDispatchInfoARM const &) const
```

Явное объявление · строки 36044–36044

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959395"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36046 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator ==(DataGraphPipelineDispatchInfoARM const & rhs) const
```

AST · строки 36046–36053

```
36048 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
36049   Возвращает this->reflect() == rhs.reflect()
36050   Ветка препроцессора — # else
36051     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags )
```

<a id="sym-1959396"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36055 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineDispatchInfoARM::operator !=(DataGraphPipelineDispatchInfoARM const & rhs) const
```

AST · строки 36055–36058

```
36057 Возвращает !operator==( rhs )
```

<a id="sym-1959397"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::DataGraphPipelineIdentifierCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36091 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::DataGraphPipelineIdentifierCreateInfoARM(uint32_t identifierSize_={},const uint8_t * pIdentifier_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 36091–36098

```
36097 Пустое тело функции.
```

<a id="sym-1959398"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::DataGraphPipelineIdentifierCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36100 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::DataGraphPipelineIdentifierCreateInfoARM(DataGraphPipelineIdentifierCreateInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959399"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::DataGraphPipelineIdentifierCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36102 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::DataGraphPipelineIdentifierCreateInfoARM(VkDataGraphPipelineIdentifierCreateInfoARM const & rhs)
```

AST · строки 36102–36105

```
36103 Инициализирует — : DataGraphPipelineIdentifierCreateInfoARM( *reinterpret_cast<DataGraphPipelineIdentifierCreateInfoARM const *>( &rhs ) )
36104 Пустое тело функции.
```

<a id="sym-1959400"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::DataGraphPipelineIdentifierCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36108 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::DataGraphPipelineIdentifierCreateInfoARM(ArrayProxyNoTemporaries<const uint8_t> const & identifier_,const void * pNext_=nullptr)
```

AST · строки 36108–36111

```
36109 Инициализирует — : pNext( pNext_ ), identifierSize( static_cast<uint32_t>( identifier_.size() ) ), pIdentifier( identifier_.data() )
36110 Пустое тело функции.
```

<a id="sym-1959401"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36114 · prototype

```
DataGraphPipelineIdentifierCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator =(DataGraphPipelineIdentifierCreateInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959402"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36117 · function

```
DataGraphPipelineIdentifierCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator =(VkDataGraphPipelineIdentifierCreateInfoARM const & rhs)
```

Границы Ctags · строки 36117–36121

```
36119 Записывает в *this значение *reinterpret_cast<DataGraphPipelineIdentifierCreateInfoARM const *>( &rhs )
36120 Возвращает *this
```

<a id="sym-1959403"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36124 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineIdentifierCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 36124–36128

```
36126 Записывает в pNext значение pNext_
36127 Возвращает *this
```

<a id="sym-1959404"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36130 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineIdentifierCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 36130–36134

```
36132 Записывает в pNext значение pNext_
36133 Возвращает std::move( *this )
```

<a id="sym-1959405"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::setIdentifierSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36136 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineIdentifierCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::setIdentifierSize(uint32_t identifierSize_)
```

Границы Ctags · строки 36136–36140

```
36138 Записывает в identifierSize значение identifierSize_
36139 Возвращает *this
```

<a id="sym-1959406"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::setIdentifierSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36142 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineIdentifierCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::setIdentifierSize(uint32_t identifierSize_)
```

Границы Ctags · строки 36142–36146

```
36144 Записывает в identifierSize значение identifierSize_
36145 Возвращает std::move( *this )
```

<a id="sym-1959407"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::setPIdentifier

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36148 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineIdentifierCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::setPIdentifier(const uint8_t * pIdentifier_)
```

Границы Ctags · строки 36148–36152

```
36150 Записывает в pIdentifier значение pIdentifier_
36151 Возвращает *this
```

<a id="sym-1959408"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::setPIdentifier

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36154 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineIdentifierCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::setPIdentifier(const uint8_t * pIdentifier_)
```

Границы Ctags · строки 36154–36158

```
36156 Записывает в pIdentifier значение pIdentifier_
36157 Возвращает std::move( *this )
```

<a id="sym-1959409"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::setIdentifier

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36161 · function

```
DataGraphPipelineIdentifierCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::setIdentifier(ArrayProxyNoTemporaries<const uint8_t> const & identifier_)
```

Границы Ctags · строки 36161–36166

```
36163 Записывает в identifierSize значение static_cast<uint32_t>( identifier_.size() )
36164 Записывает в pIdentifier значение identifier_.data()
36165 Возвращает *this
```

<a id="sym-1959410"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator VkDataGraphPipelineIdentifierCreateInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36170 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator VkDataGraphPipelineIdentifierCreateInfoARM const&() const
```

Границы Ctags · строки 36170–36173

```
36172 Возвращает *reinterpret_cast<const VkDataGraphPipelineIdentifierCreateInfoARM *>( this )
```

<a id="sym-1959411"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator VkDataGraphPipelineIdentifierCreateInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36175 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator VkDataGraphPipelineIdentifierCreateInfoARM&()
```

Границы Ctags · строки 36175–36178

```
36177 Возвращает *reinterpret_cast<VkDataGraphPipelineIdentifierCreateInfoARM *>( this )
```

<a id="sym-1959412"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator VkDataGraphPipelineIdentifierCreateInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36180 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator VkDataGraphPipelineIdentifierCreateInfoARM const*() const
```

Границы Ctags · строки 36180–36183

```
36182 Возвращает reinterpret_cast<const VkDataGraphPipelineIdentifierCreateInfoARM *>( this )
```

<a id="sym-1959413"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator VkDataGraphPipelineIdentifierCreateInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36185 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator VkDataGraphPipelineIdentifierCreateInfoARM*()
```

Границы Ctags · строки 36185–36188

```
36187 Возвращает reinterpret_cast<VkDataGraphPipelineIdentifierCreateInfoARM *>( this )
```

<a id="sym-1959414"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36191 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const uint8_t * const &> VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, identifierSize, pIdentifier . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 36191–36194

```
36193 Возвращает std::tie( sType, pNext, identifierSize, pIdentifier )
```

<a id="sym-1959415"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36198 · prototype

```
auto VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator <=>(DataGraphPipelineIdentifierCreateInfoARM const &) const
```

Явное объявление · строки 36198–36198

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959416"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36200 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator ==(DataGraphPipelineIdentifierCreateInfoARM const & rhs) const
```

AST · строки 36200–36207

```
36202 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
36203   Возвращает this->reflect() == rhs.reflect()
36204   Ветка препроцессора — # else
36205     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( identifierSize == rhs.identifierSize ) && ( pIdentifier == rhs.pIdentifier )
```

<a id="sym-1959417"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36209 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineIdentifierCreateInfoARM::operator !=(DataGraphPipelineIdentifierCreateInfoARM const & rhs) const
```

AST · строки 36209–36212

```
36211 Возвращает !operator==( rhs )
```

<a id="sym-1959418"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::DataGraphPipelineInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36245 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::DataGraphPipelineInfoARM(Pipeline dataGraphPipeline_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 36245–36249

```
36248 Пустое тело функции.
```

<a id="sym-1959419"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::DataGraphPipelineInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36251 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::DataGraphPipelineInfoARM(DataGraphPipelineInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959420"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::DataGraphPipelineInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36253 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::DataGraphPipelineInfoARM(VkDataGraphPipelineInfoARM const & rhs)
```

AST · строки 36253–36256

```
36254 Инициализирует — : DataGraphPipelineInfoARM( *reinterpret_cast<DataGraphPipelineInfoARM const *>( &rhs ) )
36255 Пустое тело функции.
```

<a id="sym-1959421"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36258 · prototype

```
DataGraphPipelineInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator =(DataGraphPipelineInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959422"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36261 · function

```
DataGraphPipelineInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator =(VkDataGraphPipelineInfoARM const & rhs)
```

Границы Ctags · строки 36261–36265

```
36263 Записывает в *this значение *reinterpret_cast<DataGraphPipelineInfoARM const *>( &rhs )
36264 Возвращает *this
```

<a id="sym-1959423"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36268 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 36268–36272

```
36270 Записывает в pNext значение pNext_
36271 Возвращает *this
```

<a id="sym-1959424"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36274 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 36274–36278

```
36276 Записывает в pNext значение pNext_
36277 Возвращает std::move( *this )
```

<a id="sym-1959425"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::setDataGraphPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36280 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::setDataGraphPipeline(Pipeline dataGraphPipeline_)
```

Границы Ctags · строки 36280–36284

```
36282 Записывает в dataGraphPipeline значение dataGraphPipeline_
36283 Возвращает *this
```

<a id="sym-1959426"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::setDataGraphPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36286 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::setDataGraphPipeline(Pipeline dataGraphPipeline_)
```

Границы Ctags · строки 36286–36290

```
36288 Записывает в dataGraphPipeline значение dataGraphPipeline_
36289 Возвращает std::move( *this )
```

<a id="sym-1959427"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator VkDataGraphPipelineInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36293 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator VkDataGraphPipelineInfoARM const&() const
```

Границы Ctags · строки 36293–36296

```
36295 Возвращает *reinterpret_cast<const VkDataGraphPipelineInfoARM *>( this )
```

<a id="sym-1959428"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator VkDataGraphPipelineInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36298 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator VkDataGraphPipelineInfoARM&()
```

Границы Ctags · строки 36298–36301

```
36300 Возвращает *reinterpret_cast<VkDataGraphPipelineInfoARM *>( this )
```

<a id="sym-1959429"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator VkDataGraphPipelineInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36303 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator VkDataGraphPipelineInfoARM const*() const
```

Границы Ctags · строки 36303–36306

```
36305 Возвращает reinterpret_cast<const VkDataGraphPipelineInfoARM *>( this )
```

<a id="sym-1959430"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator VkDataGraphPipelineInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36308 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator VkDataGraphPipelineInfoARM*()
```

Границы Ctags · строки 36308–36311

```
36310 Возвращает reinterpret_cast<VkDataGraphPipelineInfoARM *>( this )
```

<a id="sym-1959431"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36314 · function

```
std::tuple<StructureType const &,const void * const &,Pipeline const &> VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, dataGraphPipeline . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 36314–36317

```
36316 Возвращает std::tie( sType, pNext, dataGraphPipeline )
```

<a id="sym-1959432"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36321 · prototype

```
auto VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator <=>(DataGraphPipelineInfoARM const &) const
```

Явное объявление · строки 36321–36321

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959433"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36323 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator ==(DataGraphPipelineInfoARM const & rhs) const
```

AST · строки 36323–36330

```
36325 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
36326   Возвращает this->reflect() == rhs.reflect()
36327   Ветка препроцессора — # else
36328     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( dataGraphPipeline == rhs.dataGraphPipeline )
```

<a id="sym-1959434"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36332 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineInfoARM::operator !=(DataGraphPipelineInfoARM const & rhs) const
```

AST · строки 36332–36335

```
36334 Возвращает !operator==( rhs )
```

<a id="sym-1959435"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::DataGraphPipelinePropertyQueryResultARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36368 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::DataGraphPipelinePropertyQueryResultARM(DataGraphPipelinePropertyARM property_=DataGraphPipelinePropertyARM::eCreationLog,Bool32 isText_={},size_t dataSize_={},void * pData_={},void * pNext_=nullptr)
```

Границы Ctags · строки 36368–36379

```
36378 Пустое тело функции.
```

<a id="sym-1959436"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::DataGraphPipelinePropertyQueryResultARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36381 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::DataGraphPipelinePropertyQueryResultARM(DataGraphPipelinePropertyQueryResultARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959437"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::DataGraphPipelinePropertyQueryResultARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36383 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::DataGraphPipelinePropertyQueryResultARM(VkDataGraphPipelinePropertyQueryResultARM const & rhs)
```

AST · строки 36383–36386

```
36384 Инициализирует — : DataGraphPipelinePropertyQueryResultARM( *reinterpret_cast<DataGraphPipelinePropertyQueryResultARM const *>( &rhs ) )
36385 Пустое тело функции.
```

<a id="sym-1959438"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::DataGraphPipelinePropertyQueryResultARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36390 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::DataGraphPipelinePropertyQueryResultARM(DataGraphPipelinePropertyARM property_,Bool32 isText_,ArrayProxyNoTemporaries<T> const & data_,void * pNext_=nullptr)
```

AST · строки 36390–36396

```
36394 Инициализирует — : pNext( pNext_ ), property( property_ ), isText( isText_ ), dataSize( data_.size() * sizeof( T ) ), pData( data_.data() )
36395 Пустое тело функции.
```

<a id="sym-1959439"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36399 · prototype

```
DataGraphPipelinePropertyQueryResultARM & VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator =(DataGraphPipelinePropertyQueryResultARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959440"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36402 · function

```
DataGraphPipelinePropertyQueryResultARM & VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator =(VkDataGraphPipelinePropertyQueryResultARM const & rhs)
```

Границы Ctags · строки 36402–36406

```
36404 Записывает в *this значение *reinterpret_cast<DataGraphPipelinePropertyQueryResultARM const *>( &rhs )
36405 Возвращает *this
```

<a id="sym-1959441"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36409 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelinePropertyQueryResultARM & VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setPNext(void * pNext_)
```

Границы Ctags · строки 36409–36413

```
36411 Записывает в pNext значение pNext_
36412 Возвращает *this
```

<a id="sym-1959442"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36415 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelinePropertyQueryResultARM && VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setPNext(void * pNext_)
```

Границы Ctags · строки 36415–36419

```
36417 Записывает в pNext значение pNext_
36418 Возвращает std::move( *this )
```

<a id="sym-1959443"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setProperty

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36421 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelinePropertyQueryResultARM & VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setProperty(DataGraphPipelinePropertyARM property_)
```

Границы Ctags · строки 36421–36425

```
36423 Записывает в property значение property_
36424 Возвращает *this
```

<a id="sym-1959444"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setProperty

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36427 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelinePropertyQueryResultARM && VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setProperty(DataGraphPipelinePropertyARM property_)
```

Границы Ctags · строки 36427–36431

```
36429 Записывает в property значение property_
36430 Возвращает std::move( *this )
```

<a id="sym-1959445"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setIsText

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36433 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelinePropertyQueryResultARM & VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setIsText(Bool32 isText_)
```

Границы Ctags · строки 36433–36437

```
36435 Записывает в isText значение isText_
36436 Возвращает *this
```

<a id="sym-1959446"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setIsText

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36439 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelinePropertyQueryResultARM && VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setIsText(Bool32 isText_)
```

Границы Ctags · строки 36439–36443

```
36441 Записывает в isText значение isText_
36442 Возвращает std::move( *this )
```

<a id="sym-1959447"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setDataSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36445 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelinePropertyQueryResultARM & VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setDataSize(size_t dataSize_)
```

Границы Ctags · строки 36445–36449

```
36447 Записывает в dataSize значение dataSize_
36448 Возвращает *this
```

<a id="sym-1959448"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setDataSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36451 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelinePropertyQueryResultARM && VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setDataSize(size_t dataSize_)
```

Границы Ctags · строки 36451–36455

```
36453 Записывает в dataSize значение dataSize_
36454 Возвращает std::move( *this )
```

<a id="sym-1959449"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setPData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36457 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelinePropertyQueryResultARM & VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setPData(void * pData_)
```

Границы Ctags · строки 36457–36461

```
36459 Записывает в pData значение pData_
36460 Возвращает *this
```

<a id="sym-1959450"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setPData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36463 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelinePropertyQueryResultARM && VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setPData(void * pData_)
```

Границы Ctags · строки 36463–36467

```
36465 Записывает в pData значение pData_
36466 Возвращает std::move( *this )
```

<a id="sym-1959451"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36471 · function

```
DataGraphPipelinePropertyQueryResultARM & VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::setData(ArrayProxyNoTemporaries<T> const & data_)
```

Границы Ctags · строки 36471–36476

```
36473 Записывает в dataSize значение data_.size() * sizeof( T )
36474 Записывает в pData значение data_.data()
36475 Возвращает *this
```

<a id="sym-1959452"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator VkDataGraphPipelinePropertyQueryResultARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36480 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator VkDataGraphPipelinePropertyQueryResultARM const&() const
```

Границы Ctags · строки 36480–36483

```
36482 Возвращает *reinterpret_cast<const VkDataGraphPipelinePropertyQueryResultARM *>( this )
```

<a id="sym-1959453"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator VkDataGraphPipelinePropertyQueryResultARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36485 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator VkDataGraphPipelinePropertyQueryResultARM&()
```

Границы Ctags · строки 36485–36488

```
36487 Возвращает *reinterpret_cast<VkDataGraphPipelinePropertyQueryResultARM *>( this )
```

<a id="sym-1959454"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator VkDataGraphPipelinePropertyQueryResultARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36490 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator VkDataGraphPipelinePropertyQueryResultARM const*() const
```

Границы Ctags · строки 36490–36493

```
36492 Возвращает reinterpret_cast<const VkDataGraphPipelinePropertyQueryResultARM *>( this )
```

<a id="sym-1959455"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator VkDataGraphPipelinePropertyQueryResultARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36495 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator VkDataGraphPipelinePropertyQueryResultARM*()
```

Границы Ctags · строки 36495–36498

```
36497 Возвращает reinterpret_cast<VkDataGraphPipelinePropertyQueryResultARM *>( this )
```

<a id="sym-1959456"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36502 · function

```
std::tuple<StructureType const &,void * const &,DataGraphPipelinePropertyARM const &,Bool32 const &,size_t const &,void * const &> VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, property, isText, dataSize, pData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36502–36505

```
36504 Возвращает std::tie( sType, pNext, property, isText, dataSize, pData )
```

<a id="sym-1959457"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36509 · prototype

```
auto VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator <=>(DataGraphPipelinePropertyQueryResultARM const &) const
```

Явное объявление · строки 36509–36509

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959458"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36511 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator ==(DataGraphPipelinePropertyQueryResultARM const & rhs) const
```

AST · строки 36511–36519

```
36513 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
36514   Возвращает this->reflect() == rhs.reflect()
36515   Ветка препроцессора — # else
36516     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( property == rhs.property ) && ( isText == rhs.isText ) && ( dataSize == rhs.dataSize ) && ( pData == rhs.pData )
```

<a id="sym-1959459"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36521 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelinePropertyQueryResultARM::operator !=(DataGraphPipelinePropertyQueryResultARM const & rhs) const
```

AST · строки 36521–36524

```
36523 Возвращает !operator==( rhs )
```

<a id="sym-1959460"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::DataGraphPipelineSessionBindPointRequirementARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36560 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::DataGraphPipelineSessionBindPointRequirementARM(DataGraphPipelineSessionBindPointARM bindPoint_=DataGraphPipelineSessionBindPointARM::eTransient,DataGraphPipelineSessionBindPointTypeARM bindPointType_=DataGraphPipelineSessionBindPointTypeARM::eMemory,uint32_t numObjects_={},void * pNext_=nullptr)
```

Границы Ctags · строки 36560–36570

```
36569 Пустое тело функции.
```

<a id="sym-1959461"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::DataGraphPipelineSessionBindPointRequirementARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36573 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::DataGraphPipelineSessionBindPointRequirementARM(DataGraphPipelineSessionBindPointRequirementARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959462"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::DataGraphPipelineSessionBindPointRequirementARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36575 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::DataGraphPipelineSessionBindPointRequirementARM(VkDataGraphPipelineSessionBindPointRequirementARM const & rhs)
```

AST · строки 36575–36578

```
36576 Инициализирует — : DataGraphPipelineSessionBindPointRequirementARM( *reinterpret_cast<DataGraphPipelineSessionBindPointRequirementARM const *>( &rhs ) )
36577 Пустое тело функции.
```

<a id="sym-1959463"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36580 · prototype

```
DataGraphPipelineSessionBindPointRequirementARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator =(DataGraphPipelineSessionBindPointRequirementARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959464"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36583 · function

```
DataGraphPipelineSessionBindPointRequirementARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator =(VkDataGraphPipelineSessionBindPointRequirementARM const & rhs)
```

Границы Ctags · строки 36583–36587

```
36585 Записывает в *this значение *reinterpret_cast<DataGraphPipelineSessionBindPointRequirementARM const *>( &rhs )
36586 Возвращает *this
```

<a id="sym-1959465"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator VkDataGraphPipelineSessionBindPointRequirementARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36589 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator VkDataGraphPipelineSessionBindPointRequirementARM const&() const
```

Границы Ctags · строки 36589–36592

```
36591 Возвращает *reinterpret_cast<const VkDataGraphPipelineSessionBindPointRequirementARM *>( this )
```

<a id="sym-1959466"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator VkDataGraphPipelineSessionBindPointRequirementARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36594 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator VkDataGraphPipelineSessionBindPointRequirementARM&()
```

Границы Ctags · строки 36594–36597

```
36596 Возвращает *reinterpret_cast<VkDataGraphPipelineSessionBindPointRequirementARM *>( this )
```

<a id="sym-1959467"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator VkDataGraphPipelineSessionBindPointRequirementARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36599 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator VkDataGraphPipelineSessionBindPointRequirementARM const*() const
```

Границы Ctags · строки 36599–36602

```
36601 Возвращает reinterpret_cast<const VkDataGraphPipelineSessionBindPointRequirementARM *>( this )
```

<a id="sym-1959468"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator VkDataGraphPipelineSessionBindPointRequirementARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36604 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator VkDataGraphPipelineSessionBindPointRequirementARM*()
```

Границы Ctags · строки 36604–36607

```
36606 Возвращает reinterpret_cast<VkDataGraphPipelineSessionBindPointRequirementARM *>( this )
```

<a id="sym-1959469"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36615 · function

```
std::tuple<StructureType const &,void * const &,DataGraphPipelineSessionBindPointARM const &,DataGraphPipelineSessionBindPointTypeARM const &,uint32_t const &> VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, bindPoint, bindPointType, numObjects . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36615–36618

```
36617 Возвращает std::tie( sType, pNext, bindPoint, bindPointType, numObjects )
```

<a id="sym-1959470"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36622 · prototype

```
auto VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator <=>(DataGraphPipelineSessionBindPointRequirementARM const &) const
```

Явное объявление · строки 36622–36622

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959471"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36624 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator ==(DataGraphPipelineSessionBindPointRequirementARM const & rhs) const
```

AST · строки 36624–36632

```
36626 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
36627   Возвращает this->reflect() == rhs.reflect()
36628   Ветка препроцессора — # else
36629     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( bindPoint == rhs.bindPoint ) && ( bindPointType == rhs.bindPointType ) && ( numObjects == rhs.numObjects )
```

<a id="sym-1959472"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36634 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementARM::operator !=(DataGraphPipelineSessionBindPointRequirementARM const & rhs) const
```

AST · строки 36634–36637

```
36636 Возвращает !operator==( rhs )
```

<a id="sym-1959473"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::DataGraphPipelineSessionBindPointRequirementsInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36672 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::DataGraphPipelineSessionBindPointRequirementsInfoARM(DataGraphPipelineSessionARM session_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 36672–36677

```
36676 Пустое тело функции.
```

<a id="sym-1959474"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::DataGraphPipelineSessionBindPointRequirementsInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36680 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::DataGraphPipelineSessionBindPointRequirementsInfoARM(DataGraphPipelineSessionBindPointRequirementsInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959475"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::DataGraphPipelineSessionBindPointRequirementsInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36682 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::DataGraphPipelineSessionBindPointRequirementsInfoARM(VkDataGraphPipelineSessionBindPointRequirementsInfoARM const & rhs)
```

AST · строки 36682–36685

```
36683 Инициализирует — : DataGraphPipelineSessionBindPointRequirementsInfoARM( *reinterpret_cast<DataGraphPipelineSessionBindPointRequirementsInfoARM const *>( &rhs ) )
36684 Пустое тело функции.
```

<a id="sym-1959476"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36688 · prototype

```
DataGraphPipelineSessionBindPointRequirementsInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator =(DataGraphPipelineSessionBindPointRequirementsInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959477"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36691 · function

```
DataGraphPipelineSessionBindPointRequirementsInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator =(VkDataGraphPipelineSessionBindPointRequirementsInfoARM const & rhs)
```

Границы Ctags · строки 36691–36695

```
36693 Записывает в *this значение *reinterpret_cast<DataGraphPipelineSessionBindPointRequirementsInfoARM const *>( &rhs )
36694 Возвращает *this
```

<a id="sym-1959478"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36698 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionBindPointRequirementsInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 36698–36702

```
36700 Записывает в pNext значение pNext_
36701 Возвращает *this
```

<a id="sym-1959479"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36704 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionBindPointRequirementsInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 36704–36708

```
36706 Записывает в pNext значение pNext_
36707 Возвращает std::move( *this )
```

<a id="sym-1959480"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::setSession

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36710 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionBindPointRequirementsInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::setSession(DataGraphPipelineSessionARM session_)
```

Границы Ctags · строки 36710–36714

```
36712 Записывает в session значение session_
36713 Возвращает *this
```

<a id="sym-1959481"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::setSession

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36716 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionBindPointRequirementsInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::setSession(DataGraphPipelineSessionARM session_)
```

Границы Ctags · строки 36716–36720

```
36718 Записывает в session значение session_
36719 Возвращает std::move( *this )
```

<a id="sym-1959482"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator VkDataGraphPipelineSessionBindPointRequirementsInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36723 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator VkDataGraphPipelineSessionBindPointRequirementsInfoARM const&() const
```

Границы Ctags · строки 36723–36726

```
36725 Возвращает *reinterpret_cast<const VkDataGraphPipelineSessionBindPointRequirementsInfoARM *>( this )
```

<a id="sym-1959483"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator VkDataGraphPipelineSessionBindPointRequirementsInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36728 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator VkDataGraphPipelineSessionBindPointRequirementsInfoARM&()
```

Границы Ctags · строки 36728–36731

```
36730 Возвращает *reinterpret_cast<VkDataGraphPipelineSessionBindPointRequirementsInfoARM *>( this )
```

<a id="sym-1959484"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator VkDataGraphPipelineSessionBindPointRequirementsInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36733 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator VkDataGraphPipelineSessionBindPointRequirementsInfoARM const*() const
```

Границы Ctags · строки 36733–36736

```
36735 Возвращает reinterpret_cast<const VkDataGraphPipelineSessionBindPointRequirementsInfoARM *>( this )
```

<a id="sym-1959485"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator VkDataGraphPipelineSessionBindPointRequirementsInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36738 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator VkDataGraphPipelineSessionBindPointRequirementsInfoARM*()
```

Границы Ctags · строки 36738–36741

```
36740 Возвращает reinterpret_cast<VkDataGraphPipelineSessionBindPointRequirementsInfoARM *>( this )
```

<a id="sym-1959486"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36744 · function

```
std::tuple<StructureType const &,const void * const &,DataGraphPipelineSessionARM const &> VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, session . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 36744–36747

```
36746 Возвращает std::tie( sType, pNext, session )
```

<a id="sym-1959487"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36751 · prototype

```
auto VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator <=>(DataGraphPipelineSessionBindPointRequirementsInfoARM const &) const
```

Явное объявление · строки 36751–36751

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959488"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36753 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator ==(DataGraphPipelineSessionBindPointRequirementsInfoARM const & rhs) const
```

AST · строки 36753–36760

```
36755 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
36756   Возвращает this->reflect() == rhs.reflect()
36757   Ветка препроцессора — # else
36758     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( session == rhs.session )
```

<a id="sym-1959489"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36762 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionBindPointRequirementsInfoARM::operator !=(DataGraphPipelineSessionBindPointRequirementsInfoARM const & rhs) const
```

AST · строки 36762–36765

```
36764 Возвращает !operator==( rhs )
```

<a id="sym-1959490"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::DataGraphPipelineSessionCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36798 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::DataGraphPipelineSessionCreateInfoARM(DataGraphPipelineSessionCreateFlagsARM flags_={},Pipeline dataGraphPipeline_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 36798–36805

```
36804 Пустое тело функции.
```

<a id="sym-1959491"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::DataGraphPipelineSessionCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36807 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::DataGraphPipelineSessionCreateInfoARM(DataGraphPipelineSessionCreateInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959492"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::DataGraphPipelineSessionCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36809 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::DataGraphPipelineSessionCreateInfoARM(VkDataGraphPipelineSessionCreateInfoARM const & rhs)
```

AST · строки 36809–36812

```
36810 Инициализирует — : DataGraphPipelineSessionCreateInfoARM( *reinterpret_cast<DataGraphPipelineSessionCreateInfoARM const *>( &rhs ) )
36811 Пустое тело функции.
```

<a id="sym-1959493"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36814 · prototype

```
DataGraphPipelineSessionCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator =(DataGraphPipelineSessionCreateInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959494"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36817 · function

```
DataGraphPipelineSessionCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator =(VkDataGraphPipelineSessionCreateInfoARM const & rhs)
```

Границы Ctags · строки 36817–36821

```
36819 Записывает в *this значение *reinterpret_cast<DataGraphPipelineSessionCreateInfoARM const *>( &rhs )
36820 Возвращает *this
```

<a id="sym-1959495"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36824 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 36824–36828

```
36826 Записывает в pNext значение pNext_
36827 Возвращает *this
```

<a id="sym-1959496"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36830 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 36830–36834

```
36832 Записывает в pNext значение pNext_
36833 Возвращает std::move( *this )
```

<a id="sym-1959497"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36836 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::setFlags(DataGraphPipelineSessionCreateFlagsARM flags_)
```

Границы Ctags · строки 36836–36840

```
36838 Записывает в flags значение flags_
36839 Возвращает *this
```

<a id="sym-1959498"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36842 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::setFlags(DataGraphPipelineSessionCreateFlagsARM flags_)
```

Границы Ctags · строки 36842–36846

```
36844 Записывает в flags значение flags_
36845 Возвращает std::move( *this )
```

<a id="sym-1959499"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::setDataGraphPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36848 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::setDataGraphPipeline(Pipeline dataGraphPipeline_)
```

Границы Ctags · строки 36848–36852

```
36850 Записывает в dataGraphPipeline значение dataGraphPipeline_
36851 Возвращает *this
```

<a id="sym-1959500"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::setDataGraphPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36854 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::setDataGraphPipeline(Pipeline dataGraphPipeline_)
```

Границы Ctags · строки 36854–36858

```
36856 Записывает в dataGraphPipeline значение dataGraphPipeline_
36857 Возвращает std::move( *this )
```

<a id="sym-1959501"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator VkDataGraphPipelineSessionCreateInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36861 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator VkDataGraphPipelineSessionCreateInfoARM const&() const
```

Границы Ctags · строки 36861–36864

```
36863 Возвращает *reinterpret_cast<const VkDataGraphPipelineSessionCreateInfoARM *>( this )
```

<a id="sym-1959502"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator VkDataGraphPipelineSessionCreateInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36866 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator VkDataGraphPipelineSessionCreateInfoARM&()
```

Границы Ctags · строки 36866–36869

```
36868 Возвращает *reinterpret_cast<VkDataGraphPipelineSessionCreateInfoARM *>( this )
```

<a id="sym-1959503"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator VkDataGraphPipelineSessionCreateInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36871 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator VkDataGraphPipelineSessionCreateInfoARM const*() const
```

Границы Ctags · строки 36871–36874

```
36873 Возвращает reinterpret_cast<const VkDataGraphPipelineSessionCreateInfoARM *>( this )
```

<a id="sym-1959504"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator VkDataGraphPipelineSessionCreateInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36876 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator VkDataGraphPipelineSessionCreateInfoARM*()
```

Границы Ctags · строки 36876–36879

```
36878 Возвращает reinterpret_cast<VkDataGraphPipelineSessionCreateInfoARM *>( this )
```

<a id="sym-1959505"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36883 · function

```
std::tuple<StructureType const &,const void * const &,DataGraphPipelineSessionCreateFlagsARM const &,Pipeline const &> VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, dataGraphPipeline . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36883–36886

```
36885 Возвращает std::tie( sType, pNext, flags, dataGraphPipeline )
```

<a id="sym-1959506"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36890 · prototype

```
auto VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator <=>(DataGraphPipelineSessionCreateInfoARM const &) const
```

Явное объявление · строки 36890–36890

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959507"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36892 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator ==(DataGraphPipelineSessionCreateInfoARM const & rhs) const
```

AST · строки 36892–36899

```
36894 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
36895   Возвращает this->reflect() == rhs.reflect()
36896   Ветка препроцессора — # else
36897     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( dataGraphPipeline == rhs.dataGraphPipeline )
```

<a id="sym-1959508"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36901 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionCreateInfoARM::operator !=(DataGraphPipelineSessionCreateInfoARM const & rhs) const
```

AST · строки 36901–36904

```
36903 Возвращает !operator==( rhs )
```

<a id="sym-1959509"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::DataGraphPipelineSessionMemoryRequirementsInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36939 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::DataGraphPipelineSessionMemoryRequirementsInfoARM(DataGraphPipelineSessionARM session_={},DataGraphPipelineSessionBindPointARM bindPoint_=DataGraphPipelineSessionBindPointARM::eTransient,uint32_t objectIndex_={},const void * pNext_=nullptr)
```

AST · строки 36939–36948

```
36943 Инициализирует — : pNext{ pNext_ } , session{ session_ } , bindPoint{ bindPoint_ } , objectIndex{ objectIndex_ }
36947 Пустое тело функции.
```

<a id="sym-1959510"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::DataGraphPipelineSessionMemoryRequirementsInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36951 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::DataGraphPipelineSessionMemoryRequirementsInfoARM(DataGraphPipelineSessionMemoryRequirementsInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959511"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::DataGraphPipelineSessionMemoryRequirementsInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36953 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::DataGraphPipelineSessionMemoryRequirementsInfoARM(VkDataGraphPipelineSessionMemoryRequirementsInfoARM const & rhs)
```

AST · строки 36953–36956

```
36954 Инициализирует — : DataGraphPipelineSessionMemoryRequirementsInfoARM( *reinterpret_cast<DataGraphPipelineSessionMemoryRequirementsInfoARM const *>( &rhs ) )
36955 Пустое тело функции.
```

<a id="sym-1959512"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36959 · prototype

```
DataGraphPipelineSessionMemoryRequirementsInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator =(DataGraphPipelineSessionMemoryRequirementsInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959513"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36962 · function

```
DataGraphPipelineSessionMemoryRequirementsInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator =(VkDataGraphPipelineSessionMemoryRequirementsInfoARM const & rhs)
```

Границы Ctags · строки 36962–36966

```
36964 Записывает в *this значение *reinterpret_cast<DataGraphPipelineSessionMemoryRequirementsInfoARM const *>( &rhs )
36965 Возвращает *this
```

<a id="sym-1959514"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36969 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionMemoryRequirementsInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 36969–36973

```
36971 Записывает в pNext значение pNext_
36972 Возвращает *this
```

<a id="sym-1959515"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36975 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionMemoryRequirementsInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 36975–36979

```
36977 Записывает в pNext значение pNext_
36978 Возвращает std::move( *this )
```

<a id="sym-1959516"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::setSession

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36981 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionMemoryRequirementsInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::setSession(DataGraphPipelineSessionARM session_)
```

Границы Ctags · строки 36981–36985

```
36983 Записывает в session значение session_
36984 Возвращает *this
```

<a id="sym-1959517"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::setSession

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36987 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionMemoryRequirementsInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::setSession(DataGraphPipelineSessionARM session_)
```

Границы Ctags · строки 36987–36991

```
36989 Записывает в session значение session_
36990 Возвращает std::move( *this )
```

<a id="sym-1959518"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::setBindPoint

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 36993 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionMemoryRequirementsInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::setBindPoint(DataGraphPipelineSessionBindPointARM bindPoint_)
```

Границы Ctags · строки 36993–36998

```
36996 Записывает в bindPoint значение bindPoint_
36997 Возвращает *this
```

<a id="sym-1959519"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::setBindPoint

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37000 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionMemoryRequirementsInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::setBindPoint(DataGraphPipelineSessionBindPointARM bindPoint_)
```

Границы Ctags · строки 37000–37005

```
37003 Записывает в bindPoint значение bindPoint_
37004 Возвращает std::move( *this )
```

<a id="sym-1959520"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::setObjectIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37007 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionMemoryRequirementsInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::setObjectIndex(uint32_t objectIndex_)
```

Границы Ctags · строки 37007–37011

```
37009 Записывает в objectIndex значение objectIndex_
37010 Возвращает *this
```

<a id="sym-1959521"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::setObjectIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37013 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineSessionMemoryRequirementsInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::setObjectIndex(uint32_t objectIndex_)
```

Границы Ctags · строки 37013–37017

```
37015 Записывает в objectIndex значение objectIndex_
37016 Возвращает std::move( *this )
```

<a id="sym-1959522"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator VkDataGraphPipelineSessionMemoryRequirementsInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37020 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator VkDataGraphPipelineSessionMemoryRequirementsInfoARM const&() const
```

Границы Ctags · строки 37020–37023

```
37022 Возвращает *reinterpret_cast<const VkDataGraphPipelineSessionMemoryRequirementsInfoARM *>( this )
```

<a id="sym-1959523"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator VkDataGraphPipelineSessionMemoryRequirementsInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37025 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator VkDataGraphPipelineSessionMemoryRequirementsInfoARM&()
```

Границы Ctags · строки 37025–37028

```
37027 Возвращает *reinterpret_cast<VkDataGraphPipelineSessionMemoryRequirementsInfoARM *>( this )
```

<a id="sym-1959524"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator VkDataGraphPipelineSessionMemoryRequirementsInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37030 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator VkDataGraphPipelineSessionMemoryRequirementsInfoARM const*() const
```

Границы Ctags · строки 37030–37033

```
37032 Возвращает reinterpret_cast<const VkDataGraphPipelineSessionMemoryRequirementsInfoARM *>( this )
```

<a id="sym-1959525"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator VkDataGraphPipelineSessionMemoryRequirementsInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37035 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator VkDataGraphPipelineSessionMemoryRequirementsInfoARM*()
```

Границы Ctags · строки 37035–37038

```
37037 Возвращает reinterpret_cast<VkDataGraphPipelineSessionMemoryRequirementsInfoARM *>( this )
```

<a id="sym-1959526"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37042 · function

```
std::tuple<StructureType const &,const void * const &,DataGraphPipelineSessionARM const &,DataGraphPipelineSessionBindPointARM const &,uint32_t const &> VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, session, bindPoint, objectIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37042–37045

```
37044 Возвращает std::tie( sType, pNext, session, bindPoint, objectIndex )
```

<a id="sym-1959527"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37049 · prototype

```
auto VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator <=>(DataGraphPipelineSessionMemoryRequirementsInfoARM const &) const
```

Явное объявление · строки 37049–37049

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959528"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37051 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator ==(DataGraphPipelineSessionMemoryRequirementsInfoARM const & rhs) const
```

AST · строки 37051–37059

```
37053 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
37054   Возвращает this->reflect() == rhs.reflect()
37055   Ветка препроцессора — # else
37056     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( session == rhs.session ) && ( bindPoint == rhs.bindPoint ) && ( objectIndex == rhs.objectIndex )
```

<a id="sym-1959529"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37061 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineSessionMemoryRequirementsInfoARM::operator !=(DataGraphPipelineSessionMemoryRequirementsInfoARM const & rhs) const
```

AST · строки 37061–37064

```
37063 Возвращает !operator==( rhs )
```

<a id="sym-1959530"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::DataGraphPipelineShaderModuleCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37099 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::DataGraphPipelineShaderModuleCreateInfoARM(ShaderModule module_={},const char * pName_={},const SpecializationInfo * pSpecializationInfo_={},uint32_t constantCount_={},const DataGraphPipelineConstantARM * pConstants_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 37099–37112

```
37111 Пустое тело функции.
```

<a id="sym-1959531"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::DataGraphPipelineShaderModuleCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37114 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::DataGraphPipelineShaderModuleCreateInfoARM(DataGraphPipelineShaderModuleCreateInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959532"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::DataGraphPipelineShaderModuleCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37116 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::DataGraphPipelineShaderModuleCreateInfoARM(VkDataGraphPipelineShaderModuleCreateInfoARM const & rhs)
```

AST · строки 37116–37119

```
37117 Инициализирует — : DataGraphPipelineShaderModuleCreateInfoARM( *reinterpret_cast<DataGraphPipelineShaderModuleCreateInfoARM const *>( &rhs ) )
37118 Пустое тело функции.
```

<a id="sym-1959533"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::DataGraphPipelineShaderModuleCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37122 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::DataGraphPipelineShaderModuleCreateInfoARM(ShaderModule module_,const char * pName_,const SpecializationInfo * pSpecializationInfo_,ArrayProxyNoTemporaries<const DataGraphPipelineConstantARM> const & constants_,const void * pNext_=nullptr)
```

AST · строки 37122–37134

```
37127 Инициализирует — : pNext( pNext_ ) , module( module_ ) , pName( pName_ ) , pSpecializationInfo( pSpecializationInfo_ ) , constantCount( static_cast<uint32_t>( constants_.size() ) ) , pConstants( constants_.data() )
37133 Пустое тело функции.
```

<a id="sym-1959534"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37137 · prototype

```
DataGraphPipelineShaderModuleCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator =(DataGraphPipelineShaderModuleCreateInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959535"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37140 · function

```
DataGraphPipelineShaderModuleCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator =(VkDataGraphPipelineShaderModuleCreateInfoARM const & rhs)
```

Границы Ctags · строки 37140–37144

```
37142 Записывает в *this значение *reinterpret_cast<DataGraphPipelineShaderModuleCreateInfoARM const *>( &rhs )
37143 Возвращает *this
```

<a id="sym-1959536"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37147 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineShaderModuleCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 37147–37151

```
37149 Записывает в pNext значение pNext_
37150 Возвращает *this
```

<a id="sym-1959537"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37153 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineShaderModuleCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 37153–37157

```
37155 Записывает в pNext значение pNext_
37156 Возвращает std::move( *this )
```

<a id="sym-1959538"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37159 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineShaderModuleCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setModule(ShaderModule module_)
```

Границы Ctags · строки 37159–37163

```
37161 Записывает в module значение module_
37162 Возвращает *this
```

<a id="sym-1959539"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37165 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineShaderModuleCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setModule(ShaderModule module_)
```

Границы Ctags · строки 37165–37169

```
37167 Записывает в module значение module_
37168 Возвращает std::move( *this )
```

<a id="sym-1959540"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setPName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37171 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineShaderModuleCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setPName(const char * pName_)
```

Границы Ctags · строки 37171–37175

```
37173 Записывает в pName значение pName_
37174 Возвращает *this
```

<a id="sym-1959541"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setPName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37177 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineShaderModuleCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setPName(const char * pName_)
```

Границы Ctags · строки 37177–37181

```
37179 Записывает в pName значение pName_
37180 Возвращает std::move( *this )
```

<a id="sym-1959542"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setPSpecializationInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37183 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineShaderModuleCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setPSpecializationInfo(const SpecializationInfo * pSpecializationInfo_)
```

Границы Ctags · строки 37183–37188

```
37186 Записывает в pSpecializationInfo значение pSpecializationInfo_
37187 Возвращает *this
```

<a id="sym-1959543"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setPSpecializationInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37190 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineShaderModuleCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setPSpecializationInfo(const SpecializationInfo * pSpecializationInfo_)
```

Границы Ctags · строки 37190–37195

```
37193 Записывает в pSpecializationInfo значение pSpecializationInfo_
37194 Возвращает std::move( *this )
```

<a id="sym-1959544"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setConstantCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37197 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineShaderModuleCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setConstantCount(uint32_t constantCount_)
```

Границы Ctags · строки 37197–37201

```
37199 Записывает в constantCount значение constantCount_
37200 Возвращает *this
```

<a id="sym-1959545"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setConstantCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37203 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineShaderModuleCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setConstantCount(uint32_t constantCount_)
```

Границы Ctags · строки 37203–37207

```
37205 Записывает в constantCount значение constantCount_
37206 Возвращает std::move( *this )
```

<a id="sym-1959546"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setPConstants

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37209 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineShaderModuleCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setPConstants(const DataGraphPipelineConstantARM * pConstants_)
```

Границы Ctags · строки 37209–37213

```
37211 Записывает в pConstants значение pConstants_
37212 Возвращает *this
```

<a id="sym-1959547"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setPConstants

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37215 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphPipelineShaderModuleCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setPConstants(const DataGraphPipelineConstantARM * pConstants_)
```

Границы Ctags · строки 37215–37220

```
37218 Записывает в pConstants значение pConstants_
37219 Возвращает std::move( *this )
```

<a id="sym-1959548"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setConstants

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37224 · function

```
DataGraphPipelineShaderModuleCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::setConstants(ArrayProxyNoTemporaries<const DataGraphPipelineConstantARM> const & constants_)
```

AST · строки 37224–37229

```
37226 Записывает в constantCount значение static_cast<uint32_t>( constants_.size() )
37227 Записывает в pConstants значение constants_.data()
37228 Возвращает *this
```

<a id="sym-1959549"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator VkDataGraphPipelineShaderModuleCreateInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37233 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator VkDataGraphPipelineShaderModuleCreateInfoARM const&() const
```

Границы Ctags · строки 37233–37236

```
37235 Возвращает *reinterpret_cast<const VkDataGraphPipelineShaderModuleCreateInfoARM *>( this )
```

<a id="sym-1959550"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator VkDataGraphPipelineShaderModuleCreateInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37238 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator VkDataGraphPipelineShaderModuleCreateInfoARM&()
```

Границы Ctags · строки 37238–37241

```
37240 Возвращает *reinterpret_cast<VkDataGraphPipelineShaderModuleCreateInfoARM *>( this )
```

<a id="sym-1959551"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator VkDataGraphPipelineShaderModuleCreateInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37243 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator VkDataGraphPipelineShaderModuleCreateInfoARM const*() const
```

Границы Ctags · строки 37243–37246

```
37245 Возвращает reinterpret_cast<const VkDataGraphPipelineShaderModuleCreateInfoARM *>( this )
```

<a id="sym-1959552"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator VkDataGraphPipelineShaderModuleCreateInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37248 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator VkDataGraphPipelineShaderModuleCreateInfoARM*()
```

Границы Ctags · строки 37248–37251

```
37250 Возвращает reinterpret_cast<VkDataGraphPipelineShaderModuleCreateInfoARM *>( this )
```

<a id="sym-1959553"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37261 · function

```
VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, module, pName, pSpecializationInfo, constantCount, pConstants . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37261–37264

```
37263 Возвращает std::tie( sType, pNext, module, pName, pSpecializationInfo, constantCount, pConstants )
```

<a id="sym-1959554"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37268 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator <=>(DataGraphPipelineShaderModuleCreateInfoARM const & rhs) const
```

AST · строки 37268–37287

```
37270 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
37271   Возвращает cmp
37272 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
37273   Возвращает cmp
37274 Если ( auto cmp = module <=> rhs.module; cmp != 0 )
37275   Возвращает cmp
37276 Если ( pName != rhs.pName )
37277   Если ( auto cmp = strcmp( pName, rhs.pName ); cmp != 0 )
37278     Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
37279 Если ( auto cmp = pSpecializationInfo <=> rhs.pSpecializationInfo; cmp != 0 )
37280   Возвращает cmp
37281 Если ( auto cmp = constantCount <=> rhs.constantCount; cmp != 0 )
37282   Возвращает cmp
37283 Если ( auto cmp = pConstants <=> rhs.pConstants; cmp != 0 )
37284   Возвращает cmp
37286 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1959555"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37290 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator ==(DataGraphPipelineShaderModuleCreateInfoARM const & rhs) const
```

AST · строки 37290–37295

```
37292 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( module == rhs.module ) && ( ( pName == rhs.pName ) || ( strcmp( pName, rhs.pName ) == 0 ) ) && ( pSpecializationInfo == rhs.pSpecializationInfo ) && ( constantCount == rhs.constantCount ) && ( pConstants == rhs.pConstants )
```

<a id="sym-1959556"></a>

## VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37297 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphPipelineShaderModuleCreateInfoARM::operator !=(DataGraphPipelineShaderModuleCreateInfoARM const & rhs) const
```

AST · строки 37297–37300

```
37299 Возвращает !operator==( rhs )
```

<a id="sym-1959557"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::PhysicalDeviceDataGraphProcessingEngineARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37333 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::PhysicalDeviceDataGraphProcessingEngineARM(PhysicalDeviceDataGraphProcessingEngineTypeARM type_=PhysicalDeviceDataGraphProcessingEngineTypeARM::eDefault,Bool32 isForeign_={} )
```

Границы Ctags · строки 37333–37339

```
37338 Пустое тело функции.
```

<a id="sym-1959558"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::PhysicalDeviceDataGraphProcessingEngineARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37341 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::PhysicalDeviceDataGraphProcessingEngineARM(PhysicalDeviceDataGraphProcessingEngineARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959559"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::PhysicalDeviceDataGraphProcessingEngineARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37343 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::PhysicalDeviceDataGraphProcessingEngineARM(VkPhysicalDeviceDataGraphProcessingEngineARM const & rhs)
```

AST · строки 37343–37346

```
37344 Инициализирует — : PhysicalDeviceDataGraphProcessingEngineARM( *reinterpret_cast<PhysicalDeviceDataGraphProcessingEngineARM const *>( &rhs ) )
37345 Пустое тело функции.
```

<a id="sym-1959560"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37348 · prototype

```
PhysicalDeviceDataGraphProcessingEngineARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator =(PhysicalDeviceDataGraphProcessingEngineARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959561"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37351 · function

```
PhysicalDeviceDataGraphProcessingEngineARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator =(VkPhysicalDeviceDataGraphProcessingEngineARM const & rhs)
```

Границы Ctags · строки 37351–37355

```
37353 Записывает в *this значение *reinterpret_cast<PhysicalDeviceDataGraphProcessingEngineARM const *>( &rhs )
37354 Возвращает *this
```

<a id="sym-1959562"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37358 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphProcessingEngineARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::setType(PhysicalDeviceDataGraphProcessingEngineTypeARM type_)
```

Границы Ctags · строки 37358–37362

```
37360 Записывает в type значение type_
37361 Возвращает *this
```

<a id="sym-1959563"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37364 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphProcessingEngineARM && VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::setType(PhysicalDeviceDataGraphProcessingEngineTypeARM type_)
```

Границы Ctags · строки 37364–37368

```
37366 Записывает в type значение type_
37367 Возвращает std::move( *this )
```

<a id="sym-1959564"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::setIsForeign

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37370 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphProcessingEngineARM & VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::setIsForeign(Bool32 isForeign_)
```

Границы Ctags · строки 37370–37374

```
37372 Записывает в isForeign значение isForeign_
37373 Возвращает *this
```

<a id="sym-1959565"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::setIsForeign

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37376 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceDataGraphProcessingEngineARM && VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::setIsForeign(Bool32 isForeign_)
```

Границы Ctags · строки 37376–37380

```
37378 Записывает в isForeign значение isForeign_
37379 Возвращает std::move( *this )
```

<a id="sym-1959566"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator VkPhysicalDeviceDataGraphProcessingEngineARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37383 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator VkPhysicalDeviceDataGraphProcessingEngineARM const&() const
```

Границы Ctags · строки 37383–37386

```
37385 Возвращает *reinterpret_cast<const VkPhysicalDeviceDataGraphProcessingEngineARM *>( this )
```

<a id="sym-1959567"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator VkPhysicalDeviceDataGraphProcessingEngineARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37388 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator VkPhysicalDeviceDataGraphProcessingEngineARM&()
```

Границы Ctags · строки 37388–37391

```
37390 Возвращает *reinterpret_cast<VkPhysicalDeviceDataGraphProcessingEngineARM *>( this )
```

<a id="sym-1959568"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator VkPhysicalDeviceDataGraphProcessingEngineARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37393 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator VkPhysicalDeviceDataGraphProcessingEngineARM const*() const
```

Границы Ctags · строки 37393–37396

```
37395 Возвращает reinterpret_cast<const VkPhysicalDeviceDataGraphProcessingEngineARM *>( this )
```

<a id="sym-1959569"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator VkPhysicalDeviceDataGraphProcessingEngineARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37398 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator VkPhysicalDeviceDataGraphProcessingEngineARM*()
```

Границы Ctags · строки 37398–37401

```
37400 Возвращает reinterpret_cast<VkPhysicalDeviceDataGraphProcessingEngineARM *>( this )
```

<a id="sym-1959570"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37404 · function

```
std::tuple<PhysicalDeviceDataGraphProcessingEngineTypeARM const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::reflect() const
```

Возвращает результат std::tie с аргументами  type, isForeign . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 37404–37407

```
37406 Возвращает std::tie( type, isForeign )
```

<a id="sym-1959571"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37411 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator <=>(PhysicalDeviceDataGraphProcessingEngineARM const &) const
```

Явное объявление · строки 37411–37411

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959572"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37413 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator ==(PhysicalDeviceDataGraphProcessingEngineARM const & rhs) const
```

AST · строки 37413–37420

```
37415 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
37416   Возвращает this->reflect() == rhs.reflect()
37417   Ветка препроцессора — # else
37418     Возвращает ( type == rhs.type ) && ( isForeign == rhs.isForeign )
```

<a id="sym-1959573"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37422 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphProcessingEngineARM::operator !=(PhysicalDeviceDataGraphProcessingEngineARM const & rhs) const
```

AST · строки 37422–37425

```
37424 Возвращает !operator==( rhs )
```

<a id="sym-1959574"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::DataGraphProcessingEngineCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37451 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::DataGraphProcessingEngineCreateInfoARM(uint32_t processingEngineCount_={},PhysicalDeviceDataGraphProcessingEngineARM * pProcessingEngines_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 37451–37458

```
37457 Пустое тело функции.
```

<a id="sym-1959575"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::DataGraphProcessingEngineCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37460 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::DataGraphProcessingEngineCreateInfoARM(DataGraphProcessingEngineCreateInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959576"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::DataGraphProcessingEngineCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37462 · function

```
VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::DataGraphProcessingEngineCreateInfoARM(VkDataGraphProcessingEngineCreateInfoARM const & rhs)
```

AST · строки 37462–37465

```
37463 Инициализирует — : DataGraphProcessingEngineCreateInfoARM( *reinterpret_cast<DataGraphProcessingEngineCreateInfoARM const *>( &rhs ) )
37464 Пустое тело функции.
```

<a id="sym-1959577"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::DataGraphProcessingEngineCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37468 · function

```
VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::DataGraphProcessingEngineCreateInfoARM(ArrayProxyNoTemporaries<PhysicalDeviceDataGraphProcessingEngineARM> const & processingEngines_,const void * pNext_=nullptr)
```

AST · строки 37468–37472

```
37470 Инициализирует — : pNext( pNext_ ), processingEngineCount( static_cast<uint32_t>( processingEngines_.size() ) ), pProcessingEngines( processingEngines_.data() )
37471 Пустое тело функции.
```

<a id="sym-1959578"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37475 · prototype

```
DataGraphProcessingEngineCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator =(DataGraphProcessingEngineCreateInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959579"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37478 · function

```
DataGraphProcessingEngineCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator =(VkDataGraphProcessingEngineCreateInfoARM const & rhs)
```

Границы Ctags · строки 37478–37482

```
37480 Записывает в *this значение *reinterpret_cast<DataGraphProcessingEngineCreateInfoARM const *>( &rhs )
37481 Возвращает *this
```

<a id="sym-1959580"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37485 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphProcessingEngineCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 37485–37489

```
37487 Записывает в pNext значение pNext_
37488 Возвращает *this
```

<a id="sym-1959581"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37491 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphProcessingEngineCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 37491–37495

```
37493 Записывает в pNext значение pNext_
37494 Возвращает std::move( *this )
```

<a id="sym-1959582"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::setProcessingEngineCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37497 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphProcessingEngineCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::setProcessingEngineCount(uint32_t processingEngineCount_)
```

Границы Ctags · строки 37497–37501

```
37499 Записывает в processingEngineCount значение processingEngineCount_
37500 Возвращает *this
```

<a id="sym-1959583"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::setProcessingEngineCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37503 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphProcessingEngineCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::setProcessingEngineCount(uint32_t processingEngineCount_)
```

Границы Ctags · строки 37503–37507

```
37505 Записывает в processingEngineCount значение processingEngineCount_
37506 Возвращает std::move( *this )
```

<a id="sym-1959584"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::setPProcessingEngines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37509 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphProcessingEngineCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::setPProcessingEngines(PhysicalDeviceDataGraphProcessingEngineARM * pProcessingEngines_)
```

Границы Ctags · строки 37509–37514

```
37512 Записывает в pProcessingEngines значение pProcessingEngines_
37513 Возвращает *this
```

<a id="sym-1959585"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::setPProcessingEngines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37517 · function

```
VULKAN_HPP_CONSTEXPR_14 DataGraphProcessingEngineCreateInfoARM && VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::setPProcessingEngines(PhysicalDeviceDataGraphProcessingEngineARM * pProcessingEngines_)
```

Границы Ctags · строки 37517–37522

```
37520 Записывает в pProcessingEngines значение pProcessingEngines_
37521 Возвращает std::move( *this )
```

<a id="sym-1959586"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::setProcessingEngines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37526 · function

```
DataGraphProcessingEngineCreateInfoARM & VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::setProcessingEngines(ArrayProxyNoTemporaries<PhysicalDeviceDataGraphProcessingEngineARM> const & processingEngines_)
```

AST · строки 37526–37531

```
37528 Записывает в processingEngineCount значение static_cast<uint32_t>( processingEngines_.size() )
37529 Записывает в pProcessingEngines значение processingEngines_.data()
37530 Возвращает *this
```

<a id="sym-1959587"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator VkDataGraphProcessingEngineCreateInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37535 · function

```
VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator VkDataGraphProcessingEngineCreateInfoARM const&() const
```

Границы Ctags · строки 37535–37538

```
37537 Возвращает *reinterpret_cast<const VkDataGraphProcessingEngineCreateInfoARM *>( this )
```

<a id="sym-1959588"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator VkDataGraphProcessingEngineCreateInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37540 · function

```
VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator VkDataGraphProcessingEngineCreateInfoARM&()
```

Границы Ctags · строки 37540–37543

```
37542 Возвращает *reinterpret_cast<VkDataGraphProcessingEngineCreateInfoARM *>( this )
```

<a id="sym-1959589"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator VkDataGraphProcessingEngineCreateInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37545 · function

```
VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator VkDataGraphProcessingEngineCreateInfoARM const*() const
```

Границы Ctags · строки 37545–37548

```
37547 Возвращает reinterpret_cast<const VkDataGraphProcessingEngineCreateInfoARM *>( this )
```

<a id="sym-1959590"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator VkDataGraphProcessingEngineCreateInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37550 · function

```
VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator VkDataGraphProcessingEngineCreateInfoARM*()
```

Границы Ctags · строки 37550–37553

```
37552 Возвращает reinterpret_cast<VkDataGraphProcessingEngineCreateInfoARM *>( this )
```

<a id="sym-1959591"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37557 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,PhysicalDeviceDataGraphProcessingEngineARM * const &> VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, processingEngineCount, pProcessingEngines . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37557–37560

```
37559 Возвращает std::tie( sType, pNext, processingEngineCount, pProcessingEngines )
```

<a id="sym-1959592"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37564 · prototype

```
auto VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator <=>(DataGraphProcessingEngineCreateInfoARM const &) const
```

Явное объявление · строки 37564–37564

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959593"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37566 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator ==(DataGraphProcessingEngineCreateInfoARM const & rhs) const
```

AST · строки 37566–37574

```
37568 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
37569   Возвращает this->reflect() == rhs.reflect()
37570   Ветка препроцессора — # else
37571     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( processingEngineCount == rhs.processingEngineCount ) && ( pProcessingEngines == rhs.pProcessingEngines )
```

<a id="sym-1959594"></a>

## VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37576 · function

```
bool VULKAN_HPP_NAMESPACE::DataGraphProcessingEngineCreateInfoARM::operator !=(DataGraphProcessingEngineCreateInfoARM const & rhs) const
```

AST · строки 37576–37579

```
37578 Возвращает !operator==( rhs )
```

<a id="sym-1959595"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::DebugMarkerMarkerInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37613 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::DebugMarkerMarkerInfoEXT(const char * pMarkerName_={},std::array<float,4> const & color_={},const void * pNext_=nullptr)
```

AST · строки 37613–37618

```
37614 Инициализирует — : pNext{ pNext_ } , pMarkerName{ pMarkerName_ } , color{ color_ }
37617 Пустое тело функции.
```

<a id="sym-1959596"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::DebugMarkerMarkerInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37620 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::DebugMarkerMarkerInfoEXT(DebugMarkerMarkerInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959597"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::DebugMarkerMarkerInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37622 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::DebugMarkerMarkerInfoEXT(VkDebugMarkerMarkerInfoEXT const & rhs)
```

AST · строки 37622–37625

```
37623 Инициализирует — : DebugMarkerMarkerInfoEXT( *reinterpret_cast<DebugMarkerMarkerInfoEXT const *>( &rhs ) )
37624 Пустое тело функции.
```

<a id="sym-1959598"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37627 · prototype

```
DebugMarkerMarkerInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator =(DebugMarkerMarkerInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959599"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37630 · function

```
DebugMarkerMarkerInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator =(VkDebugMarkerMarkerInfoEXT const & rhs)
```

Границы Ctags · строки 37630–37634

```
37632 Записывает в *this значение *reinterpret_cast<DebugMarkerMarkerInfoEXT const *>( &rhs )
37633 Возвращает *this
```

<a id="sym-1959600"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37637 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerMarkerInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 37637–37641

```
37639 Записывает в pNext значение pNext_
37640 Возвращает *this
```

<a id="sym-1959601"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37643 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerMarkerInfoEXT && VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 37643–37647

```
37645 Записывает в pNext значение pNext_
37646 Возвращает std::move( *this )
```

<a id="sym-1959602"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::setPMarkerName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37649 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerMarkerInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::setPMarkerName(const char * pMarkerName_)
```

Границы Ctags · строки 37649–37653

```
37651 Записывает в pMarkerName значение pMarkerName_
37652 Возвращает *this
```

<a id="sym-1959603"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::setPMarkerName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37655 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerMarkerInfoEXT && VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::setPMarkerName(const char * pMarkerName_)
```

Границы Ctags · строки 37655–37659

```
37657 Записывает в pMarkerName значение pMarkerName_
37658 Возвращает std::move( *this )
```

<a id="sym-1959604"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::setColor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37661 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerMarkerInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::setColor(std::array<float,4> color_)
```

Границы Ctags · строки 37661–37665

```
37663 Записывает в color значение color_
37664 Возвращает *this
```

<a id="sym-1959605"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::setColor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37667 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerMarkerInfoEXT && VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::setColor(std::array<float,4> color_)
```

Границы Ctags · строки 37667–37671

```
37669 Записывает в color значение color_
37670 Возвращает std::move( *this )
```

<a id="sym-1959606"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator VkDebugMarkerMarkerInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37674 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator VkDebugMarkerMarkerInfoEXT const&() const
```

Границы Ctags · строки 37674–37677

```
37676 Возвращает *reinterpret_cast<const VkDebugMarkerMarkerInfoEXT *>( this )
```

<a id="sym-1959607"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator VkDebugMarkerMarkerInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37679 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator VkDebugMarkerMarkerInfoEXT&()
```

Границы Ctags · строки 37679–37682

```
37681 Возвращает *reinterpret_cast<VkDebugMarkerMarkerInfoEXT *>( this )
```

<a id="sym-1959608"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator VkDebugMarkerMarkerInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37684 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator VkDebugMarkerMarkerInfoEXT const*() const
```

Границы Ctags · строки 37684–37687

```
37686 Возвращает reinterpret_cast<const VkDebugMarkerMarkerInfoEXT *>( this )
```

<a id="sym-1959609"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator VkDebugMarkerMarkerInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37689 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator VkDebugMarkerMarkerInfoEXT*()
```

Границы Ctags · строки 37689–37692

```
37691 Возвращает reinterpret_cast<VkDebugMarkerMarkerInfoEXT *>( this )
```

<a id="sym-1959610"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37695 · function

```
std::tuple<StructureType const &,const void * const &,const char * const &,ArrayWrapper1D<float,4> const &> VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pMarkerName, color . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 37695–37698

```
37697 Возвращает std::tie( sType, pNext, pMarkerName, color )
```

<a id="sym-1959611"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37702 · function

```
std::partial_ordering VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator <=>(DebugMarkerMarkerInfoEXT const & rhs) const
```

AST · строки 37702–37715

```
37704 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
37705   Возвращает cmp
37706 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
37707   Возвращает cmp
37708 Если ( pMarkerName != rhs.pMarkerName )
37709   Если ( auto cmp = strcmp( pMarkerName, rhs.pMarkerName ); cmp != 0 )
37710     Возвращает ( cmp < 0 ) ? std::partial_ordering::less : std::partial_ordering::greater
37711 Если ( auto cmp = color <=> rhs.color; cmp != 0 )
37712   Возвращает cmp
37714 Возвращает std::partial_ordering::equivalent
```

<a id="sym-1959612"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37718 · function

```
bool VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator ==(DebugMarkerMarkerInfoEXT const & rhs) const
```

AST · строки 37718–37722

```
37720 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( ( pMarkerName == rhs.pMarkerName ) || ( strcmp( pMarkerName, rhs.pMarkerName ) == 0 ) ) && ( color == rhs.color )
```

<a id="sym-1959613"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37724 · function

```
bool VULKAN_HPP_NAMESPACE::DebugMarkerMarkerInfoEXT::operator !=(DebugMarkerMarkerInfoEXT const & rhs) const
```

AST · строки 37724–37727

```
37726 Возвращает !operator==( rhs )
```

<a id="sym-1959614"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::DebugMarkerObjectNameInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37759 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::DebugMarkerObjectNameInfoEXT(DebugReportObjectTypeEXT objectType_=DebugReportObjectTypeEXT::eUnknown,uint64_t object_={},const char * pObjectName_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 37759–37768

```
37767 Пустое тело функции.
```

<a id="sym-1959615"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::DebugMarkerObjectNameInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37770 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::DebugMarkerObjectNameInfoEXT(DebugMarkerObjectNameInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959616"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::DebugMarkerObjectNameInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37772 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::DebugMarkerObjectNameInfoEXT(VkDebugMarkerObjectNameInfoEXT const & rhs)
```

AST · строки 37772–37775

```
37773 Инициализирует — : DebugMarkerObjectNameInfoEXT( *reinterpret_cast<DebugMarkerObjectNameInfoEXT const *>( &rhs ) )
37774 Пустое тело функции.
```

<a id="sym-1959617"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37777 · prototype

```
DebugMarkerObjectNameInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator =(DebugMarkerObjectNameInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959618"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37780 · function

```
DebugMarkerObjectNameInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator =(VkDebugMarkerObjectNameInfoEXT const & rhs)
```

Границы Ctags · строки 37780–37784

```
37782 Записывает в *this значение *reinterpret_cast<DebugMarkerObjectNameInfoEXT const *>( &rhs )
37783 Возвращает *this
```

<a id="sym-1959619"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37787 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectNameInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 37787–37791

```
37789 Записывает в pNext значение pNext_
37790 Возвращает *this
```

<a id="sym-1959620"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37793 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectNameInfoEXT && VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 37793–37797

```
37795 Записывает в pNext значение pNext_
37796 Возвращает std::move( *this )
```

<a id="sym-1959621"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::setObjectType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37799 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectNameInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::setObjectType(DebugReportObjectTypeEXT objectType_)
```

Границы Ctags · строки 37799–37803

```
37801 Записывает в objectType значение objectType_
37802 Возвращает *this
```

<a id="sym-1959622"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::setObjectType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37805 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectNameInfoEXT && VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::setObjectType(DebugReportObjectTypeEXT objectType_)
```

Границы Ctags · строки 37805–37809

```
37807 Записывает в objectType значение objectType_
37808 Возвращает std::move( *this )
```

<a id="sym-1959623"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::setObject

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37811 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectNameInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::setObject(uint64_t object_)
```

Границы Ctags · строки 37811–37815

```
37813 Записывает в object значение object_
37814 Возвращает *this
```

<a id="sym-1959624"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::setObject

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37817 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectNameInfoEXT && VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::setObject(uint64_t object_)
```

Границы Ctags · строки 37817–37821

```
37819 Записывает в object значение object_
37820 Возвращает std::move( *this )
```

<a id="sym-1959625"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::setPObjectName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37823 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectNameInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::setPObjectName(const char * pObjectName_)
```

Границы Ctags · строки 37823–37827

```
37825 Записывает в pObjectName значение pObjectName_
37826 Возвращает *this
```

<a id="sym-1959626"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::setPObjectName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37829 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectNameInfoEXT && VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::setPObjectName(const char * pObjectName_)
```

Границы Ctags · строки 37829–37833

```
37831 Записывает в pObjectName значение pObjectName_
37832 Возвращает std::move( *this )
```

<a id="sym-1959627"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator VkDebugMarkerObjectNameInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37836 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator VkDebugMarkerObjectNameInfoEXT const&() const
```

Границы Ctags · строки 37836–37839

```
37838 Возвращает *reinterpret_cast<const VkDebugMarkerObjectNameInfoEXT *>( this )
```

<a id="sym-1959628"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator VkDebugMarkerObjectNameInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37841 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator VkDebugMarkerObjectNameInfoEXT&()
```

Границы Ctags · строки 37841–37844

```
37843 Возвращает *reinterpret_cast<VkDebugMarkerObjectNameInfoEXT *>( this )
```

<a id="sym-1959629"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator VkDebugMarkerObjectNameInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37846 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator VkDebugMarkerObjectNameInfoEXT const*() const
```

Границы Ctags · строки 37846–37849

```
37848 Возвращает reinterpret_cast<const VkDebugMarkerObjectNameInfoEXT *>( this )
```

<a id="sym-1959630"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator VkDebugMarkerObjectNameInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37851 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator VkDebugMarkerObjectNameInfoEXT*()
```

Границы Ctags · строки 37851–37854

```
37853 Возвращает reinterpret_cast<VkDebugMarkerObjectNameInfoEXT *>( this )
```

<a id="sym-1959631"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37858 · function

```
std::tuple<StructureType const &,const void * const &,DebugReportObjectTypeEXT const &,uint64_t const &,const char * const &> VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, objectType, object, pObjectName . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37858–37861

```
37860 Возвращает std::tie( sType, pNext, objectType, object, pObjectName )
```

<a id="sym-1959632"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37865 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator <=>(DebugMarkerObjectNameInfoEXT const & rhs) const
```

AST · строки 37865–37880

```
37867 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
37868   Возвращает cmp
37869 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
37870   Возвращает cmp
37871 Если ( auto cmp = objectType <=> rhs.objectType; cmp != 0 )
37872   Возвращает cmp
37873 Если ( auto cmp = object <=> rhs.object; cmp != 0 )
37874   Возвращает cmp
37875 Если ( pObjectName != rhs.pObjectName )
37876   Если ( auto cmp = strcmp( pObjectName, rhs.pObjectName ); cmp != 0 )
37877     Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
37879 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1959633"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37883 · function

```
bool VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator ==(DebugMarkerObjectNameInfoEXT const & rhs) const
```

AST · строки 37883–37887

```
37885 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( objectType == rhs.objectType ) && ( object == rhs.object ) && ( ( pObjectName == rhs.pObjectName ) || ( strcmp( pObjectName, rhs.pObjectName ) == 0 ) )
```

<a id="sym-1959634"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37889 · function

```
bool VULKAN_HPP_NAMESPACE::DebugMarkerObjectNameInfoEXT::operator !=(DebugMarkerObjectNameInfoEXT const & rhs) const
```

AST · строки 37889–37892

```
37891 Возвращает !operator==( rhs )
```

<a id="sym-1959635"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::DebugMarkerObjectTagInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37925 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::DebugMarkerObjectTagInfoEXT(DebugReportObjectTypeEXT objectType_=DebugReportObjectTypeEXT::eUnknown,uint64_t object_={},uint64_t tagName_={},size_t tagSize_={},const void * pTag_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 37925–37938

```
37937 Пустое тело функции.
```

<a id="sym-1959636"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::DebugMarkerObjectTagInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37940 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::DebugMarkerObjectTagInfoEXT(DebugMarkerObjectTagInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959637"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::DebugMarkerObjectTagInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37942 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::DebugMarkerObjectTagInfoEXT(VkDebugMarkerObjectTagInfoEXT const & rhs)
```

AST · строки 37942–37945

```
37943 Инициализирует — : DebugMarkerObjectTagInfoEXT( *reinterpret_cast<DebugMarkerObjectTagInfoEXT const *>( &rhs ) )
37944 Пустое тело функции.
```

<a id="sym-1959638"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::DebugMarkerObjectTagInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37949 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::DebugMarkerObjectTagInfoEXT(DebugReportObjectTypeEXT objectType_,uint64_t object_,uint64_t tagName_,ArrayProxyNoTemporaries<const T> const & tag_,const void * pNext_=nullptr)
```

AST · строки 37949–37953

```
37951 Инициализирует — : pNext( pNext_ ), objectType( objectType_ ), object( object_ ), tagName( tagName_ ), tagSize( tag_.size() * sizeof( T ) ), pTag( tag_.data() )
37952 Пустое тело функции.
```

<a id="sym-1959639"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37956 · prototype

```
DebugMarkerObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator =(DebugMarkerObjectTagInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959640"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37959 · function

```
DebugMarkerObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator =(VkDebugMarkerObjectTagInfoEXT const & rhs)
```

Границы Ctags · строки 37959–37963

```
37961 Записывает в *this значение *reinterpret_cast<DebugMarkerObjectTagInfoEXT const *>( &rhs )
37962 Возвращает *this
```

<a id="sym-1959641"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37966 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 37966–37970

```
37968 Записывает в pNext значение pNext_
37969 Возвращает *this
```

<a id="sym-1959642"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37972 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectTagInfoEXT && VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 37972–37976

```
37974 Записывает в pNext значение pNext_
37975 Возвращает std::move( *this )
```

<a id="sym-1959643"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setObjectType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37978 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setObjectType(DebugReportObjectTypeEXT objectType_)
```

Границы Ctags · строки 37978–37982

```
37980 Записывает в objectType значение objectType_
37981 Возвращает *this
```

<a id="sym-1959644"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setObjectType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37984 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectTagInfoEXT && VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setObjectType(DebugReportObjectTypeEXT objectType_)
```

Границы Ctags · строки 37984–37988

```
37986 Записывает в objectType значение objectType_
37987 Возвращает std::move( *this )
```

<a id="sym-1959645"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setObject

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37990 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setObject(uint64_t object_)
```

Границы Ctags · строки 37990–37994

```
37992 Записывает в object значение object_
37993 Возвращает *this
```

<a id="sym-1959646"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setObject

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 37996 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectTagInfoEXT && VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setObject(uint64_t object_)
```

Границы Ctags · строки 37996–38000

```
37998 Записывает в object значение object_
37999 Возвращает std::move( *this )
```

<a id="sym-1959647"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setTagName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38002 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setTagName(uint64_t tagName_)
```

Границы Ctags · строки 38002–38006

```
38004 Записывает в tagName значение tagName_
38005 Возвращает *this
```

<a id="sym-1959648"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setTagName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38008 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectTagInfoEXT && VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setTagName(uint64_t tagName_)
```

Границы Ctags · строки 38008–38012

```
38010 Записывает в tagName значение tagName_
38011 Возвращает std::move( *this )
```

<a id="sym-1959649"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setTagSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38014 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setTagSize(size_t tagSize_)
```

Границы Ctags · строки 38014–38018

```
38016 Записывает в tagSize значение tagSize_
38017 Возвращает *this
```

<a id="sym-1959650"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setTagSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38020 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectTagInfoEXT && VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setTagSize(size_t tagSize_)
```

Границы Ctags · строки 38020–38024

```
38022 Записывает в tagSize значение tagSize_
38023 Возвращает std::move( *this )
```

<a id="sym-1959651"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setPTag

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38026 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setPTag(const void * pTag_)
```

Границы Ctags · строки 38026–38030

```
38028 Записывает в pTag значение pTag_
38029 Возвращает *this
```

<a id="sym-1959652"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setPTag

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38032 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugMarkerObjectTagInfoEXT && VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setPTag(const void * pTag_)
```

Границы Ctags · строки 38032–38036

```
38034 Записывает в pTag значение pTag_
38035 Возвращает std::move( *this )
```

<a id="sym-1959653"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setTag

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38040 · function

```
DebugMarkerObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::setTag(ArrayProxyNoTemporaries<const T> const & tag_)
```

Границы Ctags · строки 38040–38045

```
38042 Записывает в tagSize значение tag_.size() * sizeof( T )
38043 Записывает в pTag значение tag_.data()
38044 Возвращает *this
```

<a id="sym-1959654"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator VkDebugMarkerObjectTagInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38049 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator VkDebugMarkerObjectTagInfoEXT const&() const
```

Границы Ctags · строки 38049–38052

```
38051 Возвращает *reinterpret_cast<const VkDebugMarkerObjectTagInfoEXT *>( this )
```

<a id="sym-1959655"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator VkDebugMarkerObjectTagInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38054 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator VkDebugMarkerObjectTagInfoEXT&()
```

Границы Ctags · строки 38054–38057

```
38056 Возвращает *reinterpret_cast<VkDebugMarkerObjectTagInfoEXT *>( this )
```

<a id="sym-1959656"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator VkDebugMarkerObjectTagInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38059 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator VkDebugMarkerObjectTagInfoEXT const*() const
```

Границы Ctags · строки 38059–38062

```
38061 Возвращает reinterpret_cast<const VkDebugMarkerObjectTagInfoEXT *>( this )
```

<a id="sym-1959657"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator VkDebugMarkerObjectTagInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38064 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator VkDebugMarkerObjectTagInfoEXT*()
```

Границы Ctags · строки 38064–38067

```
38066 Возвращает reinterpret_cast<VkDebugMarkerObjectTagInfoEXT *>( this )
```

<a id="sym-1959658"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38077 · function

```
VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, objectType, object, tagName, tagSize, pTag . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38077–38080

```
38079 Возвращает std::tie( sType, pNext, objectType, object, tagName, tagSize, pTag )
```

<a id="sym-1959659"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38084 · prototype

```
auto VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator <=>(DebugMarkerObjectTagInfoEXT const &) const
```

Явное объявление · строки 38084–38084

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959660"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38086 · function

```
bool VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator ==(DebugMarkerObjectTagInfoEXT const & rhs) const
```

AST · строки 38086–38094

```
38088 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
38089   Возвращает this->reflect() == rhs.reflect()
38090   Ветка препроцессора — # else
38091     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( objectType == rhs.objectType ) && ( object == rhs.object ) && ( tagName == rhs.tagName ) && ( tagSize == rhs.tagSize ) && ( pTag == rhs.pTag )
```

<a id="sym-1959661"></a>

## VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38096 · function

```
bool VULKAN_HPP_NAMESPACE::DebugMarkerObjectTagInfoEXT::operator !=(DebugMarkerObjectTagInfoEXT const & rhs) const
```

AST · строки 38096–38099

```
38098 Возвращает !operator==( rhs )
```

<a id="sym-1959662"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::DebugReportCallbackCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38145 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::DebugReportCallbackCreateInfoEXT(DebugReportFlagsEXT flags_={},PFN_DebugReportCallbackEXT pfnCallback_={},void * pUserData_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 38145–38154

```
38153 Пустое тело функции.
```

<a id="sym-1959663"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::DebugReportCallbackCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38156 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::DebugReportCallbackCreateInfoEXT(DebugReportCallbackCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959664"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::DebugReportCallbackCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38158 · function

```
VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::DebugReportCallbackCreateInfoEXT(VkDebugReportCallbackCreateInfoEXT const & rhs)
```

AST · строки 38158–38161

```
38159 Инициализирует — : DebugReportCallbackCreateInfoEXT( *reinterpret_cast<DebugReportCallbackCreateInfoEXT const *>( &rhs ) )
38160 Пустое тело функции.
```

<a id="sym-1959665"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::DebugReportCallbackCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38172 · function

```
VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::DebugReportCallbackCreateInfoEXT(DebugReportFlagsEXT flags_,PFN_vkDebugReportCallbackEXT pfnCallback_,void * pUserData_={},const void * pNext_=nullptr)
```

AST · строки 38172–38178

```
38176 Инициализирует — : DebugReportCallbackCreateInfoEXT( flags_, reinterpret_cast<PFN_DebugReportCallbackEXT>( pfnCallback_ ), pUserData_, pNext_ )
38177 Пустое тело функции.
```

<a id="sym-1959666"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38183 · prototype

```
DebugReportCallbackCreateInfoEXT & VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::operator =(DebugReportCallbackCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959667"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38186 · function

```
DebugReportCallbackCreateInfoEXT & VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::operator =(VkDebugReportCallbackCreateInfoEXT const & rhs)
```

Границы Ctags · строки 38186–38190

```
38188 Записывает в *this значение *reinterpret_cast<DebugReportCallbackCreateInfoEXT const *>( &rhs )
38189 Возвращает *this
```

<a id="sym-1959668"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38193 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugReportCallbackCreateInfoEXT & VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 38193–38197

```
38195 Записывает в pNext значение pNext_
38196 Возвращает *this
```

<a id="sym-1959669"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38199 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugReportCallbackCreateInfoEXT && VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 38199–38203

```
38201 Записывает в pNext значение pNext_
38202 Возвращает std::move( *this )
```

<a id="sym-1959670"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38205 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugReportCallbackCreateInfoEXT & VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setFlags(DebugReportFlagsEXT flags_)
```

Границы Ctags · строки 38205–38209

```
38207 Записывает в flags значение flags_
38208 Возвращает *this
```

<a id="sym-1959671"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38211 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugReportCallbackCreateInfoEXT && VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setFlags(DebugReportFlagsEXT flags_)
```

Границы Ctags · строки 38211–38215

```
38213 Записывает в flags значение flags_
38214 Возвращает std::move( *this )
```

<a id="sym-1959672"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setPfnCallback

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38217 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugReportCallbackCreateInfoEXT & VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setPfnCallback(PFN_DebugReportCallbackEXT pfnCallback_)
```

Границы Ctags · строки 38217–38221

```
38219 Записывает в pfnCallback значение pfnCallback_
38220 Возвращает *this
```

<a id="sym-1959673"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setPfnCallback

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38223 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugReportCallbackCreateInfoEXT && VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setPfnCallback(PFN_DebugReportCallbackEXT pfnCallback_)
```

Границы Ctags · строки 38223–38227

```
38225 Записывает в pfnCallback значение pfnCallback_
38226 Возвращает std::move( *this )
```

<a id="sym-1959674"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setPUserData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38229 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugReportCallbackCreateInfoEXT & VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setPUserData(void * pUserData_)
```

Границы Ctags · строки 38229–38233

```
38231 Записывает в pUserData значение pUserData_
38232 Возвращает *this
```

<a id="sym-1959675"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setPUserData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38235 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugReportCallbackCreateInfoEXT && VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setPUserData(void * pUserData_)
```

Границы Ctags · строки 38235–38239

```
38237 Записывает в pUserData значение pUserData_
38238 Возвращает std::move( *this )
```

<a id="sym-1959676"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setPfnCallback

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38250 · function

```
VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::setPfnCallback(PFN_vkDebugReportCallbackEXT pfnCallback_)
```

Границы Ctags · строки 38250–38253

```
38252 Возвращает setPfnCallback( reinterpret_cast<PFN_DebugReportCallbackEXT>( pfnCallback_ ) )
```

<a id="sym-1959677"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::operator VkDebugReportCallbackCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38259 · function

```
VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::operator VkDebugReportCallbackCreateInfoEXT const&() const
```

Границы Ctags · строки 38259–38262

```
38261 Возвращает *reinterpret_cast<const VkDebugReportCallbackCreateInfoEXT *>( this )
```

<a id="sym-1959678"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::operator VkDebugReportCallbackCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38264 · function

```
VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::operator VkDebugReportCallbackCreateInfoEXT&()
```

Границы Ctags · строки 38264–38267

```
38266 Возвращает *reinterpret_cast<VkDebugReportCallbackCreateInfoEXT *>( this )
```

<a id="sym-1959679"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::operator VkDebugReportCallbackCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38269 · function

```
VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::operator VkDebugReportCallbackCreateInfoEXT const*() const
```

Границы Ctags · строки 38269–38272

```
38271 Возвращает reinterpret_cast<const VkDebugReportCallbackCreateInfoEXT *>( this )
```

<a id="sym-1959680"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::operator VkDebugReportCallbackCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38274 · function

```
VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::operator VkDebugReportCallbackCreateInfoEXT*()
```

Границы Ctags · строки 38274–38277

```
38276 Возвращает reinterpret_cast<VkDebugReportCallbackCreateInfoEXT *>( this )
```

<a id="sym-1959681"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38281 · function

```
std::tuple<StructureType const &,const void * const &,DebugReportFlagsEXT const &,PFN_DebugReportCallbackEXT const &,void * const &> VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, pfnCallback, pUserData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38281–38284

```
38283 Возвращает std::tie( sType, pNext, flags, pfnCallback, pUserData )
```

<a id="sym-1959682"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38287 · function

```
bool VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::operator ==(DebugReportCallbackCreateInfoEXT const & rhs) const
```

AST · строки 38287–38294

```
38289 Ветка препроцессора — #if defined( VULKAN_HPP_USE_REFLECT )
38290   Возвращает this->reflect() == rhs.reflect()
38291   Ветка препроцессора — #else
38292     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( pfnCallback == rhs.pfnCallback ) && ( pUserData == rhs.pUserData )
```

<a id="sym-1959683"></a>

## VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38296 · function

```
bool VULKAN_HPP_NAMESPACE::DebugReportCallbackCreateInfoEXT::operator !=(DebugReportCallbackCreateInfoEXT const & rhs) const
```

AST · строки 38296–38299

```
38298 Возвращает !operator==( rhs )
```

<a id="sym-1959684"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::DebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38333 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::DebugUtilsLabelEXT(const char * pLabelName_={},std::array<float,4> const & color_={},const void * pNext_=nullptr)
```

AST · строки 38333–38338

```
38334 Инициализирует — : pNext{ pNext_ } , pLabelName{ pLabelName_ } , color{ color_ }
38337 Пустое тело функции.
```

<a id="sym-1959685"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::DebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38340 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::DebugUtilsLabelEXT(DebugUtilsLabelEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959686"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::DebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38342 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::DebugUtilsLabelEXT(VkDebugUtilsLabelEXT const & rhs)
```

AST · строки 38342–38342

```
38342 Инициализирует — : DebugUtilsLabelEXT( *reinterpret_cast<DebugUtilsLabelEXT const *>( &rhs ) )
38342 Пустое тело функции.
```

<a id="sym-1959687"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38344 · prototype

```
DebugUtilsLabelEXT & VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator =(DebugUtilsLabelEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959688"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38347 · function

```
DebugUtilsLabelEXT & VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator =(VkDebugUtilsLabelEXT const & rhs)
```

Границы Ctags · строки 38347–38351

```
38349 Записывает в *this значение *reinterpret_cast<DebugUtilsLabelEXT const *>( &rhs )
38350 Возвращает *this
```

<a id="sym-1959689"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38354 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsLabelEXT & VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 38354–38358

```
38356 Записывает в pNext значение pNext_
38357 Возвращает *this
```

<a id="sym-1959690"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38360 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsLabelEXT && VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 38360–38364

```
38362 Записывает в pNext значение pNext_
38363 Возвращает std::move( *this )
```

<a id="sym-1959691"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::setPLabelName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38366 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsLabelEXT & VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::setPLabelName(const char * pLabelName_)
```

Границы Ctags · строки 38366–38370

```
38368 Записывает в pLabelName значение pLabelName_
38369 Возвращает *this
```

<a id="sym-1959692"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::setPLabelName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38372 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsLabelEXT && VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::setPLabelName(const char * pLabelName_)
```

Границы Ctags · строки 38372–38376

```
38374 Записывает в pLabelName значение pLabelName_
38375 Возвращает std::move( *this )
```

<a id="sym-1959693"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::setColor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38378 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsLabelEXT & VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::setColor(std::array<float,4> color_)
```

Границы Ctags · строки 38378–38382

```
38380 Записывает в color значение color_
38381 Возвращает *this
```

<a id="sym-1959694"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::setColor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38384 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsLabelEXT && VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::setColor(std::array<float,4> color_)
```

Границы Ctags · строки 38384–38388

```
38386 Записывает в color значение color_
38387 Возвращает std::move( *this )
```

<a id="sym-1959695"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator VkDebugUtilsLabelEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38391 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator VkDebugUtilsLabelEXT const&() const
```

Границы Ctags · строки 38391–38394

```
38393 Возвращает *reinterpret_cast<const VkDebugUtilsLabelEXT *>( this )
```

<a id="sym-1959696"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator VkDebugUtilsLabelEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38396 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator VkDebugUtilsLabelEXT&()
```

Границы Ctags · строки 38396–38399

```
38398 Возвращает *reinterpret_cast<VkDebugUtilsLabelEXT *>( this )
```

<a id="sym-1959697"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator VkDebugUtilsLabelEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38401 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator VkDebugUtilsLabelEXT const*() const
```

Границы Ctags · строки 38401–38404

```
38403 Возвращает reinterpret_cast<const VkDebugUtilsLabelEXT *>( this )
```

<a id="sym-1959698"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator VkDebugUtilsLabelEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38406 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator VkDebugUtilsLabelEXT*()
```

Границы Ctags · строки 38406–38409

```
38408 Возвращает reinterpret_cast<VkDebugUtilsLabelEXT *>( this )
```

<a id="sym-1959699"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38412 · function

```
std::tuple<StructureType const &,const void * const &,const char * const &,ArrayWrapper1D<float,4> const &> VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pLabelName, color . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38412–38415

```
38414 Возвращает std::tie( sType, pNext, pLabelName, color )
```

<a id="sym-1959700"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38419 · function

```
std::partial_ordering VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator <=>(DebugUtilsLabelEXT const & rhs) const
```

AST · строки 38419–38432

```
38421 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
38422   Возвращает cmp
38423 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
38424   Возвращает cmp
38425 Если ( pLabelName != rhs.pLabelName )
38426   Если ( auto cmp = strcmp( pLabelName, rhs.pLabelName ); cmp != 0 )
38427     Возвращает ( cmp < 0 ) ? std::partial_ordering::less : std::partial_ordering::greater
38428 Если ( auto cmp = color <=> rhs.color; cmp != 0 )
38429   Возвращает cmp
38431 Возвращает std::partial_ordering::equivalent
```

<a id="sym-1959701"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38435 · function

```
bool VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator ==(DebugUtilsLabelEXT const & rhs) const
```

AST · строки 38435–38439

```
38437 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( ( pLabelName == rhs.pLabelName ) || ( strcmp( pLabelName, rhs.pLabelName ) == 0 ) ) && ( color == rhs.color )
```

<a id="sym-1959702"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38441 · function

```
bool VULKAN_HPP_NAMESPACE::DebugUtilsLabelEXT::operator !=(DebugUtilsLabelEXT const & rhs) const
```

AST · строки 38441–38444

```
38443 Возвращает !operator==( rhs )
```

<a id="sym-1959703"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::DebugUtilsObjectNameInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38476 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::DebugUtilsObjectNameInfoEXT(ObjectType objectType_=ObjectType::eUnknown,uint64_t objectHandle_={},const char * pObjectName_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 38476–38485

```
38484 Пустое тело функции.
```

<a id="sym-1959704"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::DebugUtilsObjectNameInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38487 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::DebugUtilsObjectNameInfoEXT(DebugUtilsObjectNameInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959705"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::DebugUtilsObjectNameInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38489 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::DebugUtilsObjectNameInfoEXT(VkDebugUtilsObjectNameInfoEXT const & rhs)
```

AST · строки 38489–38492

```
38490 Инициализирует — : DebugUtilsObjectNameInfoEXT( *reinterpret_cast<DebugUtilsObjectNameInfoEXT const *>( &rhs ) )
38491 Пустое тело функции.
```

<a id="sym-1959706"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38494 · prototype

```
DebugUtilsObjectNameInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator =(DebugUtilsObjectNameInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959707"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38497 · function

```
DebugUtilsObjectNameInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator =(VkDebugUtilsObjectNameInfoEXT const & rhs)
```

Границы Ctags · строки 38497–38501

```
38499 Записывает в *this значение *reinterpret_cast<DebugUtilsObjectNameInfoEXT const *>( &rhs )
38500 Возвращает *this
```

<a id="sym-1959708"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38504 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectNameInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 38504–38508

```
38506 Записывает в pNext значение pNext_
38507 Возвращает *this
```

<a id="sym-1959709"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38510 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectNameInfoEXT && VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 38510–38514

```
38512 Записывает в pNext значение pNext_
38513 Возвращает std::move( *this )
```

<a id="sym-1959710"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::setObjectType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38516 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectNameInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::setObjectType(ObjectType objectType_)
```

Границы Ctags · строки 38516–38520

```
38518 Записывает в objectType значение objectType_
38519 Возвращает *this
```

<a id="sym-1959711"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::setObjectType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38522 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectNameInfoEXT && VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::setObjectType(ObjectType objectType_)
```

Границы Ctags · строки 38522–38526

```
38524 Записывает в objectType значение objectType_
38525 Возвращает std::move( *this )
```

<a id="sym-1959712"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::setObjectHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38528 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectNameInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::setObjectHandle(uint64_t objectHandle_)
```

Границы Ctags · строки 38528–38532

```
38530 Записывает в objectHandle значение objectHandle_
38531 Возвращает *this
```

<a id="sym-1959713"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::setObjectHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38534 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectNameInfoEXT && VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::setObjectHandle(uint64_t objectHandle_)
```

Границы Ctags · строки 38534–38538

```
38536 Записывает в objectHandle значение objectHandle_
38537 Возвращает std::move( *this )
```

<a id="sym-1959714"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::setPObjectName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38540 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectNameInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::setPObjectName(const char * pObjectName_)
```

Границы Ctags · строки 38540–38544

```
38542 Записывает в pObjectName значение pObjectName_
38543 Возвращает *this
```

<a id="sym-1959715"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::setPObjectName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38546 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectNameInfoEXT && VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::setPObjectName(const char * pObjectName_)
```

Границы Ctags · строки 38546–38550

```
38548 Записывает в pObjectName значение pObjectName_
38549 Возвращает std::move( *this )
```

<a id="sym-1959716"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator VkDebugUtilsObjectNameInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38553 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator VkDebugUtilsObjectNameInfoEXT const&() const
```

Границы Ctags · строки 38553–38556

```
38555 Возвращает *reinterpret_cast<const VkDebugUtilsObjectNameInfoEXT *>( this )
```

<a id="sym-1959717"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator VkDebugUtilsObjectNameInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38558 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator VkDebugUtilsObjectNameInfoEXT&()
```

Границы Ctags · строки 38558–38561

```
38560 Возвращает *reinterpret_cast<VkDebugUtilsObjectNameInfoEXT *>( this )
```

<a id="sym-1959718"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator VkDebugUtilsObjectNameInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38563 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator VkDebugUtilsObjectNameInfoEXT const*() const
```

Границы Ctags · строки 38563–38566

```
38565 Возвращает reinterpret_cast<const VkDebugUtilsObjectNameInfoEXT *>( this )
```

<a id="sym-1959719"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator VkDebugUtilsObjectNameInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38568 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator VkDebugUtilsObjectNameInfoEXT*()
```

Границы Ctags · строки 38568–38571

```
38570 Возвращает reinterpret_cast<VkDebugUtilsObjectNameInfoEXT *>( this )
```

<a id="sym-1959720"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38574 · function

```
std::tuple<StructureType const &,const void * const &,ObjectType const &,uint64_t const &,const char * const &> VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, objectType, objectHandle, pObjectName . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38574–38577

```
38576 Возвращает std::tie( sType, pNext, objectType, objectHandle, pObjectName )
```

<a id="sym-1959721"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38581 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator <=>(DebugUtilsObjectNameInfoEXT const & rhs) const
```

AST · строки 38581–38596

```
38583 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
38584   Возвращает cmp
38585 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
38586   Возвращает cmp
38587 Если ( auto cmp = objectType <=> rhs.objectType; cmp != 0 )
38588   Возвращает cmp
38589 Если ( auto cmp = objectHandle <=> rhs.objectHandle; cmp != 0 )
38590   Возвращает cmp
38591 Если ( pObjectName != rhs.pObjectName )
38592   Если ( auto cmp = strcmp( pObjectName, rhs.pObjectName ); cmp != 0 )
38593     Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
38595 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1959722"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38599 · function

```
bool VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator ==(DebugUtilsObjectNameInfoEXT const & rhs) const
```

AST · строки 38599–38603

```
38601 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( objectType == rhs.objectType ) && ( objectHandle == rhs.objectHandle ) && ( ( pObjectName == rhs.pObjectName ) || ( strcmp( pObjectName, rhs.pObjectName ) == 0 ) )
```

<a id="sym-1959723"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38605 · function

```
bool VULKAN_HPP_NAMESPACE::DebugUtilsObjectNameInfoEXT::operator !=(DebugUtilsObjectNameInfoEXT const & rhs) const
```

AST · строки 38605–38608

```
38607 Возвращает !operator==( rhs )
```

<a id="sym-1959724"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::DebugUtilsMessengerCallbackDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38642 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::DebugUtilsMessengerCallbackDataEXT(DebugUtilsMessengerCallbackDataFlagsEXT flags_={},const char * pMessageIdName_={},int32_t messageIdNumber_={},const char * pMessage_={},uint32_t queueLabelCount_={},const DebugUtilsLabelEXT * pQueueLabels_={},uint32_t cmdBufLabelCount_={},const DebugUtilsLabelEXT * pCmdBufLabels_={},uint32_t objectCount_={},const DebugUtilsObjectNameInfoEXT * pObjects_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 38642–38665

```
38664 Пустое тело функции.
```

<a id="sym-1959725"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::DebugUtilsMessengerCallbackDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38667 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::DebugUtilsMessengerCallbackDataEXT(DebugUtilsMessengerCallbackDataEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959726"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::DebugUtilsMessengerCallbackDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38669 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::DebugUtilsMessengerCallbackDataEXT(VkDebugUtilsMessengerCallbackDataEXT const & rhs)
```

AST · строки 38669–38672

```
38670 Инициализирует — : DebugUtilsMessengerCallbackDataEXT( *reinterpret_cast<DebugUtilsMessengerCallbackDataEXT const *>( &rhs ) )
38671 Пустое тело функции.
```

<a id="sym-1959727"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::DebugUtilsMessengerCallbackDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38675 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::DebugUtilsMessengerCallbackDataEXT(DebugUtilsMessengerCallbackDataFlagsEXT flags_,const char * pMessageIdName_,int32_t messageIdNumber_,const char * pMessage_,ArrayProxyNoTemporaries<const DebugUtilsLabelEXT> const & queueLabels_,ArrayProxyNoTemporaries<const DebugUtilsLabelEXT> const & cmdBufLabels_={},ArrayProxyNoTemporaries<const DebugUtilsObjectNameInfoEXT> const & objects_={},const void * pNext_=nullptr)
```

AST · строки 38675–38695

```
38683 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , pMessageIdName( pMessageIdName_ ) , messageIdNumber( messageIdNumber_ ) , pMessage( pMessage_ ) , queueLabelCount( static_cast<uint32_t>( queueLabels_.size() ) ) , pQueueLabels( queueLabels_.data() ) , cmdBufLabelCount( static_cast<uint32_t>( cmdBufLabels_.size() ) ) , pCmdBufLabels( cmdBufLabels_.data() ) , objectCount( static_cast<uint32_t>( objects_.size() ) ) , pObjects( objects_.data() )
38694 Пустое тело функции.
```

<a id="sym-1959728"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38698 · prototype

```
DebugUtilsMessengerCallbackDataEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator =(DebugUtilsMessengerCallbackDataEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959729"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38701 · function

```
DebugUtilsMessengerCallbackDataEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator =(VkDebugUtilsMessengerCallbackDataEXT const & rhs)
```

Границы Ctags · строки 38701–38705

```
38703 Записывает в *this значение *reinterpret_cast<DebugUtilsMessengerCallbackDataEXT const *>( &rhs )
38704 Возвращает *this
```

<a id="sym-1959730"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38708 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 38708–38712

```
38710 Записывает в pNext значение pNext_
38711 Возвращает *this
```

<a id="sym-1959731"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38714 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 38714–38718

```
38716 Записывает в pNext значение pNext_
38717 Возвращает std::move( *this )
```

<a id="sym-1959732"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38720 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setFlags(DebugUtilsMessengerCallbackDataFlagsEXT flags_)
```

Границы Ctags · строки 38720–38724

```
38722 Записывает в flags значение flags_
38723 Возвращает *this
```

<a id="sym-1959733"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38726 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setFlags(DebugUtilsMessengerCallbackDataFlagsEXT flags_)
```

Границы Ctags · строки 38726–38730

```
38728 Записывает в flags значение flags_
38729 Возвращает std::move( *this )
```

<a id="sym-1959734"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPMessageIdName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38732 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPMessageIdName(const char * pMessageIdName_)
```

Границы Ctags · строки 38732–38736

```
38734 Записывает в pMessageIdName значение pMessageIdName_
38735 Возвращает *this
```

<a id="sym-1959735"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPMessageIdName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38738 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPMessageIdName(const char * pMessageIdName_)
```

Границы Ctags · строки 38738–38742

```
38740 Записывает в pMessageIdName значение pMessageIdName_
38741 Возвращает std::move( *this )
```

<a id="sym-1959736"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setMessageIdNumber

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38744 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setMessageIdNumber(int32_t messageIdNumber_)
```

Границы Ctags · строки 38744–38748

```
38746 Записывает в messageIdNumber значение messageIdNumber_
38747 Возвращает *this
```

<a id="sym-1959737"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setMessageIdNumber

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38750 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setMessageIdNumber(int32_t messageIdNumber_)
```

Границы Ctags · строки 38750–38754

```
38752 Записывает в messageIdNumber значение messageIdNumber_
38753 Возвращает std::move( *this )
```

<a id="sym-1959738"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPMessage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38756 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPMessage(const char * pMessage_)
```

Границы Ctags · строки 38756–38760

```
38758 Записывает в pMessage значение pMessage_
38759 Возвращает *this
```

<a id="sym-1959739"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPMessage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38762 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPMessage(const char * pMessage_)
```

Границы Ctags · строки 38762–38766

```
38764 Записывает в pMessage значение pMessage_
38765 Возвращает std::move( *this )
```

<a id="sym-1959740"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setQueueLabelCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38768 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setQueueLabelCount(uint32_t queueLabelCount_)
```

Границы Ctags · строки 38768–38772

```
38770 Записывает в queueLabelCount значение queueLabelCount_
38771 Возвращает *this
```

<a id="sym-1959741"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setQueueLabelCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38774 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setQueueLabelCount(uint32_t queueLabelCount_)
```

Границы Ctags · строки 38774–38778

```
38776 Записывает в queueLabelCount значение queueLabelCount_
38777 Возвращает std::move( *this )
```

<a id="sym-1959742"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPQueueLabels

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38780 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPQueueLabels(const DebugUtilsLabelEXT * pQueueLabels_)
```

Границы Ctags · строки 38780–38784

```
38782 Записывает в pQueueLabels значение pQueueLabels_
38783 Возвращает *this
```

<a id="sym-1959743"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPQueueLabels

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38786 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPQueueLabels(const DebugUtilsLabelEXT * pQueueLabels_)
```

Границы Ctags · строки 38786–38790

```
38788 Записывает в pQueueLabels значение pQueueLabels_
38789 Возвращает std::move( *this )
```

<a id="sym-1959744"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setQueueLabels

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38793 · function

```
DebugUtilsMessengerCallbackDataEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setQueueLabels(ArrayProxyNoTemporaries<const DebugUtilsLabelEXT> const & queueLabels_)
```

Границы Ctags · строки 38793–38798

```
38795 Записывает в queueLabelCount значение static_cast<uint32_t>( queueLabels_.size() )
38796 Записывает в pQueueLabels значение queueLabels_.data()
38797 Возвращает *this
```

<a id="sym-1959745"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setCmdBufLabelCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38801 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setCmdBufLabelCount(uint32_t cmdBufLabelCount_)
```

Границы Ctags · строки 38801–38805

```
38803 Записывает в cmdBufLabelCount значение cmdBufLabelCount_
38804 Возвращает *this
```

<a id="sym-1959746"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setCmdBufLabelCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38807 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setCmdBufLabelCount(uint32_t cmdBufLabelCount_)
```

Границы Ctags · строки 38807–38811

```
38809 Записывает в cmdBufLabelCount значение cmdBufLabelCount_
38810 Возвращает std::move( *this )
```

<a id="sym-1959747"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPCmdBufLabels

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38813 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPCmdBufLabels(const DebugUtilsLabelEXT * pCmdBufLabels_)
```

Границы Ctags · строки 38813–38817

```
38815 Записывает в pCmdBufLabels значение pCmdBufLabels_
38816 Возвращает *this
```

<a id="sym-1959748"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPCmdBufLabels

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38819 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPCmdBufLabels(const DebugUtilsLabelEXT * pCmdBufLabels_)
```

Границы Ctags · строки 38819–38823

```
38821 Записывает в pCmdBufLabels значение pCmdBufLabels_
38822 Возвращает std::move( *this )
```

<a id="sym-1959749"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setCmdBufLabels

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38826 · function

```
DebugUtilsMessengerCallbackDataEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setCmdBufLabels(ArrayProxyNoTemporaries<const DebugUtilsLabelEXT> const & cmdBufLabels_)
```

Границы Ctags · строки 38826–38831

```
38828 Записывает в cmdBufLabelCount значение static_cast<uint32_t>( cmdBufLabels_.size() )
38829 Записывает в pCmdBufLabels значение cmdBufLabels_.data()
38830 Возвращает *this
```

<a id="sym-1959750"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setObjectCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38834 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setObjectCount(uint32_t objectCount_)
```

Границы Ctags · строки 38834–38838

```
38836 Записывает в objectCount значение objectCount_
38837 Возвращает *this
```

<a id="sym-1959751"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setObjectCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38840 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setObjectCount(uint32_t objectCount_)
```

Границы Ctags · строки 38840–38844

```
38842 Записывает в objectCount значение objectCount_
38843 Возвращает std::move( *this )
```

<a id="sym-1959752"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPObjects

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38846 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPObjects(const DebugUtilsObjectNameInfoEXT * pObjects_)
```

Границы Ctags · строки 38846–38850

```
38848 Записывает в pObjects значение pObjects_
38849 Возвращает *this
```

<a id="sym-1959753"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPObjects

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38852 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCallbackDataEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setPObjects(const DebugUtilsObjectNameInfoEXT * pObjects_)
```

Границы Ctags · строки 38852–38856

```
38854 Записывает в pObjects значение pObjects_
38855 Возвращает std::move( *this )
```

<a id="sym-1959754"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setObjects

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38859 · function

```
DebugUtilsMessengerCallbackDataEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::setObjects(ArrayProxyNoTemporaries<const DebugUtilsObjectNameInfoEXT> const & objects_)
```

Границы Ctags · строки 38859–38864

```
38861 Записывает в objectCount значение static_cast<uint32_t>( objects_.size() )
38862 Записывает в pObjects значение objects_.data()
38863 Возвращает *this
```

<a id="sym-1959755"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator VkDebugUtilsMessengerCallbackDataEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38868 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator VkDebugUtilsMessengerCallbackDataEXT const&() const
```

Границы Ctags · строки 38868–38871

```
38870 Возвращает *reinterpret_cast<const VkDebugUtilsMessengerCallbackDataEXT *>( this )
```

<a id="sym-1959756"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator VkDebugUtilsMessengerCallbackDataEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38873 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator VkDebugUtilsMessengerCallbackDataEXT&()
```

Границы Ctags · строки 38873–38876

```
38875 Возвращает *reinterpret_cast<VkDebugUtilsMessengerCallbackDataEXT *>( this )
```

<a id="sym-1959757"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator VkDebugUtilsMessengerCallbackDataEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38878 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator VkDebugUtilsMessengerCallbackDataEXT const*() const
```

Границы Ctags · строки 38878–38881

```
38880 Возвращает reinterpret_cast<const VkDebugUtilsMessengerCallbackDataEXT *>( this )
```

<a id="sym-1959758"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator VkDebugUtilsMessengerCallbackDataEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38883 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator VkDebugUtilsMessengerCallbackDataEXT*()
```

Границы Ctags · строки 38883–38886

```
38885 Возвращает reinterpret_cast<VkDebugUtilsMessengerCallbackDataEXT *>( this )
```

<a id="sym-1959759"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38901 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, pMessageIdName, messageIdNumber, pMessage, queueLabelCount, pQueueLabels, cmdBufLabelCount, pCmdBufLabels, objectCount, pObjects . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38901–38905

```
38903 Возвращает std::tie( sType, pNext, flags, pMessageIdName, messageIdNumber, pMessage, queueLabelCount, pQueueLabels, cmdBufLabelCount, pCmdBufLabels, objectCount, pObjects )
```

<a id="sym-1959760"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38909 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator <=>(DebugUtilsMessengerCallbackDataEXT const & rhs) const
```

AST · строки 38909–38939

```
38911 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
38912   Возвращает cmp
38913 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
38914   Возвращает cmp
38915 Если ( auto cmp = flags <=> rhs.flags; cmp != 0 )
38916   Возвращает cmp
38917 Если ( pMessageIdName != rhs.pMessageIdName )
38918   Если ( auto cmp = strcmp( pMessageIdName, rhs.pMessageIdName ); cmp != 0 )
38919     Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
38920 Если ( auto cmp = messageIdNumber <=> rhs.messageIdNumber; cmp != 0 )
38921   Возвращает cmp
38922 Если ( pMessage != rhs.pMessage )
38923   Если ( auto cmp = strcmp( pMessage, rhs.pMessage ); cmp != 0 )
38924     Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
38925 Если ( auto cmp = queueLabelCount <=> rhs.queueLabelCount; cmp != 0 )
38926   Возвращает cmp
38927 Если ( auto cmp = pQueueLabels <=> rhs.pQueueLabels; cmp != 0 )
38928   Возвращает cmp
38929 Если ( auto cmp = cmdBufLabelCount <=> rhs.cmdBufLabelCount; cmp != 0 )
38930   Возвращает cmp
38931 Если ( auto cmp = pCmdBufLabels <=> rhs.pCmdBufLabels; cmp != 0 )
38932   Возвращает cmp
38933 Если ( auto cmp = objectCount <=> rhs.objectCount; cmp != 0 )
38934   Возвращает cmp
38935 Если ( auto cmp = pObjects <=> rhs.pObjects; cmp != 0 )
38936   Возвращает cmp
38938 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1959761"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38942 · function

```
bool VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator ==(DebugUtilsMessengerCallbackDataEXT const & rhs) const
```

AST · строки 38942–38949

```
38944 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( ( pMessageIdName == rhs.pMessageIdName ) || ( strcmp( pMessageIdName, rhs.pMessageIdName ) == 0 ) ) && ( messageIdNumber == rhs.messageIdNumber ) && ( ( pMessage == rhs.pMessage ) || ( strcmp( pMessage, rhs.pMessage ) == 0 ) ) && ( queueLabelCount == rhs.queueLabelCount ) && ( pQueueLabels == rhs.pQueueLabels ) && ( cmdBufLabelCount == rhs.cmdBufLabelCount ) && ( pCmdBufLabels == rhs.pCmdBufLabels ) && ( objectCount == rhs.objectCount ) && ( pObjects == rhs.pObjects )
```

<a id="sym-1959762"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 38951 · function

```
bool VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCallbackDataEXT::operator !=(DebugUtilsMessengerCallbackDataEXT const & rhs) const
```

AST · строки 38951–38954

```
38953 Возвращает !operator==( rhs )
```

<a id="sym-1959763"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::DebugUtilsMessengerCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39000 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::DebugUtilsMessengerCreateInfoEXT(DebugUtilsMessengerCreateFlagsEXT flags_={},DebugUtilsMessageSeverityFlagsEXT messageSeverity_={},DebugUtilsMessageTypeFlagsEXT messageType_={},PFN_DebugUtilsMessengerCallbackEXT pfnUserCallback_={},void * pUserData_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 39000–39013

```
39012 Пустое тело функции.
```

<a id="sym-1959764"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::DebugUtilsMessengerCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39015 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::DebugUtilsMessengerCreateInfoEXT(DebugUtilsMessengerCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959765"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::DebugUtilsMessengerCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39017 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::DebugUtilsMessengerCreateInfoEXT(VkDebugUtilsMessengerCreateInfoEXT const & rhs)
```

AST · строки 39017–39020

```
39018 Инициализирует — : DebugUtilsMessengerCreateInfoEXT( *reinterpret_cast<DebugUtilsMessengerCreateInfoEXT const *>( &rhs ) )
39019 Пустое тело функции.
```

<a id="sym-1959766"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::DebugUtilsMessengerCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39031 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::DebugUtilsMessengerCreateInfoEXT(DebugUtilsMessengerCreateFlagsEXT flags_,DebugUtilsMessageSeverityFlagsEXT messageSeverity_,DebugUtilsMessageTypeFlagsEXT messageType_,PFN_vkDebugUtilsMessengerCallbackEXT pfnUserCallback_,void * pUserData_={},const void * pNext_=nullptr)
```

AST · строки 39031–39040

```
39037 Инициализирует — : DebugUtilsMessengerCreateInfoEXT( flags_, messageSeverity_, messageType_, reinterpret_cast<PFN_DebugUtilsMessengerCallbackEXT>( pfnUserCallback_ ), pUserData_, pNext_ )
39039 Пустое тело функции.
```

<a id="sym-1959767"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39045 · prototype

```
DebugUtilsMessengerCreateInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::operator =(DebugUtilsMessengerCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959768"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39048 · function

```
DebugUtilsMessengerCreateInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::operator =(VkDebugUtilsMessengerCreateInfoEXT const & rhs)
```

Границы Ctags · строки 39048–39052

```
39050 Записывает в *this значение *reinterpret_cast<DebugUtilsMessengerCreateInfoEXT const *>( &rhs )
39051 Возвращает *this
```

<a id="sym-1959769"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39055 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCreateInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 39055–39059

```
39057 Записывает в pNext значение pNext_
39058 Возвращает *this
```

<a id="sym-1959770"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39061 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCreateInfoEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 39061–39065

```
39063 Записывает в pNext значение pNext_
39064 Возвращает std::move( *this )
```

<a id="sym-1959771"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39067 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCreateInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setFlags(DebugUtilsMessengerCreateFlagsEXT flags_)
```

Границы Ctags · строки 39067–39071

```
39069 Записывает в flags значение flags_
39070 Возвращает *this
```

<a id="sym-1959772"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39073 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCreateInfoEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setFlags(DebugUtilsMessengerCreateFlagsEXT flags_)
```

Границы Ctags · строки 39073–39077

```
39075 Записывает в flags значение flags_
39076 Возвращает std::move( *this )
```

<a id="sym-1959773"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setMessageSeverity

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39079 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCreateInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setMessageSeverity(DebugUtilsMessageSeverityFlagsEXT messageSeverity_)
```

Границы Ctags · строки 39079–39083

```
39081 Записывает в messageSeverity значение messageSeverity_
39082 Возвращает *this
```

<a id="sym-1959774"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setMessageSeverity

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39085 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCreateInfoEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setMessageSeverity(DebugUtilsMessageSeverityFlagsEXT messageSeverity_)
```

Границы Ctags · строки 39085–39089

```
39087 Записывает в messageSeverity значение messageSeverity_
39088 Возвращает std::move( *this )
```

<a id="sym-1959775"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setMessageType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39091 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCreateInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setMessageType(DebugUtilsMessageTypeFlagsEXT messageType_)
```

Границы Ctags · строки 39091–39095

```
39093 Записывает в messageType значение messageType_
39094 Возвращает *this
```

<a id="sym-1959776"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setMessageType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39097 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCreateInfoEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setMessageType(DebugUtilsMessageTypeFlagsEXT messageType_)
```

Границы Ctags · строки 39097–39101

```
39099 Записывает в messageType значение messageType_
39100 Возвращает std::move( *this )
```

<a id="sym-1959777"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setPfnUserCallback

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39103 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCreateInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setPfnUserCallback(PFN_DebugUtilsMessengerCallbackEXT pfnUserCallback_)
```

Границы Ctags · строки 39103–39107

```
39105 Записывает в pfnUserCallback значение pfnUserCallback_
39106 Возвращает *this
```

<a id="sym-1959778"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setPfnUserCallback

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39109 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCreateInfoEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setPfnUserCallback(PFN_DebugUtilsMessengerCallbackEXT pfnUserCallback_)
```

Границы Ctags · строки 39109–39113

```
39111 Записывает в pfnUserCallback значение pfnUserCallback_
39112 Возвращает std::move( *this )
```

<a id="sym-1959779"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setPUserData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39115 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCreateInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setPUserData(void * pUserData_)
```

Границы Ctags · строки 39115–39119

```
39117 Записывает в pUserData значение pUserData_
39118 Возвращает *this
```

<a id="sym-1959780"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setPUserData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39121 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsMessengerCreateInfoEXT && VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setPUserData(void * pUserData_)
```

Границы Ctags · строки 39121–39125

```
39123 Записывает в pUserData значение pUserData_
39124 Возвращает std::move( *this )
```

<a id="sym-1959781"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setPfnUserCallback

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39136 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::setPfnUserCallback(PFN_vkDebugUtilsMessengerCallbackEXT pfnUserCallback_)
```

Границы Ctags · строки 39136–39139

```
39138 Возвращает setPfnUserCallback( reinterpret_cast<PFN_DebugUtilsMessengerCallbackEXT>( pfnUserCallback_ ) )
```

<a id="sym-1959782"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::operator VkDebugUtilsMessengerCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39145 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::operator VkDebugUtilsMessengerCreateInfoEXT const&() const
```

Границы Ctags · строки 39145–39148

```
39147 Возвращает *reinterpret_cast<const VkDebugUtilsMessengerCreateInfoEXT *>( this )
```

<a id="sym-1959783"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::operator VkDebugUtilsMessengerCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39150 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::operator VkDebugUtilsMessengerCreateInfoEXT&()
```

Границы Ctags · строки 39150–39153

```
39152 Возвращает *reinterpret_cast<VkDebugUtilsMessengerCreateInfoEXT *>( this )
```

<a id="sym-1959784"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::operator VkDebugUtilsMessengerCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39155 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::operator VkDebugUtilsMessengerCreateInfoEXT const*() const
```

Границы Ctags · строки 39155–39158

```
39157 Возвращает reinterpret_cast<const VkDebugUtilsMessengerCreateInfoEXT *>( this )
```

<a id="sym-1959785"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::operator VkDebugUtilsMessengerCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39160 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::operator VkDebugUtilsMessengerCreateInfoEXT*()
```

Границы Ctags · строки 39160–39163

```
39162 Возвращает reinterpret_cast<VkDebugUtilsMessengerCreateInfoEXT *>( this )
```

<a id="sym-1959786"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39173 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, messageSeverity, messageType, pfnUserCallback, pUserData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39173–39176

```
39175 Возвращает std::tie( sType, pNext, flags, messageSeverity, messageType, pfnUserCallback, pUserData )
```

<a id="sym-1959787"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39179 · function

```
bool VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::operator ==(DebugUtilsMessengerCreateInfoEXT const & rhs) const
```

AST · строки 39179–39187

```
39181 Ветка препроцессора — #if defined( VULKAN_HPP_USE_REFLECT )
39182   Возвращает this->reflect() == rhs.reflect()
39183   Ветка препроцессора — #else
39184     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( messageSeverity == rhs.messageSeverity ) && ( messageType == rhs.messageType ) && ( pfnUserCallback == rhs.pfnUserCallback ) && ( pUserData == rhs.pUserData )
```

<a id="sym-1959788"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39189 · function

```
bool VULKAN_HPP_NAMESPACE::DebugUtilsMessengerCreateInfoEXT::operator !=(DebugUtilsMessengerCreateInfoEXT const & rhs) const
```

AST · строки 39189–39192

```
39191 Возвращает !operator==( rhs )
```

<a id="sym-1959789"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::DebugUtilsObjectTagInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39227 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::DebugUtilsObjectTagInfoEXT(ObjectType objectType_=ObjectType::eUnknown,uint64_t objectHandle_={},uint64_t tagName_={},size_t tagSize_={},const void * pTag_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 39227–39240

```
39239 Пустое тело функции.
```

<a id="sym-1959790"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::DebugUtilsObjectTagInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39242 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::DebugUtilsObjectTagInfoEXT(DebugUtilsObjectTagInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959791"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::DebugUtilsObjectTagInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39244 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::DebugUtilsObjectTagInfoEXT(VkDebugUtilsObjectTagInfoEXT const & rhs)
```

AST · строки 39244–39247

```
39245 Инициализирует — : DebugUtilsObjectTagInfoEXT( *reinterpret_cast<DebugUtilsObjectTagInfoEXT const *>( &rhs ) )
39246 Пустое тело функции.
```

<a id="sym-1959792"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::DebugUtilsObjectTagInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39251 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::DebugUtilsObjectTagInfoEXT(ObjectType objectType_,uint64_t objectHandle_,uint64_t tagName_,ArrayProxyNoTemporaries<const T> const & tag_,const void * pNext_=nullptr)
```

AST · строки 39251–39260

```
39253 Инициализирует — : pNext( pNext_ ) , objectType( objectType_ ) , objectHandle( objectHandle_ ) , tagName( tagName_ ) , tagSize( tag_.size() * sizeof( T ) ) , pTag( tag_.data() )
39259 Пустое тело функции.
```

<a id="sym-1959793"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39263 · prototype

```
DebugUtilsObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator =(DebugUtilsObjectTagInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959794"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39266 · function

```
DebugUtilsObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator =(VkDebugUtilsObjectTagInfoEXT const & rhs)
```

Границы Ctags · строки 39266–39270

```
39268 Записывает в *this значение *reinterpret_cast<DebugUtilsObjectTagInfoEXT const *>( &rhs )
39269 Возвращает *this
```

<a id="sym-1959795"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39273 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 39273–39277

```
39275 Записывает в pNext значение pNext_
39276 Возвращает *this
```

<a id="sym-1959796"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39279 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectTagInfoEXT && VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 39279–39283

```
39281 Записывает в pNext значение pNext_
39282 Возвращает std::move( *this )
```

<a id="sym-1959797"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setObjectType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39285 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setObjectType(ObjectType objectType_)
```

Границы Ctags · строки 39285–39289

```
39287 Записывает в objectType значение objectType_
39288 Возвращает *this
```

<a id="sym-1959798"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setObjectType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39291 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectTagInfoEXT && VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setObjectType(ObjectType objectType_)
```

Границы Ctags · строки 39291–39295

```
39293 Записывает в objectType значение objectType_
39294 Возвращает std::move( *this )
```

<a id="sym-1959799"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setObjectHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39297 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setObjectHandle(uint64_t objectHandle_)
```

Границы Ctags · строки 39297–39301

```
39299 Записывает в objectHandle значение objectHandle_
39300 Возвращает *this
```

<a id="sym-1959800"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setObjectHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39303 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectTagInfoEXT && VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setObjectHandle(uint64_t objectHandle_)
```

Границы Ctags · строки 39303–39307

```
39305 Записывает в objectHandle значение objectHandle_
39306 Возвращает std::move( *this )
```

<a id="sym-1959801"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setTagName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39309 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setTagName(uint64_t tagName_)
```

Границы Ctags · строки 39309–39313

```
39311 Записывает в tagName значение tagName_
39312 Возвращает *this
```

<a id="sym-1959802"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setTagName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39315 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectTagInfoEXT && VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setTagName(uint64_t tagName_)
```

Границы Ctags · строки 39315–39319

```
39317 Записывает в tagName значение tagName_
39318 Возвращает std::move( *this )
```

<a id="sym-1959803"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setTagSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39321 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setTagSize(size_t tagSize_)
```

Границы Ctags · строки 39321–39325

```
39323 Записывает в tagSize значение tagSize_
39324 Возвращает *this
```

<a id="sym-1959804"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setTagSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39327 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectTagInfoEXT && VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setTagSize(size_t tagSize_)
```

Границы Ctags · строки 39327–39331

```
39329 Записывает в tagSize значение tagSize_
39330 Возвращает std::move( *this )
```

<a id="sym-1959805"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setPTag

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39333 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setPTag(const void * pTag_)
```

Границы Ctags · строки 39333–39337

```
39335 Записывает в pTag значение pTag_
39336 Возвращает *this
```

<a id="sym-1959806"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setPTag

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39339 · function

```
VULKAN_HPP_CONSTEXPR_14 DebugUtilsObjectTagInfoEXT && VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setPTag(const void * pTag_)
```

Границы Ctags · строки 39339–39343

```
39341 Записывает в pTag значение pTag_
39342 Возвращает std::move( *this )
```

<a id="sym-1959807"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setTag

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39347 · function

```
DebugUtilsObjectTagInfoEXT & VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::setTag(ArrayProxyNoTemporaries<const T> const & tag_)
```

Границы Ctags · строки 39347–39352

```
39349 Записывает в tagSize значение tag_.size() * sizeof( T )
39350 Записывает в pTag значение tag_.data()
39351 Возвращает *this
```

<a id="sym-1959808"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator VkDebugUtilsObjectTagInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39356 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator VkDebugUtilsObjectTagInfoEXT const&() const
```

Границы Ctags · строки 39356–39359

```
39358 Возвращает *reinterpret_cast<const VkDebugUtilsObjectTagInfoEXT *>( this )
```

<a id="sym-1959809"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator VkDebugUtilsObjectTagInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39361 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator VkDebugUtilsObjectTagInfoEXT&()
```

Границы Ctags · строки 39361–39364

```
39363 Возвращает *reinterpret_cast<VkDebugUtilsObjectTagInfoEXT *>( this )
```

<a id="sym-1959810"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator VkDebugUtilsObjectTagInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39366 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator VkDebugUtilsObjectTagInfoEXT const*() const
```

Границы Ctags · строки 39366–39369

```
39368 Возвращает reinterpret_cast<const VkDebugUtilsObjectTagInfoEXT *>( this )
```

<a id="sym-1959811"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator VkDebugUtilsObjectTagInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39371 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator VkDebugUtilsObjectTagInfoEXT*()
```

Границы Ctags · строки 39371–39374

```
39373 Возвращает reinterpret_cast<VkDebugUtilsObjectTagInfoEXT *>( this )
```

<a id="sym-1959812"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39378 · function

```
VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, objectType, objectHandle, tagName, tagSize, pTag . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39378–39381

```
39380 Возвращает std::tie( sType, pNext, objectType, objectHandle, tagName, tagSize, pTag )
```

<a id="sym-1959813"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39385 · prototype

```
auto VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator <=>(DebugUtilsObjectTagInfoEXT const &) const
```

Явное объявление · строки 39385–39385

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959814"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39387 · function

```
bool VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator ==(DebugUtilsObjectTagInfoEXT const & rhs) const
```

AST · строки 39387–39395

```
39389 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
39390   Возвращает this->reflect() == rhs.reflect()
39391   Ветка препроцессора — # else
39392     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( objectType == rhs.objectType ) && ( objectHandle == rhs.objectHandle ) && ( tagName == rhs.tagName ) && ( tagSize == rhs.tagSize ) && ( pTag == rhs.pTag )
```

<a id="sym-1959815"></a>

## VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39397 · function

```
bool VULKAN_HPP_NAMESPACE::DebugUtilsObjectTagInfoEXT::operator !=(DebugUtilsObjectTagInfoEXT const & rhs) const
```

AST · строки 39397–39400

```
39399 Возвращает !operator==( rhs )
```

<a id="sym-1959816"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::DecompressMemoryRegionEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39433 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::DecompressMemoryRegionEXT(DeviceAddress srcAddress_={},DeviceAddress dstAddress_={},DeviceSize compressedSize_={},DeviceSize decompressedSize_={} )
```

Границы Ctags · строки 39433–39442

```
39441 Пустое тело функции.
```

<a id="sym-1959817"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::DecompressMemoryRegionEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39444 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::DecompressMemoryRegionEXT(DecompressMemoryRegionEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959818"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::DecompressMemoryRegionEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39446 · function

```
VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::DecompressMemoryRegionEXT(VkDecompressMemoryRegionEXT const & rhs)
```

AST · строки 39446–39449

```
39447 Инициализирует — : DecompressMemoryRegionEXT( *reinterpret_cast<DecompressMemoryRegionEXT const *>( &rhs ) )
39448 Пустое тело функции.
```

<a id="sym-1959819"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39451 · prototype

```
DecompressMemoryRegionEXT & VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator =(DecompressMemoryRegionEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959820"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39454 · function

```
DecompressMemoryRegionEXT & VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator =(VkDecompressMemoryRegionEXT const & rhs)
```

Границы Ctags · строки 39454–39458

```
39456 Записывает в *this значение *reinterpret_cast<DecompressMemoryRegionEXT const *>( &rhs )
39457 Возвращает *this
```

<a id="sym-1959821"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::setSrcAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39461 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionEXT & VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::setSrcAddress(DeviceAddress srcAddress_)
```

Границы Ctags · строки 39461–39465

```
39463 Записывает в srcAddress значение srcAddress_
39464 Возвращает *this
```

<a id="sym-1959822"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::setSrcAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39467 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionEXT && VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::setSrcAddress(DeviceAddress srcAddress_)
```

Границы Ctags · строки 39467–39471

```
39469 Записывает в srcAddress значение srcAddress_
39470 Возвращает std::move( *this )
```

<a id="sym-1959823"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::setDstAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39473 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionEXT & VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::setDstAddress(DeviceAddress dstAddress_)
```

Границы Ctags · строки 39473–39477

```
39475 Записывает в dstAddress значение dstAddress_
39476 Возвращает *this
```

<a id="sym-1959824"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::setDstAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39479 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionEXT && VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::setDstAddress(DeviceAddress dstAddress_)
```

Границы Ctags · строки 39479–39483

```
39481 Записывает в dstAddress значение dstAddress_
39482 Возвращает std::move( *this )
```

<a id="sym-1959825"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::setCompressedSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39485 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionEXT & VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::setCompressedSize(DeviceSize compressedSize_)
```

Границы Ctags · строки 39485–39489

```
39487 Записывает в compressedSize значение compressedSize_
39488 Возвращает *this
```

<a id="sym-1959826"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::setCompressedSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39491 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionEXT && VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::setCompressedSize(DeviceSize compressedSize_)
```

Границы Ctags · строки 39491–39495

```
39493 Записывает в compressedSize значение compressedSize_
39494 Возвращает std::move( *this )
```

<a id="sym-1959827"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::setDecompressedSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39497 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionEXT & VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::setDecompressedSize(DeviceSize decompressedSize_)
```

Границы Ctags · строки 39497–39501

```
39499 Записывает в decompressedSize значение decompressedSize_
39500 Возвращает *this
```

<a id="sym-1959828"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::setDecompressedSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39503 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionEXT && VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::setDecompressedSize(DeviceSize decompressedSize_)
```

Границы Ctags · строки 39503–39507

```
39505 Записывает в decompressedSize значение decompressedSize_
39506 Возвращает std::move( *this )
```

<a id="sym-1959829"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator VkDecompressMemoryRegionEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39510 · function

```
VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator VkDecompressMemoryRegionEXT const&() const
```

Границы Ctags · строки 39510–39513

```
39512 Возвращает *reinterpret_cast<const VkDecompressMemoryRegionEXT *>( this )
```

<a id="sym-1959830"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator VkDecompressMemoryRegionEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39515 · function

```
VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator VkDecompressMemoryRegionEXT&()
```

Границы Ctags · строки 39515–39518

```
39517 Возвращает *reinterpret_cast<VkDecompressMemoryRegionEXT *>( this )
```

<a id="sym-1959831"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator VkDecompressMemoryRegionEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39520 · function

```
VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator VkDecompressMemoryRegionEXT const*() const
```

Границы Ctags · строки 39520–39523

```
39522 Возвращает reinterpret_cast<const VkDecompressMemoryRegionEXT *>( this )
```

<a id="sym-1959832"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator VkDecompressMemoryRegionEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39525 · function

```
VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator VkDecompressMemoryRegionEXT*()
```

Границы Ctags · строки 39525–39528

```
39527 Возвращает reinterpret_cast<VkDecompressMemoryRegionEXT *>( this )
```

<a id="sym-1959833"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39531 · function

```
std::tuple<DeviceAddress const &,DeviceAddress const &,DeviceSize const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::reflect() const
```

Возвращает результат std::tie с аргументами  srcAddress, dstAddress, compressedSize, decompressedSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 39531–39534

```
39533 Возвращает std::tie( srcAddress, dstAddress, compressedSize, decompressedSize )
```

<a id="sym-1959834"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39538 · prototype

```
auto VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator <=>(DecompressMemoryRegionEXT const &) const
```

Явное объявление · строки 39538–39538

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959835"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39540 · function

```
bool VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator ==(DecompressMemoryRegionEXT const & rhs) const
```

AST · строки 39540–39548

```
39542 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
39543   Возвращает this->reflect() == rhs.reflect()
39544   Ветка препроцессора — # else
39545     Возвращает ( srcAddress == rhs.srcAddress ) && ( dstAddress == rhs.dstAddress ) && ( compressedSize == rhs.compressedSize ) && ( decompressedSize == rhs.decompressedSize )
```

<a id="sym-1959836"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39550 · function

```
bool VULKAN_HPP_NAMESPACE::DecompressMemoryRegionEXT::operator !=(DecompressMemoryRegionEXT const & rhs) const
```

AST · строки 39550–39553

```
39552 Возвращает !operator==( rhs )
```

<a id="sym-1959837"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::DecompressMemoryInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39580 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::DecompressMemoryInfoEXT(MemoryDecompressionMethodFlagsEXT decompressionMethod_={},uint32_t regionCount_={},const DecompressMemoryRegionEXT * pRegions_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 39580–39589

```
39588 Пустое тело функции.
```

<a id="sym-1959838"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::DecompressMemoryInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39591 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::DecompressMemoryInfoEXT(DecompressMemoryInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959839"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::DecompressMemoryInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39593 · function

```
VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::DecompressMemoryInfoEXT(VkDecompressMemoryInfoEXT const & rhs)
```

AST · строки 39593–39596

```
39594 Инициализирует — : DecompressMemoryInfoEXT( *reinterpret_cast<DecompressMemoryInfoEXT const *>( &rhs ) )
39595 Пустое тело функции.
```

<a id="sym-1959840"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::DecompressMemoryInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39599 · function

```
VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::DecompressMemoryInfoEXT(MemoryDecompressionMethodFlagsEXT decompressionMethod_,ArrayProxyNoTemporaries<const DecompressMemoryRegionEXT> const & regions_,const void * pNext_=nullptr)
```

AST · строки 39599–39604

```
39602 Инициализирует — : pNext( pNext_ ), decompressionMethod( decompressionMethod_ ), regionCount( static_cast<uint32_t>( regions_.size() ) ), pRegions( regions_.data() )
39603 Пустое тело функции.
```

<a id="sym-1959841"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39607 · prototype

```
DecompressMemoryInfoEXT & VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator =(DecompressMemoryInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959842"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39610 · function

```
DecompressMemoryInfoEXT & VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator =(VkDecompressMemoryInfoEXT const & rhs)
```

Границы Ctags · строки 39610–39614

```
39612 Записывает в *this значение *reinterpret_cast<DecompressMemoryInfoEXT const *>( &rhs )
39613 Возвращает *this
```

<a id="sym-1959843"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39617 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryInfoEXT & VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 39617–39621

```
39619 Записывает в pNext значение pNext_
39620 Возвращает *this
```

<a id="sym-1959844"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39623 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryInfoEXT && VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 39623–39627

```
39625 Записывает в pNext значение pNext_
39626 Возвращает std::move( *this )
```

<a id="sym-1959845"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setDecompressionMethod

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39629 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryInfoEXT & VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setDecompressionMethod(MemoryDecompressionMethodFlagsEXT decompressionMethod_)
```

Границы Ctags · строки 39629–39633

```
39631 Записывает в decompressionMethod значение decompressionMethod_
39632 Возвращает *this
```

<a id="sym-1959846"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setDecompressionMethod

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39635 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryInfoEXT && VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setDecompressionMethod(MemoryDecompressionMethodFlagsEXT decompressionMethod_)
```

Границы Ctags · строки 39635–39639

```
39637 Записывает в decompressionMethod значение decompressionMethod_
39638 Возвращает std::move( *this )
```

<a id="sym-1959847"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setRegionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39641 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryInfoEXT & VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setRegionCount(uint32_t regionCount_)
```

Границы Ctags · строки 39641–39645

```
39643 Записывает в regionCount значение regionCount_
39644 Возвращает *this
```

<a id="sym-1959848"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setRegionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39647 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryInfoEXT && VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setRegionCount(uint32_t regionCount_)
```

Границы Ctags · строки 39647–39651

```
39649 Записывает в regionCount значение regionCount_
39650 Возвращает std::move( *this )
```

<a id="sym-1959849"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setPRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39653 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryInfoEXT & VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setPRegions(const DecompressMemoryRegionEXT * pRegions_)
```

Границы Ctags · строки 39653–39657

```
39655 Записывает в pRegions значение pRegions_
39656 Возвращает *this
```

<a id="sym-1959850"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setPRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39659 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryInfoEXT && VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setPRegions(const DecompressMemoryRegionEXT * pRegions_)
```

Границы Ctags · строки 39659–39663

```
39661 Записывает в pRegions значение pRegions_
39662 Возвращает std::move( *this )
```

<a id="sym-1959851"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39666 · function

```
DecompressMemoryInfoEXT & VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::setRegions(ArrayProxyNoTemporaries<const DecompressMemoryRegionEXT> const & regions_)
```

Границы Ctags · строки 39666–39671

```
39668 Записывает в regionCount значение static_cast<uint32_t>( regions_.size() )
39669 Записывает в pRegions значение regions_.data()
39670 Возвращает *this
```

<a id="sym-1959852"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator VkDecompressMemoryInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39675 · function

```
VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator VkDecompressMemoryInfoEXT const&() const
```

Границы Ctags · строки 39675–39678

```
39677 Возвращает *reinterpret_cast<const VkDecompressMemoryInfoEXT *>( this )
```

<a id="sym-1959853"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator VkDecompressMemoryInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39680 · function

```
VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator VkDecompressMemoryInfoEXT&()
```

Границы Ctags · строки 39680–39683

```
39682 Возвращает *reinterpret_cast<VkDecompressMemoryInfoEXT *>( this )
```

<a id="sym-1959854"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator VkDecompressMemoryInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39685 · function

```
VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator VkDecompressMemoryInfoEXT const*() const
```

Границы Ctags · строки 39685–39688

```
39687 Возвращает reinterpret_cast<const VkDecompressMemoryInfoEXT *>( this )
```

<a id="sym-1959855"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator VkDecompressMemoryInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39690 · function

```
VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator VkDecompressMemoryInfoEXT*()
```

Границы Ctags · строки 39690–39693

```
39692 Возвращает reinterpret_cast<VkDecompressMemoryInfoEXT *>( this )
```

<a id="sym-1959856"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39698 · function

```
std::tuple<StructureType const &,const void * const &,MemoryDecompressionMethodFlagsEXT const &,uint32_t const &,const DecompressMemoryRegionEXT * const &> VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, decompressionMethod, regionCount, pRegions . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39698–39701

```
39700 Возвращает std::tie( sType, pNext, decompressionMethod, regionCount, pRegions )
```

<a id="sym-1959857"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39705 · prototype

```
auto VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator <=>(DecompressMemoryInfoEXT const &) const
```

Явное объявление · строки 39705–39705

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959858"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39707 · function

```
bool VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator ==(DecompressMemoryInfoEXT const & rhs) const
```

AST · строки 39707–39715

```
39709 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
39710   Возвращает this->reflect() == rhs.reflect()
39711   Ветка препроцессора — # else
39712     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( decompressionMethod == rhs.decompressionMethod ) && ( regionCount == rhs.regionCount ) && ( pRegions == rhs.pRegions )
```

<a id="sym-1959859"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39717 · function

```
bool VULKAN_HPP_NAMESPACE::DecompressMemoryInfoEXT::operator !=(DecompressMemoryInfoEXT const & rhs) const
```

AST · строки 39717–39720

```
39719 Возвращает !operator==( rhs )
```

<a id="sym-1959860"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::DecompressMemoryRegionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39751 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::DecompressMemoryRegionNV(DeviceAddress srcAddress_={},DeviceAddress dstAddress_={},DeviceSize compressedSize_={},DeviceSize decompressedSize_={},MemoryDecompressionMethodFlagsNV decompressionMethod_={} )
```

Границы Ctags · строки 39751–39762

```
39761 Пустое тело функции.
```

<a id="sym-1959861"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::DecompressMemoryRegionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39764 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::DecompressMemoryRegionNV(DecompressMemoryRegionNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959862"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::DecompressMemoryRegionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39766 · function

```
VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::DecompressMemoryRegionNV(VkDecompressMemoryRegionNV const & rhs)
```

AST · строки 39766–39769

```
39767 Инициализирует — : DecompressMemoryRegionNV( *reinterpret_cast<DecompressMemoryRegionNV const *>( &rhs ) )
39768 Пустое тело функции.
```

<a id="sym-1959863"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39771 · prototype

```
DecompressMemoryRegionNV & VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator =(DecompressMemoryRegionNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959864"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39774 · function

```
DecompressMemoryRegionNV & VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator =(VkDecompressMemoryRegionNV const & rhs)
```

Границы Ctags · строки 39774–39778

```
39776 Записывает в *this значение *reinterpret_cast<DecompressMemoryRegionNV const *>( &rhs )
39777 Возвращает *this
```

<a id="sym-1959865"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setSrcAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39781 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionNV & VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setSrcAddress(DeviceAddress srcAddress_)
```

Границы Ctags · строки 39781–39785

```
39783 Записывает в srcAddress значение srcAddress_
39784 Возвращает *this
```

<a id="sym-1959866"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setSrcAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39787 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionNV && VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setSrcAddress(DeviceAddress srcAddress_)
```

Границы Ctags · строки 39787–39791

```
39789 Записывает в srcAddress значение srcAddress_
39790 Возвращает std::move( *this )
```

<a id="sym-1959867"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setDstAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39793 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionNV & VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setDstAddress(DeviceAddress dstAddress_)
```

Границы Ctags · строки 39793–39797

```
39795 Записывает в dstAddress значение dstAddress_
39796 Возвращает *this
```

<a id="sym-1959868"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setDstAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39799 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionNV && VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setDstAddress(DeviceAddress dstAddress_)
```

Границы Ctags · строки 39799–39803

```
39801 Записывает в dstAddress значение dstAddress_
39802 Возвращает std::move( *this )
```

<a id="sym-1959869"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setCompressedSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39805 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionNV & VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setCompressedSize(DeviceSize compressedSize_)
```

Границы Ctags · строки 39805–39809

```
39807 Записывает в compressedSize значение compressedSize_
39808 Возвращает *this
```

<a id="sym-1959870"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setCompressedSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39811 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionNV && VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setCompressedSize(DeviceSize compressedSize_)
```

Границы Ctags · строки 39811–39815

```
39813 Записывает в compressedSize значение compressedSize_
39814 Возвращает std::move( *this )
```

<a id="sym-1959871"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setDecompressedSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39817 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionNV & VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setDecompressedSize(DeviceSize decompressedSize_)
```

Границы Ctags · строки 39817–39821

```
39819 Записывает в decompressedSize значение decompressedSize_
39820 Возвращает *this
```

<a id="sym-1959872"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setDecompressedSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39823 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionNV && VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setDecompressedSize(DeviceSize decompressedSize_)
```

Границы Ctags · строки 39823–39827

```
39825 Записывает в decompressedSize значение decompressedSize_
39826 Возвращает std::move( *this )
```

<a id="sym-1959873"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setDecompressionMethod

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39829 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionNV & VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setDecompressionMethod(MemoryDecompressionMethodFlagsNV decompressionMethod_)
```

Границы Ctags · строки 39829–39833

```
39831 Записывает в decompressionMethod значение decompressionMethod_
39832 Возвращает *this
```

<a id="sym-1959874"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setDecompressionMethod

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39835 · function

```
VULKAN_HPP_CONSTEXPR_14 DecompressMemoryRegionNV && VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::setDecompressionMethod(MemoryDecompressionMethodFlagsNV decompressionMethod_)
```

Границы Ctags · строки 39835–39839

```
39837 Записывает в decompressionMethod значение decompressionMethod_
39838 Возвращает std::move( *this )
```

<a id="sym-1959875"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator VkDecompressMemoryRegionNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39842 · function

```
VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator VkDecompressMemoryRegionNV const&() const
```

Границы Ctags · строки 39842–39845

```
39844 Возвращает *reinterpret_cast<const VkDecompressMemoryRegionNV *>( this )
```

<a id="sym-1959876"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator VkDecompressMemoryRegionNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39847 · function

```
VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator VkDecompressMemoryRegionNV&()
```

Границы Ctags · строки 39847–39850

```
39849 Возвращает *reinterpret_cast<VkDecompressMemoryRegionNV *>( this )
```

<a id="sym-1959877"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator VkDecompressMemoryRegionNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39852 · function

```
VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator VkDecompressMemoryRegionNV const*() const
```

Границы Ctags · строки 39852–39855

```
39854 Возвращает reinterpret_cast<const VkDecompressMemoryRegionNV *>( this )
```

<a id="sym-1959878"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator VkDecompressMemoryRegionNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39857 · function

```
VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator VkDecompressMemoryRegionNV*()
```

Границы Ctags · строки 39857–39860

```
39859 Возвращает reinterpret_cast<VkDecompressMemoryRegionNV *>( this )
```

<a id="sym-1959879"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39864 · function

```
std::tuple<DeviceAddress const &,DeviceAddress const &,DeviceSize const &,DeviceSize const &,MemoryDecompressionMethodFlagsNV const &> VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::reflect() const
```

Возвращает результат std::tie с аргументами  srcAddress, dstAddress, compressedSize, decompressedSize, decompressionMethod . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39864–39867

```
39866 Возвращает std::tie( srcAddress, dstAddress, compressedSize, decompressedSize, decompressionMethod )
```

<a id="sym-1959880"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39871 · prototype

```
auto VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator <=>(DecompressMemoryRegionNV const &) const
```

Явное объявление · строки 39871–39871

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959881"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39873 · function

```
bool VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator ==(DecompressMemoryRegionNV const & rhs) const
```

AST · строки 39873–39881

```
39875 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
39876   Возвращает this->reflect() == rhs.reflect()
39877   Ветка препроцессора — # else
39878     Возвращает ( srcAddress == rhs.srcAddress ) && ( dstAddress == rhs.dstAddress ) && ( compressedSize == rhs.compressedSize ) && ( decompressedSize == rhs.decompressedSize ) && ( decompressionMethod == rhs.decompressionMethod )
```

<a id="sym-1959882"></a>

## VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39883 · function

```
bool VULKAN_HPP_NAMESPACE::DecompressMemoryRegionNV::operator !=(DecompressMemoryRegionNV const & rhs) const
```

AST · строки 39883–39886

```
39885 Возвращает !operator==( rhs )
```

<a id="sym-1959883"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::DedicatedAllocationBufferCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39915 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::DedicatedAllocationBufferCreateInfoNV(Bool32 dedicatedAllocation_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 39915–39919

```
39918 Пустое тело функции.
```

<a id="sym-1959884"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::DedicatedAllocationBufferCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39921 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::DedicatedAllocationBufferCreateInfoNV(DedicatedAllocationBufferCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959885"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::DedicatedAllocationBufferCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39923 · function

```
VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::DedicatedAllocationBufferCreateInfoNV(VkDedicatedAllocationBufferCreateInfoNV const & rhs)
```

AST · строки 39923–39926

```
39924 Инициализирует — : DedicatedAllocationBufferCreateInfoNV( *reinterpret_cast<DedicatedAllocationBufferCreateInfoNV const *>( &rhs ) )
39925 Пустое тело функции.
```

<a id="sym-1959886"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39928 · prototype

```
DedicatedAllocationBufferCreateInfoNV & VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator =(DedicatedAllocationBufferCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959887"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39931 · function

```
DedicatedAllocationBufferCreateInfoNV & VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator =(VkDedicatedAllocationBufferCreateInfoNV const & rhs)
```

Границы Ctags · строки 39931–39935

```
39933 Записывает в *this значение *reinterpret_cast<DedicatedAllocationBufferCreateInfoNV const *>( &rhs )
39934 Возвращает *this
```

<a id="sym-1959888"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39938 · function

```
VULKAN_HPP_CONSTEXPR_14 DedicatedAllocationBufferCreateInfoNV & VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 39938–39942

```
39940 Записывает в pNext значение pNext_
39941 Возвращает *this
```

<a id="sym-1959889"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39944 · function

```
VULKAN_HPP_CONSTEXPR_14 DedicatedAllocationBufferCreateInfoNV && VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 39944–39948

```
39946 Записывает в pNext значение pNext_
39947 Возвращает std::move( *this )
```

<a id="sym-1959890"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::setDedicatedAllocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39950 · function

```
VULKAN_HPP_CONSTEXPR_14 DedicatedAllocationBufferCreateInfoNV & VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::setDedicatedAllocation(Bool32 dedicatedAllocation_)
```

Границы Ctags · строки 39950–39954

```
39952 Записывает в dedicatedAllocation значение dedicatedAllocation_
39953 Возвращает *this
```

<a id="sym-1959891"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::setDedicatedAllocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39956 · function

```
VULKAN_HPP_CONSTEXPR_14 DedicatedAllocationBufferCreateInfoNV && VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::setDedicatedAllocation(Bool32 dedicatedAllocation_)
```

Границы Ctags · строки 39956–39960

```
39958 Записывает в dedicatedAllocation значение dedicatedAllocation_
39959 Возвращает std::move( *this )
```

<a id="sym-1959892"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator VkDedicatedAllocationBufferCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39963 · function

```
VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator VkDedicatedAllocationBufferCreateInfoNV const&() const
```

Границы Ctags · строки 39963–39966

```
39965 Возвращает *reinterpret_cast<const VkDedicatedAllocationBufferCreateInfoNV *>( this )
```

<a id="sym-1959893"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator VkDedicatedAllocationBufferCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39968 · function

```
VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator VkDedicatedAllocationBufferCreateInfoNV&()
```

Границы Ctags · строки 39968–39971

```
39970 Возвращает *reinterpret_cast<VkDedicatedAllocationBufferCreateInfoNV *>( this )
```

<a id="sym-1959894"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator VkDedicatedAllocationBufferCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39973 · function

```
VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator VkDedicatedAllocationBufferCreateInfoNV const*() const
```

Границы Ctags · строки 39973–39976

```
39975 Возвращает reinterpret_cast<const VkDedicatedAllocationBufferCreateInfoNV *>( this )
```

<a id="sym-1959895"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator VkDedicatedAllocationBufferCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39978 · function

```
VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator VkDedicatedAllocationBufferCreateInfoNV*()
```

Границы Ctags · строки 39978–39981

```
39980 Возвращает reinterpret_cast<VkDedicatedAllocationBufferCreateInfoNV *>( this )
```

<a id="sym-1959896"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39984 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, dedicatedAllocation . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 39984–39987

```
39986 Возвращает std::tie( sType, pNext, dedicatedAllocation )
```

<a id="sym-1959897"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39991 · prototype

```
auto VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator <=>(DedicatedAllocationBufferCreateInfoNV const &) const
```

Явное объявление · строки 39991–39991

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959898"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 39993 · function

```
bool VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator ==(DedicatedAllocationBufferCreateInfoNV const & rhs) const
```

AST · строки 39993–40000

```
39995 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
39996   Возвращает this->reflect() == rhs.reflect()
39997   Ветка препроцессора — # else
39998     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( dedicatedAllocation == rhs.dedicatedAllocation )
```

<a id="sym-1959899"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40002 · function

```
bool VULKAN_HPP_NAMESPACE::DedicatedAllocationBufferCreateInfoNV::operator !=(DedicatedAllocationBufferCreateInfoNV const & rhs) const
```

AST · строки 40002–40005

```
40004 Возвращает !operator==( rhs )
```

<a id="sym-1959900"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::DedicatedAllocationImageCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40038 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::DedicatedAllocationImageCreateInfoNV(Bool32 dedicatedAllocation_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 40038–40042

```
40041 Пустое тело функции.
```

<a id="sym-1959901"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::DedicatedAllocationImageCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40044 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::DedicatedAllocationImageCreateInfoNV(DedicatedAllocationImageCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959902"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::DedicatedAllocationImageCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40046 · function

```
VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::DedicatedAllocationImageCreateInfoNV(VkDedicatedAllocationImageCreateInfoNV const & rhs)
```

AST · строки 40046–40049

```
40047 Инициализирует — : DedicatedAllocationImageCreateInfoNV( *reinterpret_cast<DedicatedAllocationImageCreateInfoNV const *>( &rhs ) )
40048 Пустое тело функции.
```

<a id="sym-1959903"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40051 · prototype

```
DedicatedAllocationImageCreateInfoNV & VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator =(DedicatedAllocationImageCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959904"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40054 · function

```
DedicatedAllocationImageCreateInfoNV & VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator =(VkDedicatedAllocationImageCreateInfoNV const & rhs)
```

Границы Ctags · строки 40054–40058

```
40056 Записывает в *this значение *reinterpret_cast<DedicatedAllocationImageCreateInfoNV const *>( &rhs )
40057 Возвращает *this
```

<a id="sym-1959905"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40061 · function

```
VULKAN_HPP_CONSTEXPR_14 DedicatedAllocationImageCreateInfoNV & VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 40061–40065

```
40063 Записывает в pNext значение pNext_
40064 Возвращает *this
```

<a id="sym-1959906"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40067 · function

```
VULKAN_HPP_CONSTEXPR_14 DedicatedAllocationImageCreateInfoNV && VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 40067–40071

```
40069 Записывает в pNext значение pNext_
40070 Возвращает std::move( *this )
```

<a id="sym-1959907"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::setDedicatedAllocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40073 · function

```
VULKAN_HPP_CONSTEXPR_14 DedicatedAllocationImageCreateInfoNV & VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::setDedicatedAllocation(Bool32 dedicatedAllocation_)
```

Границы Ctags · строки 40073–40077

```
40075 Записывает в dedicatedAllocation значение dedicatedAllocation_
40076 Возвращает *this
```

<a id="sym-1959908"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::setDedicatedAllocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40079 · function

```
VULKAN_HPP_CONSTEXPR_14 DedicatedAllocationImageCreateInfoNV && VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::setDedicatedAllocation(Bool32 dedicatedAllocation_)
```

Границы Ctags · строки 40079–40083

```
40081 Записывает в dedicatedAllocation значение dedicatedAllocation_
40082 Возвращает std::move( *this )
```

<a id="sym-1959909"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator VkDedicatedAllocationImageCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40086 · function

```
VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator VkDedicatedAllocationImageCreateInfoNV const&() const
```

Границы Ctags · строки 40086–40089

```
40088 Возвращает *reinterpret_cast<const VkDedicatedAllocationImageCreateInfoNV *>( this )
```

<a id="sym-1959910"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator VkDedicatedAllocationImageCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40091 · function

```
VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator VkDedicatedAllocationImageCreateInfoNV&()
```

Границы Ctags · строки 40091–40094

```
40093 Возвращает *reinterpret_cast<VkDedicatedAllocationImageCreateInfoNV *>( this )
```

<a id="sym-1959911"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator VkDedicatedAllocationImageCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40096 · function

```
VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator VkDedicatedAllocationImageCreateInfoNV const*() const
```

Границы Ctags · строки 40096–40099

```
40098 Возвращает reinterpret_cast<const VkDedicatedAllocationImageCreateInfoNV *>( this )
```

<a id="sym-1959912"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator VkDedicatedAllocationImageCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40101 · function

```
VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator VkDedicatedAllocationImageCreateInfoNV*()
```

Границы Ctags · строки 40101–40104

```
40103 Возвращает reinterpret_cast<VkDedicatedAllocationImageCreateInfoNV *>( this )
```

<a id="sym-1959913"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40107 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, dedicatedAllocation . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40107–40110

```
40109 Возвращает std::tie( sType, pNext, dedicatedAllocation )
```

<a id="sym-1959914"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40114 · prototype

```
auto VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator <=>(DedicatedAllocationImageCreateInfoNV const &) const
```

Явное объявление · строки 40114–40114

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959915"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40116 · function

```
bool VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator ==(DedicatedAllocationImageCreateInfoNV const & rhs) const
```

AST · строки 40116–40123

```
40118 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
40119   Возвращает this->reflect() == rhs.reflect()
40120   Ветка препроцессора — # else
40121     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( dedicatedAllocation == rhs.dedicatedAllocation )
```

<a id="sym-1959916"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40125 · function

```
bool VULKAN_HPP_NAMESPACE::DedicatedAllocationImageCreateInfoNV::operator !=(DedicatedAllocationImageCreateInfoNV const & rhs) const
```

AST · строки 40125–40128

```
40127 Возвращает !operator==( rhs )
```

<a id="sym-1959917"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::DedicatedAllocationMemoryAllocateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40161 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::DedicatedAllocationMemoryAllocateInfoNV(Image image_={},Buffer buffer_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 40161–40166

```
40165 Пустое тело функции.
```

<a id="sym-1959918"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::DedicatedAllocationMemoryAllocateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40168 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::DedicatedAllocationMemoryAllocateInfoNV(DedicatedAllocationMemoryAllocateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959919"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::DedicatedAllocationMemoryAllocateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40170 · function

```
VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::DedicatedAllocationMemoryAllocateInfoNV(VkDedicatedAllocationMemoryAllocateInfoNV const & rhs)
```

AST · строки 40170–40173

```
40171 Инициализирует — : DedicatedAllocationMemoryAllocateInfoNV( *reinterpret_cast<DedicatedAllocationMemoryAllocateInfoNV const *>( &rhs ) )
40172 Пустое тело функции.
```

<a id="sym-1959920"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40175 · prototype

```
DedicatedAllocationMemoryAllocateInfoNV & VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator =(DedicatedAllocationMemoryAllocateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959921"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40178 · function

```
DedicatedAllocationMemoryAllocateInfoNV & VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator =(VkDedicatedAllocationMemoryAllocateInfoNV const & rhs)
```

Границы Ctags · строки 40178–40182

```
40180 Записывает в *this значение *reinterpret_cast<DedicatedAllocationMemoryAllocateInfoNV const *>( &rhs )
40181 Возвращает *this
```

<a id="sym-1959922"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40185 · function

```
VULKAN_HPP_CONSTEXPR_14 DedicatedAllocationMemoryAllocateInfoNV & VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 40185–40189

```
40187 Записывает в pNext значение pNext_
40188 Возвращает *this
```

<a id="sym-1959923"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40191 · function

```
VULKAN_HPP_CONSTEXPR_14 DedicatedAllocationMemoryAllocateInfoNV && VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 40191–40195

```
40193 Записывает в pNext значение pNext_
40194 Возвращает std::move( *this )
```

<a id="sym-1959924"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::setImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40197 · function

```
VULKAN_HPP_CONSTEXPR_14 DedicatedAllocationMemoryAllocateInfoNV & VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::setImage(Image image_)
```

Границы Ctags · строки 40197–40201

```
40199 Записывает в image значение image_
40200 Возвращает *this
```

<a id="sym-1959925"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::setImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40203 · function

```
VULKAN_HPP_CONSTEXPR_14 DedicatedAllocationMemoryAllocateInfoNV && VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::setImage(Image image_)
```

Границы Ctags · строки 40203–40207

```
40205 Записывает в image значение image_
40206 Возвращает std::move( *this )
```

<a id="sym-1959926"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40209 · function

```
VULKAN_HPP_CONSTEXPR_14 DedicatedAllocationMemoryAllocateInfoNV & VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 40209–40213

```
40211 Записывает в buffer значение buffer_
40212 Возвращает *this
```

<a id="sym-1959927"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40215 · function

```
VULKAN_HPP_CONSTEXPR_14 DedicatedAllocationMemoryAllocateInfoNV && VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 40215–40219

```
40217 Записывает в buffer значение buffer_
40218 Возвращает std::move( *this )
```

<a id="sym-1959928"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator VkDedicatedAllocationMemoryAllocateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40222 · function

```
VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator VkDedicatedAllocationMemoryAllocateInfoNV const&() const
```

Границы Ctags · строки 40222–40225

```
40224 Возвращает *reinterpret_cast<const VkDedicatedAllocationMemoryAllocateInfoNV *>( this )
```

<a id="sym-1959929"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator VkDedicatedAllocationMemoryAllocateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40227 · function

```
VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator VkDedicatedAllocationMemoryAllocateInfoNV&()
```

Границы Ctags · строки 40227–40230

```
40229 Возвращает *reinterpret_cast<VkDedicatedAllocationMemoryAllocateInfoNV *>( this )
```

<a id="sym-1959930"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator VkDedicatedAllocationMemoryAllocateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40232 · function

```
VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator VkDedicatedAllocationMemoryAllocateInfoNV const*() const
```

Границы Ctags · строки 40232–40235

```
40234 Возвращает reinterpret_cast<const VkDedicatedAllocationMemoryAllocateInfoNV *>( this )
```

<a id="sym-1959931"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator VkDedicatedAllocationMemoryAllocateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40237 · function

```
VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator VkDedicatedAllocationMemoryAllocateInfoNV*()
```

Границы Ctags · строки 40237–40240

```
40239 Возвращает reinterpret_cast<VkDedicatedAllocationMemoryAllocateInfoNV *>( this )
```

<a id="sym-1959932"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40243 · function

```
std::tuple<StructureType const &,const void * const &,Image const &,Buffer const &> VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, image, buffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40243–40246

```
40245 Возвращает std::tie( sType, pNext, image, buffer )
```

<a id="sym-1959933"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40250 · prototype

```
auto VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator <=>(DedicatedAllocationMemoryAllocateInfoNV const &) const
```

Явное объявление · строки 40250–40250

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959934"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40252 · function

```
bool VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator ==(DedicatedAllocationMemoryAllocateInfoNV const & rhs) const
```

AST · строки 40252–40259

```
40254 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
40255   Возвращает this->reflect() == rhs.reflect()
40256   Ветка препроцессора — # else
40257     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( image == rhs.image ) && ( buffer == rhs.buffer )
```

<a id="sym-1959935"></a>

## VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40261 · function

```
bool VULKAN_HPP_NAMESPACE::DedicatedAllocationMemoryAllocateInfoNV::operator !=(DedicatedAllocationMemoryAllocateInfoNV const & rhs) const
```

AST · строки 40261–40264

```
40263 Возвращает !operator==( rhs )
```

<a id="sym-1959936"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::MemoryBarrier2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40297 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryBarrier2::MemoryBarrier2(PipelineStageFlags2 srcStageMask_={},AccessFlags2 srcAccessMask_={},PipelineStageFlags2 dstStageMask_={},AccessFlags2 dstAccessMask_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 40297–40308

```
40307 Пустое тело функции.
```

<a id="sym-1959937"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::MemoryBarrier2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40310 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryBarrier2::MemoryBarrier2(MemoryBarrier2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959938"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::MemoryBarrier2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40312 · function

```
VULKAN_HPP_NAMESPACE::MemoryBarrier2::MemoryBarrier2(VkMemoryBarrier2 const & rhs)
```

AST · строки 40312–40312

```
40312 Инициализирует — : MemoryBarrier2( *reinterpret_cast<MemoryBarrier2 const *>( &rhs ) )
40312 Пустое тело функции.
```

<a id="sym-1959939"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40314 · prototype

```
MemoryBarrier2 & VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator =(MemoryBarrier2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959940"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40317 · function

```
MemoryBarrier2 & VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator =(VkMemoryBarrier2 const & rhs)
```

Границы Ctags · строки 40317–40321

```
40319 Записывает в *this значение *reinterpret_cast<MemoryBarrier2 const *>( &rhs )
40320 Возвращает *this
```

<a id="sym-1959941"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40324 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrier2 & VULKAN_HPP_NAMESPACE::MemoryBarrier2::setPNext(const void * pNext_)
```

Границы Ctags · строки 40324–40328

```
40326 Записывает в pNext значение pNext_
40327 Возвращает *this
```

<a id="sym-1959942"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40330 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrier2 && VULKAN_HPP_NAMESPACE::MemoryBarrier2::setPNext(const void * pNext_)
```

Границы Ctags · строки 40330–40334

```
40332 Записывает в pNext значение pNext_
40333 Возвращает std::move( *this )
```

<a id="sym-1959943"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::setSrcStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40336 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrier2 & VULKAN_HPP_NAMESPACE::MemoryBarrier2::setSrcStageMask(PipelineStageFlags2 srcStageMask_)
```

Границы Ctags · строки 40336–40340

```
40338 Записывает в srcStageMask значение srcStageMask_
40339 Возвращает *this
```

<a id="sym-1959944"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::setSrcStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40342 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrier2 && VULKAN_HPP_NAMESPACE::MemoryBarrier2::setSrcStageMask(PipelineStageFlags2 srcStageMask_)
```

Границы Ctags · строки 40342–40346

```
40344 Записывает в srcStageMask значение srcStageMask_
40345 Возвращает std::move( *this )
```

<a id="sym-1959945"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::setSrcAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40348 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrier2 & VULKAN_HPP_NAMESPACE::MemoryBarrier2::setSrcAccessMask(AccessFlags2 srcAccessMask_)
```

Границы Ctags · строки 40348–40352

```
40350 Записывает в srcAccessMask значение srcAccessMask_
40351 Возвращает *this
```

<a id="sym-1959946"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::setSrcAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40354 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrier2 && VULKAN_HPP_NAMESPACE::MemoryBarrier2::setSrcAccessMask(AccessFlags2 srcAccessMask_)
```

Границы Ctags · строки 40354–40358

```
40356 Записывает в srcAccessMask значение srcAccessMask_
40357 Возвращает std::move( *this )
```

<a id="sym-1959947"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::setDstStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40360 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrier2 & VULKAN_HPP_NAMESPACE::MemoryBarrier2::setDstStageMask(PipelineStageFlags2 dstStageMask_)
```

Границы Ctags · строки 40360–40364

```
40362 Записывает в dstStageMask значение dstStageMask_
40363 Возвращает *this
```

<a id="sym-1959948"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::setDstStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40366 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrier2 && VULKAN_HPP_NAMESPACE::MemoryBarrier2::setDstStageMask(PipelineStageFlags2 dstStageMask_)
```

Границы Ctags · строки 40366–40370

```
40368 Записывает в dstStageMask значение dstStageMask_
40369 Возвращает std::move( *this )
```

<a id="sym-1959949"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::setDstAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40372 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrier2 & VULKAN_HPP_NAMESPACE::MemoryBarrier2::setDstAccessMask(AccessFlags2 dstAccessMask_)
```

Границы Ctags · строки 40372–40376

```
40374 Записывает в dstAccessMask значение dstAccessMask_
40375 Возвращает *this
```

<a id="sym-1959950"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::setDstAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40378 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryBarrier2 && VULKAN_HPP_NAMESPACE::MemoryBarrier2::setDstAccessMask(AccessFlags2 dstAccessMask_)
```

Границы Ctags · строки 40378–40382

```
40380 Записывает в dstAccessMask значение dstAccessMask_
40381 Возвращает std::move( *this )
```

<a id="sym-1959951"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator VkMemoryBarrier2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40385 · function

```
VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator VkMemoryBarrier2 const&() const
```

Границы Ctags · строки 40385–40388

```
40387 Возвращает *reinterpret_cast<const VkMemoryBarrier2 *>( this )
```

<a id="sym-1959952"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator VkMemoryBarrier2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40390 · function

```
VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator VkMemoryBarrier2&()
```

Границы Ctags · строки 40390–40393

```
40392 Возвращает *reinterpret_cast<VkMemoryBarrier2 *>( this )
```

<a id="sym-1959953"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator VkMemoryBarrier2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40395 · function

```
VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator VkMemoryBarrier2 const*() const
```

Границы Ctags · строки 40395–40398

```
40397 Возвращает reinterpret_cast<const VkMemoryBarrier2 *>( this )
```

<a id="sym-1959954"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator VkMemoryBarrier2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40400 · function

```
VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator VkMemoryBarrier2*()
```

Границы Ctags · строки 40400–40403

```
40402 Возвращает reinterpret_cast<VkMemoryBarrier2 *>( this )
```

<a id="sym-1959955"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40408 · function

```
std::tuple<StructureType const &,const void * const &,PipelineStageFlags2 const &,AccessFlags2 const &,PipelineStageFlags2 const &,AccessFlags2 const &> VULKAN_HPP_NAMESPACE::MemoryBarrier2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, srcStageMask, srcAccessMask, dstStageMask, dstAccessMask . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40408–40411

```
40410 Возвращает std::tie( sType, pNext, srcStageMask, srcAccessMask, dstStageMask, dstAccessMask )
```

<a id="sym-1959956"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40415 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator <=>(MemoryBarrier2 const &) const
```

Явное объявление · строки 40415–40415

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959957"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40417 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator ==(MemoryBarrier2 const & rhs) const
```

AST · строки 40417–40425

```
40419 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
40420   Возвращает this->reflect() == rhs.reflect()
40421   Ветка препроцессора — # else
40422     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( srcStageMask == rhs.srcStageMask ) && ( srcAccessMask == rhs.srcAccessMask ) && ( dstStageMask == rhs.dstStageMask ) && ( dstAccessMask == rhs.dstAccessMask )
```

<a id="sym-1959958"></a>

## VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40427 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryBarrier2::operator !=(MemoryBarrier2 const & rhs) const
```

AST · строки 40427–40430

```
40429 Возвращает !operator==( rhs )
```

<a id="sym-1959959"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::ImageSubresourceRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40464 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImageSubresourceRange::ImageSubresourceRange(ImageAspectFlags aspectMask_={},uint32_t baseMipLevel_={},uint32_t levelCount_={},uint32_t baseArrayLayer_={},uint32_t layerCount_={} )
```

Границы Ctags · строки 40464–40475

```
40474 Пустое тело функции.
```

<a id="sym-1959960"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::ImageSubresourceRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40477 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImageSubresourceRange::ImageSubresourceRange(ImageSubresourceRange const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959961"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::ImageSubresourceRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40479 · function

```
VULKAN_HPP_NAMESPACE::ImageSubresourceRange::ImageSubresourceRange(VkImageSubresourceRange const & rhs)
```

AST · строки 40479–40482

```
40480 Инициализирует — : ImageSubresourceRange( *reinterpret_cast<ImageSubresourceRange const *>( &rhs ) )
40481 Пустое тело функции.
```

<a id="sym-1959962"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40484 · prototype

```
ImageSubresourceRange & VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator =(ImageSubresourceRange const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959963"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40487 · function

```
ImageSubresourceRange & VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator =(VkImageSubresourceRange const & rhs)
```

Границы Ctags · строки 40487–40491

```
40489 Записывает в *this значение *reinterpret_cast<ImageSubresourceRange const *>( &rhs )
40490 Возвращает *this
```

<a id="sym-1959964"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setAspectMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40494 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceRange & VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setAspectMask(ImageAspectFlags aspectMask_)
```

Границы Ctags · строки 40494–40498

```
40496 Записывает в aspectMask значение aspectMask_
40497 Возвращает *this
```

<a id="sym-1959965"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setAspectMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40500 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceRange && VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setAspectMask(ImageAspectFlags aspectMask_)
```

Границы Ctags · строки 40500–40504

```
40502 Записывает в aspectMask значение aspectMask_
40503 Возвращает std::move( *this )
```

<a id="sym-1959966"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setBaseMipLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40506 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceRange & VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setBaseMipLevel(uint32_t baseMipLevel_)
```

Границы Ctags · строки 40506–40510

```
40508 Записывает в baseMipLevel значение baseMipLevel_
40509 Возвращает *this
```

<a id="sym-1959967"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setBaseMipLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40512 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceRange && VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setBaseMipLevel(uint32_t baseMipLevel_)
```

Границы Ctags · строки 40512–40516

```
40514 Записывает в baseMipLevel значение baseMipLevel_
40515 Возвращает std::move( *this )
```

<a id="sym-1959968"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setLevelCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40518 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceRange & VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setLevelCount(uint32_t levelCount_)
```

Границы Ctags · строки 40518–40522

```
40520 Записывает в levelCount значение levelCount_
40521 Возвращает *this
```

<a id="sym-1959969"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setLevelCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40524 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceRange && VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setLevelCount(uint32_t levelCount_)
```

Границы Ctags · строки 40524–40528

```
40526 Записывает в levelCount значение levelCount_
40527 Возвращает std::move( *this )
```

<a id="sym-1959970"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setBaseArrayLayer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40530 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceRange & VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setBaseArrayLayer(uint32_t baseArrayLayer_)
```

Границы Ctags · строки 40530–40534

```
40532 Записывает в baseArrayLayer значение baseArrayLayer_
40533 Возвращает *this
```

<a id="sym-1959971"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setBaseArrayLayer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40536 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceRange && VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setBaseArrayLayer(uint32_t baseArrayLayer_)
```

Границы Ctags · строки 40536–40540

```
40538 Записывает в baseArrayLayer значение baseArrayLayer_
40539 Возвращает std::move( *this )
```

<a id="sym-1959972"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setLayerCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40542 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceRange & VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setLayerCount(uint32_t layerCount_)
```

Границы Ctags · строки 40542–40546

```
40544 Записывает в layerCount значение layerCount_
40545 Возвращает *this
```

<a id="sym-1959973"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setLayerCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40548 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceRange && VULKAN_HPP_NAMESPACE::ImageSubresourceRange::setLayerCount(uint32_t layerCount_)
```

Границы Ctags · строки 40548–40552

```
40550 Записывает в layerCount значение layerCount_
40551 Возвращает std::move( *this )
```

<a id="sym-1959974"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator VkImageSubresourceRange const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40555 · function

```
VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator VkImageSubresourceRange const&() const
```

Границы Ctags · строки 40555–40558

```
40557 Возвращает *reinterpret_cast<const VkImageSubresourceRange *>( this )
```

<a id="sym-1959975"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator VkImageSubresourceRange&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40560 · function

```
VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator VkImageSubresourceRange&()
```

Границы Ctags · строки 40560–40563

```
40562 Возвращает *reinterpret_cast<VkImageSubresourceRange *>( this )
```

<a id="sym-1959976"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator VkImageSubresourceRange const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40565 · function

```
VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator VkImageSubresourceRange const*() const
```

Границы Ctags · строки 40565–40568

```
40567 Возвращает reinterpret_cast<const VkImageSubresourceRange *>( this )
```

<a id="sym-1959977"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator VkImageSubresourceRange*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40570 · function

```
VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator VkImageSubresourceRange*()
```

Границы Ctags · строки 40570–40573

```
40572 Возвращает reinterpret_cast<VkImageSubresourceRange *>( this )
```

<a id="sym-1959978"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40576 · function

```
std::tuple<ImageAspectFlags const &,uint32_t const &,uint32_t const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::ImageSubresourceRange::reflect() const
```

Возвращает результат std::tie с аргументами  aspectMask, baseMipLevel, levelCount, baseArrayLayer, layerCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40576–40579

```
40578 Возвращает std::tie( aspectMask, baseMipLevel, levelCount, baseArrayLayer, layerCount )
```

<a id="sym-1959979"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40583 · prototype

```
auto VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator <=>(ImageSubresourceRange const &) const
```

Явное объявление · строки 40583–40583

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1959980"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40585 · function

```
bool VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator ==(ImageSubresourceRange const & rhs) const
```

AST · строки 40585–40593

```
40587 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
40588   Возвращает this->reflect() == rhs.reflect()
40589   Ветка препроцессора — # else
40590     Возвращает ( aspectMask == rhs.aspectMask ) && ( baseMipLevel == rhs.baseMipLevel ) && ( levelCount == rhs.levelCount ) && ( baseArrayLayer == rhs.baseArrayLayer ) && ( layerCount == rhs.layerCount )
```

<a id="sym-1959981"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40595 · function

```
bool VULKAN_HPP_NAMESPACE::ImageSubresourceRange::operator !=(ImageSubresourceRange const & rhs) const
```

AST · строки 40595–40598

```
40597 Возвращает !operator==( rhs )
```

<a id="sym-1959982"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::ImageMemoryBarrier2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40626 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::ImageMemoryBarrier2(PipelineStageFlags2 srcStageMask_={},AccessFlags2 srcAccessMask_={},PipelineStageFlags2 dstStageMask_={},AccessFlags2 dstAccessMask_={},ImageLayout oldLayout_=ImageLayout::eUndefined,ImageLayout newLayout_=ImageLayout::eUndefined,uint32_t srcQueueFamilyIndex_={},uint32_t dstQueueFamilyIndex_={},Image image_={},ImageSubresourceRange subresourceRange_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 40626–40649

```
40648 Пустое тело функции.
```

<a id="sym-1959983"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::ImageMemoryBarrier2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40651 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::ImageMemoryBarrier2(ImageMemoryBarrier2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959984"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::ImageMemoryBarrier2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40653 · function

```
VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::ImageMemoryBarrier2(VkImageMemoryBarrier2 const & rhs)
```

AST · строки 40653–40655

```
40653 Инициализирует — : ImageMemoryBarrier2( *reinterpret_cast<ImageMemoryBarrier2 const *>( &rhs ) )
40654 Пустое тело функции.
```

<a id="sym-1959985"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40657 · prototype

```
ImageMemoryBarrier2 & VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::operator =(ImageMemoryBarrier2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1959986"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40660 · function

```
ImageMemoryBarrier2 & VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::operator =(VkImageMemoryBarrier2 const & rhs)
```

Границы Ctags · строки 40660–40664

```
40662 Записывает в *this значение *reinterpret_cast<ImageMemoryBarrier2 const *>( &rhs )
40663 Возвращает *this
```

<a id="sym-1959987"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40667 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageMemoryBarrier2 & VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setPNext(const void * pNext_)
```

Границы Ctags · строки 40667–40671

```
40669 Записывает в pNext значение pNext_
40670 Возвращает *this
```

<a id="sym-1959988"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40673 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageMemoryBarrier2 && VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setPNext(const void * pNext_)
```

Границы Ctags · строки 40673–40677

```
40675 Записывает в pNext значение pNext_
40676 Возвращает std::move( *this )
```

<a id="sym-1959989"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setSrcStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40679 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageMemoryBarrier2 & VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setSrcStageMask(PipelineStageFlags2 srcStageMask_)
```

Границы Ctags · строки 40679–40683

```
40681 Записывает в srcStageMask значение srcStageMask_
40682 Возвращает *this
```

<a id="sym-1959990"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setSrcStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40685 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageMemoryBarrier2 && VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setSrcStageMask(PipelineStageFlags2 srcStageMask_)
```

Границы Ctags · строки 40685–40689

```
40687 Записывает в srcStageMask значение srcStageMask_
40688 Возвращает std::move( *this )
```

<a id="sym-1959991"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setSrcAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40691 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageMemoryBarrier2 & VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setSrcAccessMask(AccessFlags2 srcAccessMask_)
```

Границы Ctags · строки 40691–40695

```
40693 Записывает в srcAccessMask значение srcAccessMask_
40694 Возвращает *this
```

<a id="sym-1959992"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setSrcAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40697 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageMemoryBarrier2 && VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setSrcAccessMask(AccessFlags2 srcAccessMask_)
```

Границы Ctags · строки 40697–40701

```
40699 Записывает в srcAccessMask значение srcAccessMask_
40700 Возвращает std::move( *this )
```

<a id="sym-1959993"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setDstStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40703 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageMemoryBarrier2 & VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setDstStageMask(PipelineStageFlags2 dstStageMask_)
```

Границы Ctags · строки 40703–40707

```
40705 Записывает в dstStageMask значение dstStageMask_
40706 Возвращает *this
```

<a id="sym-1959994"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setDstStageMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40709 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageMemoryBarrier2 && VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setDstStageMask(PipelineStageFlags2 dstStageMask_)
```

Границы Ctags · строки 40709–40713

```
40711 Записывает в dstStageMask значение dstStageMask_
40712 Возвращает std::move( *this )
```

<a id="sym-1959995"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setDstAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40715 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageMemoryBarrier2 & VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setDstAccessMask(AccessFlags2 dstAccessMask_)
```

Границы Ctags · строки 40715–40719

```
40717 Записывает в dstAccessMask значение dstAccessMask_
40718 Возвращает *this
```

<a id="sym-1959996"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setDstAccessMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40721 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageMemoryBarrier2 && VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setDstAccessMask(AccessFlags2 dstAccessMask_)
```

Границы Ctags · строки 40721–40725

```
40723 Записывает в dstAccessMask значение dstAccessMask_
40724 Возвращает std::move( *this )
```

<a id="sym-1959997"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setOldLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40727 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageMemoryBarrier2 & VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setOldLayout(ImageLayout oldLayout_)
```

Границы Ctags · строки 40727–40731

```
40729 Записывает в oldLayout значение oldLayout_
40730 Возвращает *this
```

<a id="sym-1959998"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setOldLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40733 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageMemoryBarrier2 && VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setOldLayout(ImageLayout oldLayout_)
```

Границы Ctags · строки 40733–40737

```
40735 Записывает в oldLayout значение oldLayout_
40736 Возвращает std::move( *this )
```

<a id="sym-1959999"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setNewLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40739 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageMemoryBarrier2 & VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setNewLayout(ImageLayout newLayout_)
```

Границы Ctags · строки 40739–40743

```
40741 Записывает в newLayout значение newLayout_
40742 Возвращает *this
```

<a id="sym-1960000"></a>

## VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setNewLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 40745 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageMemoryBarrier2 && VULKAN_HPP_NAMESPACE::ImageMemoryBarrier2::setNewLayout(ImageLayout newLayout_)
```

Границы Ctags · строки 40745–40749

```
40747 Записывает в newLayout значение newLayout_
40748 Возвращает std::move( *this )
```

