# Записи 1966001–1967000

[По модулям](README.md) · [Предыдущий том](symbols-1966.md) · [Следующий том](symbols-1968.md)

<a id="sym-1966001"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86227 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator <=>(MemoryGetZirconHandleInfoFUCHSIA const &) const
```

Явное объявление · строки 86227–86227

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966002"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86229 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator ==(MemoryGetZirconHandleInfoFUCHSIA const & rhs) const
```

AST · строки 86229–86236

```
86231 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
86232   Возвращает this->reflect() == rhs.reflect()
86233   Ветка препроцессора — # else
86234     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memory == rhs.memory ) && ( handleType == rhs.handleType )
```

<a id="sym-1966003"></a>

## VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86238 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA::operator !=(MemoryGetZirconHandleInfoFUCHSIA const & rhs) const
```

AST · строки 86238–86241

```
86240 Возвращает !operator==( rhs )
```

<a id="sym-1966004"></a>

## VULKAN_HPP_NAMESPACE::MemoryHeap::MemoryHeap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86272 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryHeap::MemoryHeap(DeviceSize size_={},MemoryHeapFlags flags_={} )
```

Границы Ctags · строки 86272–86276

```
86275 Пустое тело функции.
```

<a id="sym-1966005"></a>

## VULKAN_HPP_NAMESPACE::MemoryHeap::MemoryHeap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86278 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryHeap::MemoryHeap(MemoryHeap const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966006"></a>

## VULKAN_HPP_NAMESPACE::MemoryHeap::MemoryHeap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86280 · function

```
VULKAN_HPP_NAMESPACE::MemoryHeap::MemoryHeap(VkMemoryHeap const & rhs)
```

AST · строки 86280–86280

```
86280 Инициализирует — : MemoryHeap( *reinterpret_cast<MemoryHeap const *>( &rhs ) )
86280 Пустое тело функции.
```

<a id="sym-1966007"></a>

## VULKAN_HPP_NAMESPACE::MemoryHeap::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86282 · prototype

```
MemoryHeap & VULKAN_HPP_NAMESPACE::MemoryHeap::operator =(MemoryHeap const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966008"></a>

## VULKAN_HPP_NAMESPACE::MemoryHeap::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86285 · function

```
MemoryHeap & VULKAN_HPP_NAMESPACE::MemoryHeap::operator =(VkMemoryHeap const & rhs)
```

Границы Ctags · строки 86285–86289

```
86287 Записывает в *this значение *reinterpret_cast<MemoryHeap const *>( &rhs )
86288 Возвращает *this
```

<a id="sym-1966009"></a>

## VULKAN_HPP_NAMESPACE::MemoryHeap::operator VkMemoryHeap const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86291 · function

```
VULKAN_HPP_NAMESPACE::MemoryHeap::operator VkMemoryHeap const&() const
```

Границы Ctags · строки 86291–86294

```
86293 Возвращает *reinterpret_cast<const VkMemoryHeap *>( this )
```

<a id="sym-1966010"></a>

## VULKAN_HPP_NAMESPACE::MemoryHeap::operator VkMemoryHeap&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86296 · function

```
VULKAN_HPP_NAMESPACE::MemoryHeap::operator VkMemoryHeap&()
```

Границы Ctags · строки 86296–86299

```
86298 Возвращает *reinterpret_cast<VkMemoryHeap *>( this )
```

<a id="sym-1966011"></a>

## VULKAN_HPP_NAMESPACE::MemoryHeap::operator VkMemoryHeap const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86301 · function

```
VULKAN_HPP_NAMESPACE::MemoryHeap::operator VkMemoryHeap const*() const
```

Границы Ctags · строки 86301–86304

```
86303 Возвращает reinterpret_cast<const VkMemoryHeap *>( this )
```

<a id="sym-1966012"></a>

## VULKAN_HPP_NAMESPACE::MemoryHeap::operator VkMemoryHeap*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86306 · function

```
VULKAN_HPP_NAMESPACE::MemoryHeap::operator VkMemoryHeap*()
```

Границы Ctags · строки 86306–86309

```
86308 Возвращает reinterpret_cast<VkMemoryHeap *>( this )
```

<a id="sym-1966013"></a>

## VULKAN_HPP_NAMESPACE::MemoryHeap::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86312 · function

```
std::tuple<DeviceSize const &,MemoryHeapFlags const &> VULKAN_HPP_NAMESPACE::MemoryHeap::reflect() const
```

Возвращает результат std::tie с аргументами  size, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86312–86315

```
86314 Возвращает std::tie( size, flags )
```

<a id="sym-1966014"></a>

## VULKAN_HPP_NAMESPACE::MemoryHeap::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86319 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryHeap::operator <=>(MemoryHeap const &) const
```

Явное объявление · строки 86319–86319

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966015"></a>

## VULKAN_HPP_NAMESPACE::MemoryHeap::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86321 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryHeap::operator ==(MemoryHeap const & rhs) const
```

AST · строки 86321–86328

```
86323 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
86324   Возвращает this->reflect() == rhs.reflect()
86325   Ветка препроцессора — # else
86326     Возвращает ( size == rhs.size ) && ( flags == rhs.flags )
```

<a id="sym-1966016"></a>

## VULKAN_HPP_NAMESPACE::MemoryHeap::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86330 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryHeap::operator !=(MemoryHeap const & rhs) const
```

AST · строки 86330–86333

```
86332 Возвращает !operator==( rhs )
```

<a id="sym-1966017"></a>

## VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::MemoryHostPointerPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86359 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::MemoryHostPointerPropertiesEXT(uint32_t memoryTypeBits_={},void * pNext_=nullptr)
```

Границы Ctags · строки 86359–86363

```
86362 Пустое тело функции.
```

<a id="sym-1966018"></a>

## VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::MemoryHostPointerPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86365 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::MemoryHostPointerPropertiesEXT(MemoryHostPointerPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966019"></a>

## VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::MemoryHostPointerPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86367 · function

```
VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::MemoryHostPointerPropertiesEXT(VkMemoryHostPointerPropertiesEXT const & rhs)
```

AST · строки 86367–86370

```
86368 Инициализирует — : MemoryHostPointerPropertiesEXT( *reinterpret_cast<MemoryHostPointerPropertiesEXT const *>( &rhs ) )
86369 Пустое тело функции.
```

<a id="sym-1966020"></a>

## VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86372 · prototype

```
MemoryHostPointerPropertiesEXT & VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator =(MemoryHostPointerPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966021"></a>

## VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86375 · function

```
MemoryHostPointerPropertiesEXT & VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator =(VkMemoryHostPointerPropertiesEXT const & rhs)
```

Границы Ctags · строки 86375–86379

```
86377 Записывает в *this значение *reinterpret_cast<MemoryHostPointerPropertiesEXT const *>( &rhs )
86378 Возвращает *this
```

<a id="sym-1966022"></a>

## VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator VkMemoryHostPointerPropertiesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86381 · function

```
VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator VkMemoryHostPointerPropertiesEXT const&() const
```

Границы Ctags · строки 86381–86384

```
86383 Возвращает *reinterpret_cast<const VkMemoryHostPointerPropertiesEXT *>( this )
```

<a id="sym-1966023"></a>

## VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator VkMemoryHostPointerPropertiesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86386 · function

```
VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator VkMemoryHostPointerPropertiesEXT&()
```

Границы Ctags · строки 86386–86389

```
86388 Возвращает *reinterpret_cast<VkMemoryHostPointerPropertiesEXT *>( this )
```

<a id="sym-1966024"></a>

## VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator VkMemoryHostPointerPropertiesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86391 · function

```
VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator VkMemoryHostPointerPropertiesEXT const*() const
```

Границы Ctags · строки 86391–86394

```
86393 Возвращает reinterpret_cast<const VkMemoryHostPointerPropertiesEXT *>( this )
```

<a id="sym-1966025"></a>

## VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator VkMemoryHostPointerPropertiesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86396 · function

```
VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator VkMemoryHostPointerPropertiesEXT*()
```

Границы Ctags · строки 86396–86399

```
86398 Возвращает reinterpret_cast<VkMemoryHostPointerPropertiesEXT *>( this )
```

<a id="sym-1966026"></a>

## VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86402 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memoryTypeBits . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86402–86405

```
86404 Возвращает std::tie( sType, pNext, memoryTypeBits )
```

<a id="sym-1966027"></a>

## VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86409 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator <=>(MemoryHostPointerPropertiesEXT const &) const
```

Явное объявление · строки 86409–86409

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966028"></a>

## VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86411 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator ==(MemoryHostPointerPropertiesEXT const & rhs) const
```

AST · строки 86411–86418

```
86413 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
86414   Возвращает this->reflect() == rhs.reflect()
86415   Ветка препроцессора — # else
86416     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memoryTypeBits == rhs.memoryTypeBits )
```

<a id="sym-1966029"></a>

## VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86420 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT::operator !=(MemoryHostPointerPropertiesEXT const & rhs) const
```

AST · строки 86420–86423

```
86422 Возвращает !operator==( rhs )
```

<a id="sym-1966030"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::MemoryMapInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86455 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryMapInfo::MemoryMapInfo(MemoryMapFlags flags_={},DeviceMemory memory_={},DeviceSize offset_={},DeviceSize size_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 86455–86463

```
86462 Пустое тело функции.
```

<a id="sym-1966031"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::MemoryMapInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86465 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryMapInfo::MemoryMapInfo(MemoryMapInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966032"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::MemoryMapInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86467 · function

```
VULKAN_HPP_NAMESPACE::MemoryMapInfo::MemoryMapInfo(VkMemoryMapInfo const & rhs)
```

AST · строки 86467–86467

```
86467 Инициализирует — : MemoryMapInfo( *reinterpret_cast<MemoryMapInfo const *>( &rhs ) )
86467 Пустое тело функции.
```

<a id="sym-1966033"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86469 · prototype

```
MemoryMapInfo & VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator =(MemoryMapInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966034"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86472 · function

```
MemoryMapInfo & VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator =(VkMemoryMapInfo const & rhs)
```

Границы Ctags · строки 86472–86476

```
86474 Записывает в *this значение *reinterpret_cast<MemoryMapInfo const *>( &rhs )
86475 Возвращает *this
```

<a id="sym-1966035"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86479 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryMapInfo & VULKAN_HPP_NAMESPACE::MemoryMapInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 86479–86483

```
86481 Записывает в pNext значение pNext_
86482 Возвращает *this
```

<a id="sym-1966036"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86485 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryMapInfo && VULKAN_HPP_NAMESPACE::MemoryMapInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 86485–86489

```
86487 Записывает в pNext значение pNext_
86488 Возвращает std::move( *this )
```

<a id="sym-1966037"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86491 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryMapInfo & VULKAN_HPP_NAMESPACE::MemoryMapInfo::setFlags(MemoryMapFlags flags_)
```

Границы Ctags · строки 86491–86495

```
86493 Записывает в flags значение flags_
86494 Возвращает *this
```

<a id="sym-1966038"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86497 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryMapInfo && VULKAN_HPP_NAMESPACE::MemoryMapInfo::setFlags(MemoryMapFlags flags_)
```

Границы Ctags · строки 86497–86501

```
86499 Записывает в flags значение flags_
86500 Возвращает std::move( *this )
```

<a id="sym-1966039"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86503 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryMapInfo & VULKAN_HPP_NAMESPACE::MemoryMapInfo::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 86503–86507

```
86505 Записывает в memory значение memory_
86506 Возвращает *this
```

<a id="sym-1966040"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86509 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryMapInfo && VULKAN_HPP_NAMESPACE::MemoryMapInfo::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 86509–86513

```
86511 Записывает в memory значение memory_
86512 Возвращает std::move( *this )
```

<a id="sym-1966041"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86515 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryMapInfo & VULKAN_HPP_NAMESPACE::MemoryMapInfo::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 86515–86519

```
86517 Записывает в offset значение offset_
86518 Возвращает *this
```

<a id="sym-1966042"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86521 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryMapInfo && VULKAN_HPP_NAMESPACE::MemoryMapInfo::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 86521–86525

```
86523 Записывает в offset значение offset_
86524 Возвращает std::move( *this )
```

<a id="sym-1966043"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86527 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryMapInfo & VULKAN_HPP_NAMESPACE::MemoryMapInfo::setSize(DeviceSize size_)
```

Границы Ctags · строки 86527–86531

```
86529 Записывает в size значение size_
86530 Возвращает *this
```

<a id="sym-1966044"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86533 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryMapInfo && VULKAN_HPP_NAMESPACE::MemoryMapInfo::setSize(DeviceSize size_)
```

Границы Ctags · строки 86533–86537

```
86535 Записывает в size значение size_
86536 Возвращает std::move( *this )
```

<a id="sym-1966045"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator VkMemoryMapInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86540 · function

```
VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator VkMemoryMapInfo const&() const
```

Границы Ctags · строки 86540–86543

```
86542 Возвращает *reinterpret_cast<const VkMemoryMapInfo *>( this )
```

<a id="sym-1966046"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator VkMemoryMapInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86545 · function

```
VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator VkMemoryMapInfo&()
```

Границы Ctags · строки 86545–86548

```
86547 Возвращает *reinterpret_cast<VkMemoryMapInfo *>( this )
```

<a id="sym-1966047"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator VkMemoryMapInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86550 · function

```
VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator VkMemoryMapInfo const*() const
```

Границы Ctags · строки 86550–86553

```
86552 Возвращает reinterpret_cast<const VkMemoryMapInfo *>( this )
```

<a id="sym-1966048"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator VkMemoryMapInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86555 · function

```
VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator VkMemoryMapInfo*()
```

Границы Ctags · строки 86555–86558

```
86557 Возвращает reinterpret_cast<VkMemoryMapInfo *>( this )
```

<a id="sym-1966049"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86562 · function

```
std::tuple<StructureType const &,const void * const &,MemoryMapFlags const &,DeviceMemory const &,DeviceSize const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::MemoryMapInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, memory, offset, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86562–86565

```
86564 Возвращает std::tie( sType, pNext, flags, memory, offset, size )
```

<a id="sym-1966050"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86569 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator <=>(MemoryMapInfo const &) const
```

Явное объявление · строки 86569–86569

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966051"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86571 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator ==(MemoryMapInfo const & rhs) const
```

AST · строки 86571–86579

```
86573 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
86574   Возвращает this->reflect() == rhs.reflect()
86575   Ветка препроцессора — # else
86576     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( memory == rhs.memory ) && ( offset == rhs.offset ) && ( size == rhs.size )
```

<a id="sym-1966052"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86581 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryMapInfo::operator !=(MemoryMapInfo const & rhs) const
```

AST · строки 86581–86584

```
86583 Возвращает !operator==( rhs )
```

<a id="sym-1966053"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::MemoryMapPlacedInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86621 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::MemoryMapPlacedInfoEXT(void * pPlacedAddress_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 86621–86625

```
86624 Пустое тело функции.
```

<a id="sym-1966054"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::MemoryMapPlacedInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86627 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::MemoryMapPlacedInfoEXT(MemoryMapPlacedInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966055"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::MemoryMapPlacedInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86629 · function

```
VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::MemoryMapPlacedInfoEXT(VkMemoryMapPlacedInfoEXT const & rhs)
```

AST · строки 86629–86632

```
86630 Инициализирует — : MemoryMapPlacedInfoEXT( *reinterpret_cast<MemoryMapPlacedInfoEXT const *>( &rhs ) )
86631 Пустое тело функции.
```

<a id="sym-1966056"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86634 · prototype

```
MemoryMapPlacedInfoEXT & VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator =(MemoryMapPlacedInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966057"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86637 · function

```
MemoryMapPlacedInfoEXT & VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator =(VkMemoryMapPlacedInfoEXT const & rhs)
```

Границы Ctags · строки 86637–86641

```
86639 Записывает в *this значение *reinterpret_cast<MemoryMapPlacedInfoEXT const *>( &rhs )
86640 Возвращает *this
```

<a id="sym-1966058"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86644 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryMapPlacedInfoEXT & VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 86644–86648

```
86646 Записывает в pNext значение pNext_
86647 Возвращает *this
```

<a id="sym-1966059"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86650 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryMapPlacedInfoEXT && VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 86650–86654

```
86652 Записывает в pNext значение pNext_
86653 Возвращает std::move( *this )
```

<a id="sym-1966060"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::setPPlacedAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86656 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryMapPlacedInfoEXT & VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::setPPlacedAddress(void * pPlacedAddress_)
```

Границы Ctags · строки 86656–86660

```
86658 Записывает в pPlacedAddress значение pPlacedAddress_
86659 Возвращает *this
```

<a id="sym-1966061"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::setPPlacedAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86662 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryMapPlacedInfoEXT && VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::setPPlacedAddress(void * pPlacedAddress_)
```

Границы Ctags · строки 86662–86666

```
86664 Записывает в pPlacedAddress значение pPlacedAddress_
86665 Возвращает std::move( *this )
```

<a id="sym-1966062"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator VkMemoryMapPlacedInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86669 · function

```
VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator VkMemoryMapPlacedInfoEXT const&() const
```

Границы Ctags · строки 86669–86672

```
86671 Возвращает *reinterpret_cast<const VkMemoryMapPlacedInfoEXT *>( this )
```

<a id="sym-1966063"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator VkMemoryMapPlacedInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86674 · function

```
VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator VkMemoryMapPlacedInfoEXT&()
```

Границы Ctags · строки 86674–86677

```
86676 Возвращает *reinterpret_cast<VkMemoryMapPlacedInfoEXT *>( this )
```

<a id="sym-1966064"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator VkMemoryMapPlacedInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86679 · function

```
VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator VkMemoryMapPlacedInfoEXT const*() const
```

Границы Ctags · строки 86679–86682

```
86681 Возвращает reinterpret_cast<const VkMemoryMapPlacedInfoEXT *>( this )
```

<a id="sym-1966065"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator VkMemoryMapPlacedInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86684 · function

```
VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator VkMemoryMapPlacedInfoEXT*()
```

Границы Ctags · строки 86684–86687

```
86686 Возвращает reinterpret_cast<VkMemoryMapPlacedInfoEXT *>( this )
```

<a id="sym-1966066"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86690 · function

```
std::tuple<StructureType const &,const void * const &,void * const &> VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pPlacedAddress . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86690–86693

```
86692 Возвращает std::tie( sType, pNext, pPlacedAddress )
```

<a id="sym-1966067"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86697 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator <=>(MemoryMapPlacedInfoEXT const &) const
```

Явное объявление · строки 86697–86697

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966068"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86699 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator ==(MemoryMapPlacedInfoEXT const & rhs) const
```

AST · строки 86699–86706

```
86701 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
86702   Возвращает this->reflect() == rhs.reflect()
86703   Ветка препроцессора — # else
86704     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pPlacedAddress == rhs.pPlacedAddress )
```

<a id="sym-1966069"></a>

## VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86708 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT::operator !=(MemoryMapPlacedInfoEXT const & rhs) const
```

AST · строки 86708–86711

```
86710 Возвращает !operator==( rhs )
```

<a id="sym-1966070"></a>

## VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::MemoryMetalHandlePropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86745 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::MemoryMetalHandlePropertiesEXT(uint32_t memoryTypeBits_={},void * pNext_=nullptr)
```

Границы Ctags · строки 86745–86749

```
86748 Пустое тело функции.
```

<a id="sym-1966071"></a>

## VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::MemoryMetalHandlePropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86751 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::MemoryMetalHandlePropertiesEXT(MemoryMetalHandlePropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966072"></a>

## VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::MemoryMetalHandlePropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86753 · function

```
VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::MemoryMetalHandlePropertiesEXT(VkMemoryMetalHandlePropertiesEXT const & rhs)
```

AST · строки 86753–86756

```
86754 Инициализирует — : MemoryMetalHandlePropertiesEXT( *reinterpret_cast<MemoryMetalHandlePropertiesEXT const *>( &rhs ) )
86755 Пустое тело функции.
```

<a id="sym-1966073"></a>

## VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86758 · prototype

```
MemoryMetalHandlePropertiesEXT & VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator =(MemoryMetalHandlePropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966074"></a>

## VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86761 · function

```
MemoryMetalHandlePropertiesEXT & VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator =(VkMemoryMetalHandlePropertiesEXT const & rhs)
```

Границы Ctags · строки 86761–86765

```
86763 Записывает в *this значение *reinterpret_cast<MemoryMetalHandlePropertiesEXT const *>( &rhs )
86764 Возвращает *this
```

<a id="sym-1966075"></a>

## VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator VkMemoryMetalHandlePropertiesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86767 · function

```
VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator VkMemoryMetalHandlePropertiesEXT const&() const
```

Границы Ctags · строки 86767–86770

```
86769 Возвращает *reinterpret_cast<const VkMemoryMetalHandlePropertiesEXT *>( this )
```

<a id="sym-1966076"></a>

## VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator VkMemoryMetalHandlePropertiesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86772 · function

```
VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator VkMemoryMetalHandlePropertiesEXT&()
```

Границы Ctags · строки 86772–86775

```
86774 Возвращает *reinterpret_cast<VkMemoryMetalHandlePropertiesEXT *>( this )
```

<a id="sym-1966077"></a>

## VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator VkMemoryMetalHandlePropertiesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86777 · function

```
VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator VkMemoryMetalHandlePropertiesEXT const*() const
```

Границы Ctags · строки 86777–86780

```
86779 Возвращает reinterpret_cast<const VkMemoryMetalHandlePropertiesEXT *>( this )
```

<a id="sym-1966078"></a>

## VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator VkMemoryMetalHandlePropertiesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86782 · function

```
VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator VkMemoryMetalHandlePropertiesEXT*()
```

Границы Ctags · строки 86782–86785

```
86784 Возвращает reinterpret_cast<VkMemoryMetalHandlePropertiesEXT *>( this )
```

<a id="sym-1966079"></a>

## VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86788 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memoryTypeBits . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86788–86791

```
86790 Возвращает std::tie( sType, pNext, memoryTypeBits )
```

<a id="sym-1966080"></a>

## VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86795 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator <=>(MemoryMetalHandlePropertiesEXT const &) const
```

Явное объявление · строки 86795–86795

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966081"></a>

## VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86797 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator ==(MemoryMetalHandlePropertiesEXT const & rhs) const
```

AST · строки 86797–86804

```
86799 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
86800   Возвращает this->reflect() == rhs.reflect()
86801   Ветка препроцессора — # else
86802     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memoryTypeBits == rhs.memoryTypeBits )
```

<a id="sym-1966082"></a>

## VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86806 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT::operator !=(MemoryMetalHandlePropertiesEXT const & rhs) const
```

AST · строки 86806–86809

```
86808 Возвращает !operator==( rhs )
```

<a id="sym-1966083"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::MemoryOpaqueCaptureAddressAllocateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86843 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::MemoryOpaqueCaptureAddressAllocateInfo(uint64_t opaqueCaptureAddress_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 86843–86847

```
86846 Пустое тело функции.
```

<a id="sym-1966084"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::MemoryOpaqueCaptureAddressAllocateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86849 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::MemoryOpaqueCaptureAddressAllocateInfo(MemoryOpaqueCaptureAddressAllocateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966085"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::MemoryOpaqueCaptureAddressAllocateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86851 · function

```
VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::MemoryOpaqueCaptureAddressAllocateInfo(VkMemoryOpaqueCaptureAddressAllocateInfo const & rhs)
```

AST · строки 86851–86854

```
86852 Инициализирует — : MemoryOpaqueCaptureAddressAllocateInfo( *reinterpret_cast<MemoryOpaqueCaptureAddressAllocateInfo const *>( &rhs ) )
86853 Пустое тело функции.
```

<a id="sym-1966086"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86856 · prototype

```
MemoryOpaqueCaptureAddressAllocateInfo & VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator =(MemoryOpaqueCaptureAddressAllocateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966087"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86859 · function

```
MemoryOpaqueCaptureAddressAllocateInfo & VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator =(VkMemoryOpaqueCaptureAddressAllocateInfo const & rhs)
```

Границы Ctags · строки 86859–86863

```
86861 Записывает в *this значение *reinterpret_cast<MemoryOpaqueCaptureAddressAllocateInfo const *>( &rhs )
86862 Возвращает *this
```

<a id="sym-1966088"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86866 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryOpaqueCaptureAddressAllocateInfo & VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 86866–86870

```
86868 Записывает в pNext значение pNext_
86869 Возвращает *this
```

<a id="sym-1966089"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86872 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryOpaqueCaptureAddressAllocateInfo && VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 86872–86876

```
86874 Записывает в pNext значение pNext_
86875 Возвращает std::move( *this )
```

<a id="sym-1966090"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::setOpaqueCaptureAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86878 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryOpaqueCaptureAddressAllocateInfo & VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::setOpaqueCaptureAddress(uint64_t opaqueCaptureAddress_)
```

Границы Ctags · строки 86878–86882

```
86880 Записывает в opaqueCaptureAddress значение opaqueCaptureAddress_
86881 Возвращает *this
```

<a id="sym-1966091"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::setOpaqueCaptureAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86884 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryOpaqueCaptureAddressAllocateInfo && VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::setOpaqueCaptureAddress(uint64_t opaqueCaptureAddress_)
```

Границы Ctags · строки 86884–86888

```
86886 Записывает в opaqueCaptureAddress значение opaqueCaptureAddress_
86887 Возвращает std::move( *this )
```

<a id="sym-1966092"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator VkMemoryOpaqueCaptureAddressAllocateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86891 · function

```
VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator VkMemoryOpaqueCaptureAddressAllocateInfo const&() const
```

Границы Ctags · строки 86891–86894

```
86893 Возвращает *reinterpret_cast<const VkMemoryOpaqueCaptureAddressAllocateInfo *>( this )
```

<a id="sym-1966093"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator VkMemoryOpaqueCaptureAddressAllocateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86896 · function

```
VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator VkMemoryOpaqueCaptureAddressAllocateInfo&()
```

Границы Ctags · строки 86896–86899

```
86898 Возвращает *reinterpret_cast<VkMemoryOpaqueCaptureAddressAllocateInfo *>( this )
```

<a id="sym-1966094"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator VkMemoryOpaqueCaptureAddressAllocateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86901 · function

```
VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator VkMemoryOpaqueCaptureAddressAllocateInfo const*() const
```

Границы Ctags · строки 86901–86904

```
86903 Возвращает reinterpret_cast<const VkMemoryOpaqueCaptureAddressAllocateInfo *>( this )
```

<a id="sym-1966095"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator VkMemoryOpaqueCaptureAddressAllocateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86906 · function

```
VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator VkMemoryOpaqueCaptureAddressAllocateInfo*()
```

Границы Ctags · строки 86906–86909

```
86908 Возвращает reinterpret_cast<VkMemoryOpaqueCaptureAddressAllocateInfo *>( this )
```

<a id="sym-1966096"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86912 · function

```
std::tuple<StructureType const &,const void * const &,uint64_t const &> VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, opaqueCaptureAddress . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86912–86915

```
86914 Возвращает std::tie( sType, pNext, opaqueCaptureAddress )
```

<a id="sym-1966097"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86919 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator <=>(MemoryOpaqueCaptureAddressAllocateInfo const &) const
```

Явное объявление · строки 86919–86919

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966098"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86921 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator ==(MemoryOpaqueCaptureAddressAllocateInfo const & rhs) const
```

AST · строки 86921–86928

```
86923 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
86924   Возвращает this->reflect() == rhs.reflect()
86925   Ветка препроцессора — # else
86926     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( opaqueCaptureAddress == rhs.opaqueCaptureAddress )
```

<a id="sym-1966099"></a>

## VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86930 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo::operator !=(MemoryOpaqueCaptureAddressAllocateInfo const & rhs) const
```

AST · строки 86930–86933

```
86932 Возвращает !operator==( rhs )
```

<a id="sym-1966100"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::MemoryPriorityAllocateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86968 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::MemoryPriorityAllocateInfoEXT(float priority_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 86968–86972

```
86971 Пустое тело функции.
```

<a id="sym-1966101"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::MemoryPriorityAllocateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86974 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::MemoryPriorityAllocateInfoEXT(MemoryPriorityAllocateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966102"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::MemoryPriorityAllocateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86976 · function

```
VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::MemoryPriorityAllocateInfoEXT(VkMemoryPriorityAllocateInfoEXT const & rhs)
```

AST · строки 86976–86979

```
86977 Инициализирует — : MemoryPriorityAllocateInfoEXT( *reinterpret_cast<MemoryPriorityAllocateInfoEXT const *>( &rhs ) )
86978 Пустое тело функции.
```

<a id="sym-1966103"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86981 · prototype

```
MemoryPriorityAllocateInfoEXT & VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator =(MemoryPriorityAllocateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966104"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86984 · function

```
MemoryPriorityAllocateInfoEXT & VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator =(VkMemoryPriorityAllocateInfoEXT const & rhs)
```

Границы Ctags · строки 86984–86988

```
86986 Записывает в *this значение *reinterpret_cast<MemoryPriorityAllocateInfoEXT const *>( &rhs )
86987 Возвращает *this
```

<a id="sym-1966105"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86991 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryPriorityAllocateInfoEXT & VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 86991–86995

```
86993 Записывает в pNext значение pNext_
86994 Возвращает *this
```

<a id="sym-1966106"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 86997 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryPriorityAllocateInfoEXT && VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 86997–87001

```
86999 Записывает в pNext значение pNext_
87000 Возвращает std::move( *this )
```

<a id="sym-1966107"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::setPriority

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87003 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryPriorityAllocateInfoEXT & VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::setPriority(float priority_)
```

Границы Ctags · строки 87003–87007

```
87005 Записывает в priority значение priority_
87006 Возвращает *this
```

<a id="sym-1966108"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::setPriority

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87009 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryPriorityAllocateInfoEXT && VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::setPriority(float priority_)
```

Границы Ctags · строки 87009–87013

```
87011 Записывает в priority значение priority_
87012 Возвращает std::move( *this )
```

<a id="sym-1966109"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator VkMemoryPriorityAllocateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87016 · function

```
VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator VkMemoryPriorityAllocateInfoEXT const&() const
```

Границы Ctags · строки 87016–87019

```
87018 Возвращает *reinterpret_cast<const VkMemoryPriorityAllocateInfoEXT *>( this )
```

<a id="sym-1966110"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator VkMemoryPriorityAllocateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87021 · function

```
VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator VkMemoryPriorityAllocateInfoEXT&()
```

Границы Ctags · строки 87021–87024

```
87023 Возвращает *reinterpret_cast<VkMemoryPriorityAllocateInfoEXT *>( this )
```

<a id="sym-1966111"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator VkMemoryPriorityAllocateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87026 · function

```
VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator VkMemoryPriorityAllocateInfoEXT const*() const
```

Границы Ctags · строки 87026–87029

```
87028 Возвращает reinterpret_cast<const VkMemoryPriorityAllocateInfoEXT *>( this )
```

<a id="sym-1966112"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator VkMemoryPriorityAllocateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87031 · function

```
VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator VkMemoryPriorityAllocateInfoEXT*()
```

Границы Ctags · строки 87031–87034

```
87033 Возвращает reinterpret_cast<VkMemoryPriorityAllocateInfoEXT *>( this )
```

<a id="sym-1966113"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87037 · function

```
std::tuple<StructureType const &,const void * const &,float const &> VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, priority . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87037–87040

```
87039 Возвращает std::tie( sType, pNext, priority )
```

<a id="sym-1966114"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87044 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator <=>(MemoryPriorityAllocateInfoEXT const &) const
```

Явное объявление · строки 87044–87044

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966115"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87046 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator ==(MemoryPriorityAllocateInfoEXT const & rhs) const
```

AST · строки 87046–87053

```
87048 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
87049   Возвращает this->reflect() == rhs.reflect()
87050   Ветка препроцессора — # else
87051     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( priority == rhs.priority )
```

<a id="sym-1966116"></a>

## VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87055 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT::operator !=(MemoryPriorityAllocateInfoEXT const & rhs) const
```

AST · строки 87055–87058

```
87057 Возвращает !operator==( rhs )
```

<a id="sym-1966117"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements::MemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87087 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryRequirements::MemoryRequirements(DeviceSize size_={},DeviceSize alignment_={},uint32_t memoryTypeBits_={} )
```

Границы Ctags · строки 87087–87092

```
87091 Пустое тело функции.
```

<a id="sym-1966118"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements::MemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87094 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryRequirements::MemoryRequirements(MemoryRequirements const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966119"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements::MemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87096 · function

```
VULKAN_HPP_NAMESPACE::MemoryRequirements::MemoryRequirements(VkMemoryRequirements const & rhs)
```

AST · строки 87096–87096

```
87096 Инициализирует — : MemoryRequirements( *reinterpret_cast<MemoryRequirements const *>( &rhs ) )
87096 Пустое тело функции.
```

<a id="sym-1966120"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87098 · prototype

```
MemoryRequirements & VULKAN_HPP_NAMESPACE::MemoryRequirements::operator =(MemoryRequirements const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966121"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87101 · function

```
MemoryRequirements & VULKAN_HPP_NAMESPACE::MemoryRequirements::operator =(VkMemoryRequirements const & rhs)
```

Границы Ctags · строки 87101–87105

```
87103 Записывает в *this значение *reinterpret_cast<MemoryRequirements const *>( &rhs )
87104 Возвращает *this
```

<a id="sym-1966122"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements::operator VkMemoryRequirements const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87107 · function

```
VULKAN_HPP_NAMESPACE::MemoryRequirements::operator VkMemoryRequirements const&() const
```

Границы Ctags · строки 87107–87110

```
87109 Возвращает *reinterpret_cast<const VkMemoryRequirements *>( this )
```

<a id="sym-1966123"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements::operator VkMemoryRequirements&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87112 · function

```
VULKAN_HPP_NAMESPACE::MemoryRequirements::operator VkMemoryRequirements&()
```

Границы Ctags · строки 87112–87115

```
87114 Возвращает *reinterpret_cast<VkMemoryRequirements *>( this )
```

<a id="sym-1966124"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements::operator VkMemoryRequirements const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87117 · function

```
VULKAN_HPP_NAMESPACE::MemoryRequirements::operator VkMemoryRequirements const*() const
```

Границы Ctags · строки 87117–87120

```
87119 Возвращает reinterpret_cast<const VkMemoryRequirements *>( this )
```

<a id="sym-1966125"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements::operator VkMemoryRequirements*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87122 · function

```
VULKAN_HPP_NAMESPACE::MemoryRequirements::operator VkMemoryRequirements*()
```

Границы Ctags · строки 87122–87125

```
87124 Возвращает reinterpret_cast<VkMemoryRequirements *>( this )
```

<a id="sym-1966126"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87128 · function

```
std::tuple<DeviceSize const &,DeviceSize const &,uint32_t const &> VULKAN_HPP_NAMESPACE::MemoryRequirements::reflect() const
```

Возвращает результат std::tie с аргументами  size, alignment, memoryTypeBits . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87128–87131

```
87130 Возвращает std::tie( size, alignment, memoryTypeBits )
```

<a id="sym-1966127"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87135 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryRequirements::operator <=>(MemoryRequirements const &) const
```

Явное объявление · строки 87135–87135

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966128"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87137 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryRequirements::operator ==(MemoryRequirements const & rhs) const
```

AST · строки 87137–87144

```
87139 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
87140   Возвращает this->reflect() == rhs.reflect()
87141   Ветка препроцессора — # else
87142     Возвращает ( size == rhs.size ) && ( alignment == rhs.alignment ) && ( memoryTypeBits == rhs.memoryTypeBits )
```

<a id="sym-1966129"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87146 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryRequirements::operator !=(MemoryRequirements const & rhs) const
```

AST · строки 87146–87149

```
87148 Возвращает !operator==( rhs )
```

<a id="sym-1966130"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements2::MemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87175 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryRequirements2::MemoryRequirements2(MemoryRequirements memoryRequirements_={},void * pNext_=nullptr)
```

Границы Ctags · строки 87175–87179

```
87178 Пустое тело функции.
```

<a id="sym-1966131"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements2::MemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87181 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryRequirements2::MemoryRequirements2(MemoryRequirements2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966132"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements2::MemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87183 · function

```
VULKAN_HPP_NAMESPACE::MemoryRequirements2::MemoryRequirements2(VkMemoryRequirements2 const & rhs)
```

AST · строки 87183–87185

```
87183 Инициализирует — : MemoryRequirements2( *reinterpret_cast<MemoryRequirements2 const *>( &rhs ) )
87184 Пустое тело функции.
```

<a id="sym-1966133"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87187 · prototype

```
MemoryRequirements2 & VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator =(MemoryRequirements2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966134"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87190 · function

```
MemoryRequirements2 & VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator =(VkMemoryRequirements2 const & rhs)
```

Границы Ctags · строки 87190–87194

```
87192 Записывает в *this значение *reinterpret_cast<MemoryRequirements2 const *>( &rhs )
87193 Возвращает *this
```

<a id="sym-1966135"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator VkMemoryRequirements2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87196 · function

```
VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator VkMemoryRequirements2 const&() const
```

Границы Ctags · строки 87196–87199

```
87198 Возвращает *reinterpret_cast<const VkMemoryRequirements2 *>( this )
```

<a id="sym-1966136"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator VkMemoryRequirements2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87201 · function

```
VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator VkMemoryRequirements2&()
```

Границы Ctags · строки 87201–87204

```
87203 Возвращает *reinterpret_cast<VkMemoryRequirements2 *>( this )
```

<a id="sym-1966137"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator VkMemoryRequirements2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87206 · function

```
VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator VkMemoryRequirements2 const*() const
```

Границы Ctags · строки 87206–87209

```
87208 Возвращает reinterpret_cast<const VkMemoryRequirements2 *>( this )
```

<a id="sym-1966138"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator VkMemoryRequirements2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87211 · function

```
VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator VkMemoryRequirements2*()
```

Границы Ctags · строки 87211–87214

```
87213 Возвращает reinterpret_cast<VkMemoryRequirements2 *>( this )
```

<a id="sym-1966139"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87217 · function

```
std::tuple<StructureType const &,void * const &,MemoryRequirements const &> VULKAN_HPP_NAMESPACE::MemoryRequirements2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memoryRequirements . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87217–87220

```
87219 Возвращает std::tie( sType, pNext, memoryRequirements )
```

<a id="sym-1966140"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87224 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator <=>(MemoryRequirements2 const &) const
```

Явное объявление · строки 87224–87224

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966141"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87226 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator ==(MemoryRequirements2 const & rhs) const
```

AST · строки 87226–87233

```
87228 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
87229   Возвращает this->reflect() == rhs.reflect()
87230   Ветка препроцессора — # else
87231     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memoryRequirements == rhs.memoryRequirements )
```

<a id="sym-1966142"></a>

## VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87235 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryRequirements2::operator !=(MemoryRequirements2 const & rhs) const
```

AST · строки 87235–87238

```
87237 Возвращает !operator==( rhs )
```

<a id="sym-1966143"></a>

## VULKAN_HPP_NAMESPACE::MemoryType::MemoryType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87269 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryType::MemoryType(MemoryPropertyFlags propertyFlags_={},uint32_t heapIndex_={} )
```

Границы Ctags · строки 87269–87273

```
87272 Пустое тело функции.
```

<a id="sym-1966144"></a>

## VULKAN_HPP_NAMESPACE::MemoryType::MemoryType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87275 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryType::MemoryType(MemoryType const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966145"></a>

## VULKAN_HPP_NAMESPACE::MemoryType::MemoryType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87277 · function

```
VULKAN_HPP_NAMESPACE::MemoryType::MemoryType(VkMemoryType const & rhs)
```

AST · строки 87277–87277

```
87277 Инициализирует — : MemoryType( *reinterpret_cast<MemoryType const *>( &rhs ) )
87277 Пустое тело функции.
```

<a id="sym-1966146"></a>

## VULKAN_HPP_NAMESPACE::MemoryType::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87279 · prototype

```
MemoryType & VULKAN_HPP_NAMESPACE::MemoryType::operator =(MemoryType const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966147"></a>

## VULKAN_HPP_NAMESPACE::MemoryType::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87282 · function

```
MemoryType & VULKAN_HPP_NAMESPACE::MemoryType::operator =(VkMemoryType const & rhs)
```

Границы Ctags · строки 87282–87286

```
87284 Записывает в *this значение *reinterpret_cast<MemoryType const *>( &rhs )
87285 Возвращает *this
```

<a id="sym-1966148"></a>

## VULKAN_HPP_NAMESPACE::MemoryType::operator VkMemoryType const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87288 · function

```
VULKAN_HPP_NAMESPACE::MemoryType::operator VkMemoryType const&() const
```

Границы Ctags · строки 87288–87291

```
87290 Возвращает *reinterpret_cast<const VkMemoryType *>( this )
```

<a id="sym-1966149"></a>

## VULKAN_HPP_NAMESPACE::MemoryType::operator VkMemoryType&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87293 · function

```
VULKAN_HPP_NAMESPACE::MemoryType::operator VkMemoryType&()
```

Границы Ctags · строки 87293–87296

```
87295 Возвращает *reinterpret_cast<VkMemoryType *>( this )
```

<a id="sym-1966150"></a>

## VULKAN_HPP_NAMESPACE::MemoryType::operator VkMemoryType const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87298 · function

```
VULKAN_HPP_NAMESPACE::MemoryType::operator VkMemoryType const*() const
```

Границы Ctags · строки 87298–87301

```
87300 Возвращает reinterpret_cast<const VkMemoryType *>( this )
```

<a id="sym-1966151"></a>

## VULKAN_HPP_NAMESPACE::MemoryType::operator VkMemoryType*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87303 · function

```
VULKAN_HPP_NAMESPACE::MemoryType::operator VkMemoryType*()
```

Границы Ctags · строки 87303–87306

```
87305 Возвращает reinterpret_cast<VkMemoryType *>( this )
```

<a id="sym-1966152"></a>

## VULKAN_HPP_NAMESPACE::MemoryType::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87309 · function

```
std::tuple<MemoryPropertyFlags const &,uint32_t const &> VULKAN_HPP_NAMESPACE::MemoryType::reflect() const
```

Возвращает результат std::tie с аргументами  propertyFlags, heapIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87309–87312

```
87311 Возвращает std::tie( propertyFlags, heapIndex )
```

<a id="sym-1966153"></a>

## VULKAN_HPP_NAMESPACE::MemoryType::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87316 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryType::operator <=>(MemoryType const &) const
```

Явное объявление · строки 87316–87316

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966154"></a>

## VULKAN_HPP_NAMESPACE::MemoryType::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87318 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryType::operator ==(MemoryType const & rhs) const
```

AST · строки 87318–87325

```
87320 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
87321   Возвращает this->reflect() == rhs.reflect()
87322   Ветка препроцессора — # else
87323     Возвращает ( propertyFlags == rhs.propertyFlags ) && ( heapIndex == rhs.heapIndex )
```

<a id="sym-1966155"></a>

## VULKAN_HPP_NAMESPACE::MemoryType::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87327 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryType::operator !=(MemoryType const & rhs) const
```

AST · строки 87327–87330

```
87329 Возвращает !operator==( rhs )
```

<a id="sym-1966156"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::MemoryUnmapInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87355 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::MemoryUnmapInfo(MemoryUnmapFlags flags_={},DeviceMemory memory_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 87355–87360

```
87359 Пустое тело функции.
```

<a id="sym-1966157"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::MemoryUnmapInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87362 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::MemoryUnmapInfo(MemoryUnmapInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966158"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::MemoryUnmapInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87364 · function

```
VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::MemoryUnmapInfo(VkMemoryUnmapInfo const & rhs)
```

AST · строки 87364–87364

```
87364 Инициализирует — : MemoryUnmapInfo( *reinterpret_cast<MemoryUnmapInfo const *>( &rhs ) )
87364 Пустое тело функции.
```

<a id="sym-1966159"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87366 · prototype

```
MemoryUnmapInfo & VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator =(MemoryUnmapInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966160"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87369 · function

```
MemoryUnmapInfo & VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator =(VkMemoryUnmapInfo const & rhs)
```

Границы Ctags · строки 87369–87373

```
87371 Записывает в *this значение *reinterpret_cast<MemoryUnmapInfo const *>( &rhs )
87372 Возвращает *this
```

<a id="sym-1966161"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87376 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryUnmapInfo & VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 87376–87380

```
87378 Записывает в pNext значение pNext_
87379 Возвращает *this
```

<a id="sym-1966162"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87382 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryUnmapInfo && VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 87382–87386

```
87384 Записывает в pNext значение pNext_
87385 Возвращает std::move( *this )
```

<a id="sym-1966163"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87388 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryUnmapInfo & VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::setFlags(MemoryUnmapFlags flags_)
```

Границы Ctags · строки 87388–87392

```
87390 Записывает в flags значение flags_
87391 Возвращает *this
```

<a id="sym-1966164"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87394 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryUnmapInfo && VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::setFlags(MemoryUnmapFlags flags_)
```

Границы Ctags · строки 87394–87398

```
87396 Записывает в flags значение flags_
87397 Возвращает std::move( *this )
```

<a id="sym-1966165"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87400 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryUnmapInfo & VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 87400–87404

```
87402 Записывает в memory значение memory_
87403 Возвращает *this
```

<a id="sym-1966166"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87406 · function

```
VULKAN_HPP_CONSTEXPR_14 MemoryUnmapInfo && VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 87406–87410

```
87408 Записывает в memory значение memory_
87409 Возвращает std::move( *this )
```

<a id="sym-1966167"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator VkMemoryUnmapInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87413 · function

```
VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator VkMemoryUnmapInfo const&() const
```

Границы Ctags · строки 87413–87416

```
87415 Возвращает *reinterpret_cast<const VkMemoryUnmapInfo *>( this )
```

<a id="sym-1966168"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator VkMemoryUnmapInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87418 · function

```
VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator VkMemoryUnmapInfo&()
```

Границы Ctags · строки 87418–87421

```
87420 Возвращает *reinterpret_cast<VkMemoryUnmapInfo *>( this )
```

<a id="sym-1966169"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator VkMemoryUnmapInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87423 · function

```
VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator VkMemoryUnmapInfo const*() const
```

Границы Ctags · строки 87423–87426

```
87425 Возвращает reinterpret_cast<const VkMemoryUnmapInfo *>( this )
```

<a id="sym-1966170"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator VkMemoryUnmapInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87428 · function

```
VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator VkMemoryUnmapInfo*()
```

Границы Ctags · строки 87428–87431

```
87430 Возвращает reinterpret_cast<VkMemoryUnmapInfo *>( this )
```

<a id="sym-1966171"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87434 · function

```
std::tuple<StructureType const &,const void * const &,MemoryUnmapFlags const &,DeviceMemory const &> VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, memory . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87434–87437

```
87436 Возвращает std::tie( sType, pNext, flags, memory )
```

<a id="sym-1966172"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87441 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator <=>(MemoryUnmapInfo const &) const
```

Явное объявление · строки 87441–87441

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966173"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87443 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator ==(MemoryUnmapInfo const & rhs) const
```

AST · строки 87443–87450

```
87445 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
87446   Возвращает this->reflect() == rhs.reflect()
87447   Ветка препроцессора — # else
87448     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( memory == rhs.memory )
```

<a id="sym-1966174"></a>

## VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87452 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryUnmapInfo::operator !=(MemoryUnmapInfo const & rhs) const
```

AST · строки 87452–87455

```
87454 Возвращает !operator==( rhs )
```

<a id="sym-1966175"></a>

## VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::MemoryWin32HandlePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87492 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::MemoryWin32HandlePropertiesKHR(uint32_t memoryTypeBits_={},void * pNext_=nullptr)
```

Границы Ctags · строки 87492–87496

```
87495 Пустое тело функции.
```

<a id="sym-1966176"></a>

## VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::MemoryWin32HandlePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87498 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::MemoryWin32HandlePropertiesKHR(MemoryWin32HandlePropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966177"></a>

## VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::MemoryWin32HandlePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87500 · function

```
VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::MemoryWin32HandlePropertiesKHR(VkMemoryWin32HandlePropertiesKHR const & rhs)
```

AST · строки 87500–87503

```
87501 Инициализирует — : MemoryWin32HandlePropertiesKHR( *reinterpret_cast<MemoryWin32HandlePropertiesKHR const *>( &rhs ) )
87502 Пустое тело функции.
```

<a id="sym-1966178"></a>

## VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87505 · prototype

```
MemoryWin32HandlePropertiesKHR & VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator =(MemoryWin32HandlePropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966179"></a>

## VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87508 · function

```
MemoryWin32HandlePropertiesKHR & VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator =(VkMemoryWin32HandlePropertiesKHR const & rhs)
```

Границы Ctags · строки 87508–87512

```
87510 Записывает в *this значение *reinterpret_cast<MemoryWin32HandlePropertiesKHR const *>( &rhs )
87511 Возвращает *this
```

<a id="sym-1966180"></a>

## VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator VkMemoryWin32HandlePropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87514 · function

```
VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator VkMemoryWin32HandlePropertiesKHR const&() const
```

Границы Ctags · строки 87514–87517

```
87516 Возвращает *reinterpret_cast<const VkMemoryWin32HandlePropertiesKHR *>( this )
```

<a id="sym-1966181"></a>

## VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator VkMemoryWin32HandlePropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87519 · function

```
VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator VkMemoryWin32HandlePropertiesKHR&()
```

Границы Ctags · строки 87519–87522

```
87521 Возвращает *reinterpret_cast<VkMemoryWin32HandlePropertiesKHR *>( this )
```

<a id="sym-1966182"></a>

## VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator VkMemoryWin32HandlePropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87524 · function

```
VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator VkMemoryWin32HandlePropertiesKHR const*() const
```

Границы Ctags · строки 87524–87527

```
87526 Возвращает reinterpret_cast<const VkMemoryWin32HandlePropertiesKHR *>( this )
```

<a id="sym-1966183"></a>

## VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator VkMemoryWin32HandlePropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87529 · function

```
VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator VkMemoryWin32HandlePropertiesKHR*()
```

Границы Ctags · строки 87529–87532

```
87531 Возвращает reinterpret_cast<VkMemoryWin32HandlePropertiesKHR *>( this )
```

<a id="sym-1966184"></a>

## VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87535 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memoryTypeBits . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87535–87538

```
87537 Возвращает std::tie( sType, pNext, memoryTypeBits )
```

<a id="sym-1966185"></a>

## VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87542 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator <=>(MemoryWin32HandlePropertiesKHR const &) const
```

Явное объявление · строки 87542–87542

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966186"></a>

## VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87544 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator ==(MemoryWin32HandlePropertiesKHR const & rhs) const
```

AST · строки 87544–87551

```
87546 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
87547   Возвращает this->reflect() == rhs.reflect()
87548   Ветка препроцессора — # else
87549     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memoryTypeBits == rhs.memoryTypeBits )
```

<a id="sym-1966187"></a>

## VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87553 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR::operator !=(MemoryWin32HandlePropertiesKHR const & rhs) const
```

AST · строки 87553–87556

```
87555 Возвращает !operator==( rhs )
```

<a id="sym-1966188"></a>

## VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::MemoryZirconHandlePropertiesFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87591 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::MemoryZirconHandlePropertiesFUCHSIA(uint32_t memoryTypeBits_={},void * pNext_=nullptr)
```

Границы Ctags · строки 87591–87595

```
87594 Пустое тело функции.
```

<a id="sym-1966189"></a>

## VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::MemoryZirconHandlePropertiesFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87597 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::MemoryZirconHandlePropertiesFUCHSIA(MemoryZirconHandlePropertiesFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966190"></a>

## VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::MemoryZirconHandlePropertiesFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87599 · function

```
VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::MemoryZirconHandlePropertiesFUCHSIA(VkMemoryZirconHandlePropertiesFUCHSIA const & rhs)
```

AST · строки 87599–87602

```
87600 Инициализирует — : MemoryZirconHandlePropertiesFUCHSIA( *reinterpret_cast<MemoryZirconHandlePropertiesFUCHSIA const *>( &rhs ) )
87601 Пустое тело функции.
```

<a id="sym-1966191"></a>

## VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87604 · prototype

```
MemoryZirconHandlePropertiesFUCHSIA & VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator =(MemoryZirconHandlePropertiesFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966192"></a>

## VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87607 · function

```
MemoryZirconHandlePropertiesFUCHSIA & VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator =(VkMemoryZirconHandlePropertiesFUCHSIA const & rhs)
```

Границы Ctags · строки 87607–87611

```
87609 Записывает в *this значение *reinterpret_cast<MemoryZirconHandlePropertiesFUCHSIA const *>( &rhs )
87610 Возвращает *this
```

<a id="sym-1966193"></a>

## VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator VkMemoryZirconHandlePropertiesFUCHSIA const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87613 · function

```
VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator VkMemoryZirconHandlePropertiesFUCHSIA const&() const
```

Границы Ctags · строки 87613–87616

```
87615 Возвращает *reinterpret_cast<const VkMemoryZirconHandlePropertiesFUCHSIA *>( this )
```

<a id="sym-1966194"></a>

## VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator VkMemoryZirconHandlePropertiesFUCHSIA&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87618 · function

```
VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator VkMemoryZirconHandlePropertiesFUCHSIA&()
```

Границы Ctags · строки 87618–87621

```
87620 Возвращает *reinterpret_cast<VkMemoryZirconHandlePropertiesFUCHSIA *>( this )
```

<a id="sym-1966195"></a>

## VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator VkMemoryZirconHandlePropertiesFUCHSIA const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87623 · function

```
VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator VkMemoryZirconHandlePropertiesFUCHSIA const*() const
```

Границы Ctags · строки 87623–87626

```
87625 Возвращает reinterpret_cast<const VkMemoryZirconHandlePropertiesFUCHSIA *>( this )
```

<a id="sym-1966196"></a>

## VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator VkMemoryZirconHandlePropertiesFUCHSIA*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87628 · function

```
VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator VkMemoryZirconHandlePropertiesFUCHSIA*()
```

Границы Ctags · строки 87628–87631

```
87630 Возвращает reinterpret_cast<VkMemoryZirconHandlePropertiesFUCHSIA *>( this )
```

<a id="sym-1966197"></a>

## VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87634 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memoryTypeBits . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87634–87637

```
87636 Возвращает std::tie( sType, pNext, memoryTypeBits )
```

<a id="sym-1966198"></a>

## VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87641 · prototype

```
auto VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator <=>(MemoryZirconHandlePropertiesFUCHSIA const &) const
```

Явное объявление · строки 87641–87641

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966199"></a>

## VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87643 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator ==(MemoryZirconHandlePropertiesFUCHSIA const & rhs) const
```

AST · строки 87643–87650

```
87645 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
87646   Возвращает this->reflect() == rhs.reflect()
87647   Ветка препроцессора — # else
87648     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memoryTypeBits == rhs.memoryTypeBits )
```

<a id="sym-1966200"></a>

## VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87652 · function

```
bool VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA::operator !=(MemoryZirconHandlePropertiesFUCHSIA const & rhs) const
```

AST · строки 87652–87655

```
87654 Возвращает !operator==( rhs )
```

<a id="sym-1966201"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::MetalSurfaceCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87690 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::MetalSurfaceCreateInfoEXT(MetalSurfaceCreateFlagsEXT flags_={},const CAMetalLayer * pLayer_={},const void * pNext_=nullptr)
```

AST · строки 87690–87695

```
87691 Инициализирует — : pNext{ pNext_ } , flags{ flags_ } , pLayer{ pLayer_ }
87694 Пустое тело функции.
```

<a id="sym-1966202"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::MetalSurfaceCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87697 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::MetalSurfaceCreateInfoEXT(MetalSurfaceCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966203"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::MetalSurfaceCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87699 · function

```
VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::MetalSurfaceCreateInfoEXT(VkMetalSurfaceCreateInfoEXT const & rhs)
```

AST · строки 87699–87702

```
87700 Инициализирует — : MetalSurfaceCreateInfoEXT( *reinterpret_cast<MetalSurfaceCreateInfoEXT const *>( &rhs ) )
87701 Пустое тело функции.
```

<a id="sym-1966204"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87704 · prototype

```
MetalSurfaceCreateInfoEXT & VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator =(MetalSurfaceCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966205"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87707 · function

```
MetalSurfaceCreateInfoEXT & VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator =(VkMetalSurfaceCreateInfoEXT const & rhs)
```

Границы Ctags · строки 87707–87711

```
87709 Записывает в *this значение *reinterpret_cast<MetalSurfaceCreateInfoEXT const *>( &rhs )
87710 Возвращает *this
```

<a id="sym-1966206"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87714 · function

```
VULKAN_HPP_CONSTEXPR_14 MetalSurfaceCreateInfoEXT & VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 87714–87718

```
87716 Записывает в pNext значение pNext_
87717 Возвращает *this
```

<a id="sym-1966207"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87720 · function

```
VULKAN_HPP_CONSTEXPR_14 MetalSurfaceCreateInfoEXT && VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 87720–87724

```
87722 Записывает в pNext значение pNext_
87723 Возвращает std::move( *this )
```

<a id="sym-1966208"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87726 · function

```
VULKAN_HPP_CONSTEXPR_14 MetalSurfaceCreateInfoEXT & VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::setFlags(MetalSurfaceCreateFlagsEXT flags_)
```

Границы Ctags · строки 87726–87730

```
87728 Записывает в flags значение flags_
87729 Возвращает *this
```

<a id="sym-1966209"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87732 · function

```
VULKAN_HPP_CONSTEXPR_14 MetalSurfaceCreateInfoEXT && VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::setFlags(MetalSurfaceCreateFlagsEXT flags_)
```

Границы Ctags · строки 87732–87736

```
87734 Записывает в flags значение flags_
87735 Возвращает std::move( *this )
```

<a id="sym-1966210"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::setPLayer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87738 · function

```
VULKAN_HPP_CONSTEXPR_14 MetalSurfaceCreateInfoEXT & VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::setPLayer(const CAMetalLayer * pLayer_)
```

Границы Ctags · строки 87738–87742

```
87740 Записывает в pLayer значение pLayer_
87741 Возвращает *this
```

<a id="sym-1966211"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::setPLayer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87744 · function

```
VULKAN_HPP_CONSTEXPR_14 MetalSurfaceCreateInfoEXT && VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::setPLayer(const CAMetalLayer * pLayer_)
```

Границы Ctags · строки 87744–87748

```
87746 Записывает в pLayer значение pLayer_
87747 Возвращает std::move( *this )
```

<a id="sym-1966212"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator VkMetalSurfaceCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87751 · function

```
VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator VkMetalSurfaceCreateInfoEXT const&() const
```

Границы Ctags · строки 87751–87754

```
87753 Возвращает *reinterpret_cast<const VkMetalSurfaceCreateInfoEXT *>( this )
```

<a id="sym-1966213"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator VkMetalSurfaceCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87756 · function

```
VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator VkMetalSurfaceCreateInfoEXT&()
```

Границы Ctags · строки 87756–87759

```
87758 Возвращает *reinterpret_cast<VkMetalSurfaceCreateInfoEXT *>( this )
```

<a id="sym-1966214"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator VkMetalSurfaceCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87761 · function

```
VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator VkMetalSurfaceCreateInfoEXT const*() const
```

Границы Ctags · строки 87761–87764

```
87763 Возвращает reinterpret_cast<const VkMetalSurfaceCreateInfoEXT *>( this )
```

<a id="sym-1966215"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator VkMetalSurfaceCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87766 · function

```
VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator VkMetalSurfaceCreateInfoEXT*()
```

Границы Ctags · строки 87766–87769

```
87768 Возвращает reinterpret_cast<VkMetalSurfaceCreateInfoEXT *>( this )
```

<a id="sym-1966216"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87773 · function

```
std::tuple<StructureType const &,const void * const &,MetalSurfaceCreateFlagsEXT const &,const CAMetalLayer * const &> VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, pLayer . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87773–87776

```
87775 Возвращает std::tie( sType, pNext, flags, pLayer )
```

<a id="sym-1966217"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87780 · prototype

```
auto VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator <=>(MetalSurfaceCreateInfoEXT const &) const
```

Явное объявление · строки 87780–87780

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966218"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87782 · function

```
bool VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator ==(MetalSurfaceCreateInfoEXT const & rhs) const
```

AST · строки 87782–87789

```
87784 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
87785   Возвращает this->reflect() == rhs.reflect()
87786   Ветка препроцессора — # else
87787     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( pLayer == rhs.pLayer )
```

<a id="sym-1966219"></a>

## VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87791 · function

```
bool VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT::operator !=(MetalSurfaceCreateInfoEXT const & rhs) const
```

AST · строки 87791–87794

```
87793 Возвращает !operator==( rhs )
```

<a id="sym-1966220"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::MicromapBuildInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87828 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::MicromapBuildInfoEXT(MicromapTypeEXT type_=MicromapTypeEXT::eOpacityMicromap,BuildMicromapFlagsEXT flags_={},BuildMicromapModeEXT mode_=BuildMicromapModeEXT::eBuild,MicromapEXT dstMicromap_={},uint32_t usageCountsCount_={},const MicromapUsageEXT * pUsageCounts_={},const MicromapUsageEXT * const * ppUsageCounts_={},DeviceOrHostAddressConstKHR data_={},DeviceOrHostAddressKHR scratchData_={},DeviceOrHostAddressConstKHR triangleArray_={},DeviceSize triangleArrayStride_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 87828–87853

```
87852 Пустое тело функции.
```

<a id="sym-1966221"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::MicromapBuildInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87855 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::MicromapBuildInfoEXT(MicromapBuildInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966222"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::MicromapBuildInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87857 · function

```
VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::MicromapBuildInfoEXT(VkMicromapBuildInfoEXT const & rhs)
```

AST · строки 87857–87860

```
87858 Инициализирует — : MicromapBuildInfoEXT( *reinterpret_cast<MicromapBuildInfoEXT const *>( &rhs ) )
87859 Пустое тело функции.
```

<a id="sym-1966223"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::MicromapBuildInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87863 · function

```
VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::MicromapBuildInfoEXT(MicromapTypeEXT type_,BuildMicromapFlagsEXT flags_,BuildMicromapModeEXT mode_,MicromapEXT dstMicromap_,ArrayProxyNoTemporaries<const MicromapUsageEXT> const & usageCounts_,ArrayProxyNoTemporaries<const MicromapUsageEXT * const> const & pUsageCounts_={},DeviceOrHostAddressConstKHR data_={},DeviceOrHostAddressKHR scratchData_={},DeviceOrHostAddressConstKHR triangleArray_={},DeviceSize triangleArrayStride_={},const void * pNext_=nullptr)
```

AST · строки 87863–87895

```
87874 Инициализирует — : pNext( pNext_ ) , type( type_ ) , flags( flags_ ) , mode( mode_ ) , dstMicromap( dstMicromap_ ) , usageCountsCount( static_cast<uint32_t>( !usageCounts_.empty() ? usageCounts_.size() : pUsageCounts_.size() ) ) , pUsageCounts( usageCounts_.data() ) , ppUsageCounts( pUsageCounts_.data() ) , data( data_ ) , scratchData( scratchData_ ) , triangleArray( triangleArray_ ) , triangleArrayStride( triangleArrayStride_ )
87887 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
87888   Вызывает VULKAN_HPP_ASSERT( ( !usageCounts_.empty() + !pUsageCounts_.empty() ) <= 1 )
87889   Ветка препроцессора — # else
87890     Если ( 1 < ( !usageCounts_.empty() + !pUsageCounts_.empty() ) )
87892       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::MicromapBuildInfoEXT::MicromapBuildInfoEXT: 1 < ( !usageCounts_.empty() + !pUsageCounts_.empty() )" );
```

<a id="sym-1966224"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87898 · prototype

```
MicromapBuildInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::operator =(MicromapBuildInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966225"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87901 · function

```
MicromapBuildInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::operator =(VkMicromapBuildInfoEXT const & rhs)
```

Границы Ctags · строки 87901–87905

```
87903 Записывает в *this значение *reinterpret_cast<MicromapBuildInfoEXT const *>( &rhs )
87904 Возвращает *this
```

<a id="sym-1966226"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87908 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 87908–87912

```
87910 Записывает в pNext значение pNext_
87911 Возвращает *this
```

<a id="sym-1966227"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87914 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT && VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 87914–87918

```
87916 Записывает в pNext значение pNext_
87917 Возвращает std::move( *this )
```

<a id="sym-1966228"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87920 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setType(MicromapTypeEXT type_)
```

Границы Ctags · строки 87920–87924

```
87922 Записывает в type значение type_
87923 Возвращает *this
```

<a id="sym-1966229"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87926 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT && VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setType(MicromapTypeEXT type_)
```

Границы Ctags · строки 87926–87930

```
87928 Записывает в type значение type_
87929 Возвращает std::move( *this )
```

<a id="sym-1966230"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87932 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setFlags(BuildMicromapFlagsEXT flags_)
```

Границы Ctags · строки 87932–87936

```
87934 Записывает в flags значение flags_
87935 Возвращает *this
```

<a id="sym-1966231"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87938 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT && VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setFlags(BuildMicromapFlagsEXT flags_)
```

Границы Ctags · строки 87938–87942

```
87940 Записывает в flags значение flags_
87941 Возвращает std::move( *this )
```

<a id="sym-1966232"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87944 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setMode(BuildMicromapModeEXT mode_)
```

Границы Ctags · строки 87944–87948

```
87946 Записывает в mode значение mode_
87947 Возвращает *this
```

<a id="sym-1966233"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87950 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT && VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setMode(BuildMicromapModeEXT mode_)
```

Границы Ctags · строки 87950–87954

```
87952 Записывает в mode значение mode_
87953 Возвращает std::move( *this )
```

<a id="sym-1966234"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setDstMicromap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87956 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setDstMicromap(MicromapEXT dstMicromap_)
```

Границы Ctags · строки 87956–87960

```
87958 Записывает в dstMicromap значение dstMicromap_
87959 Возвращает *this
```

<a id="sym-1966235"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setDstMicromap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87962 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT && VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setDstMicromap(MicromapEXT dstMicromap_)
```

Границы Ctags · строки 87962–87966

```
87964 Записывает в dstMicromap значение dstMicromap_
87965 Возвращает std::move( *this )
```

<a id="sym-1966236"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setUsageCountsCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87968 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setUsageCountsCount(uint32_t usageCountsCount_)
```

Границы Ctags · строки 87968–87972

```
87970 Записывает в usageCountsCount значение usageCountsCount_
87971 Возвращает *this
```

<a id="sym-1966237"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setUsageCountsCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87974 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT && VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setUsageCountsCount(uint32_t usageCountsCount_)
```

Границы Ctags · строки 87974–87978

```
87976 Записывает в usageCountsCount значение usageCountsCount_
87977 Возвращает std::move( *this )
```

<a id="sym-1966238"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setPUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87980 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setPUsageCounts(const MicromapUsageEXT * pUsageCounts_)
```

Границы Ctags · строки 87980–87984

```
87982 Записывает в pUsageCounts значение pUsageCounts_
87983 Возвращает *this
```

<a id="sym-1966239"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setPUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87986 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT && VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setPUsageCounts(const MicromapUsageEXT * pUsageCounts_)
```

Границы Ctags · строки 87986–87990

```
87988 Записывает в pUsageCounts значение pUsageCounts_
87989 Возвращает std::move( *this )
```

<a id="sym-1966240"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 87993 · function

```
MicromapBuildInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setUsageCounts(ArrayProxyNoTemporaries<const MicromapUsageEXT> const & usageCounts_)
```

Границы Ctags · строки 87993–87998

```
87995 Записывает в usageCountsCount значение static_cast<uint32_t>( usageCounts_.size() )
87996 Записывает в pUsageCounts значение usageCounts_.data()
87997 Возвращает *this
```

<a id="sym-1966241"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setPpUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88001 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setPpUsageCounts(const MicromapUsageEXT * const * ppUsageCounts_)
```

Границы Ctags · строки 88001–88005

```
88003 Записывает в ppUsageCounts значение ppUsageCounts_
88004 Возвращает *this
```

<a id="sym-1966242"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setPpUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88007 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT && VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setPpUsageCounts(const MicromapUsageEXT * const * ppUsageCounts_)
```

Границы Ctags · строки 88007–88011

```
88009 Записывает в ppUsageCounts значение ppUsageCounts_
88010 Возвращает std::move( *this )
```

<a id="sym-1966243"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setPUsageCounts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88014 · function

```
MicromapBuildInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setPUsageCounts(ArrayProxyNoTemporaries<const MicromapUsageEXT * const> const & pUsageCounts_)
```

Границы Ctags · строки 88014–88019

```
88016 Записывает в usageCountsCount значение static_cast<uint32_t>( pUsageCounts_.size() )
88017 Записывает в ppUsageCounts значение pUsageCounts_.data()
88018 Возвращает *this
```

<a id="sym-1966244"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88022 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setData(DeviceOrHostAddressConstKHR const & data_)
```

Границы Ctags · строки 88022–88026

```
88024 Записывает в data значение data_
88025 Возвращает *this
```

<a id="sym-1966245"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88028 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT && VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setData(DeviceOrHostAddressConstKHR const & data_)
```

Границы Ctags · строки 88028–88032

```
88030 Записывает в data значение data_
88031 Возвращает std::move( *this )
```

<a id="sym-1966246"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setScratchData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88034 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setScratchData(DeviceOrHostAddressKHR const & scratchData_)
```

Границы Ctags · строки 88034–88038

```
88036 Записывает в scratchData значение scratchData_
88037 Возвращает *this
```

<a id="sym-1966247"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setScratchData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88040 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT && VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setScratchData(DeviceOrHostAddressKHR const & scratchData_)
```

Границы Ctags · строки 88040–88044

```
88042 Записывает в scratchData значение scratchData_
88043 Возвращает std::move( *this )
```

<a id="sym-1966248"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setTriangleArray

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88046 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setTriangleArray(DeviceOrHostAddressConstKHR const & triangleArray_)
```

Границы Ctags · строки 88046–88050

```
88048 Записывает в triangleArray значение triangleArray_
88049 Возвращает *this
```

<a id="sym-1966249"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setTriangleArray

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88052 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT && VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setTriangleArray(DeviceOrHostAddressConstKHR const & triangleArray_)
```

Границы Ctags · строки 88052–88056

```
88054 Записывает в triangleArray значение triangleArray_
88055 Возвращает std::move( *this )
```

<a id="sym-1966250"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setTriangleArrayStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88058 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setTriangleArrayStride(DeviceSize triangleArrayStride_)
```

Границы Ctags · строки 88058–88062

```
88060 Записывает в triangleArrayStride значение triangleArrayStride_
88061 Возвращает *this
```

<a id="sym-1966251"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setTriangleArrayStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88064 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildInfoEXT && VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::setTriangleArrayStride(DeviceSize triangleArrayStride_)
```

Границы Ctags · строки 88064–88068

```
88066 Записывает в triangleArrayStride значение triangleArrayStride_
88067 Возвращает std::move( *this )
```

<a id="sym-1966252"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::operator VkMicromapBuildInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88071 · function

```
VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::operator VkMicromapBuildInfoEXT const&() const
```

Границы Ctags · строки 88071–88074

```
88073 Возвращает *reinterpret_cast<const VkMicromapBuildInfoEXT *>( this )
```

<a id="sym-1966253"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::operator VkMicromapBuildInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88076 · function

```
VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::operator VkMicromapBuildInfoEXT&()
```

Границы Ctags · строки 88076–88079

```
88078 Возвращает *reinterpret_cast<VkMicromapBuildInfoEXT *>( this )
```

<a id="sym-1966254"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::operator VkMicromapBuildInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88081 · function

```
VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::operator VkMicromapBuildInfoEXT const*() const
```

Границы Ctags · строки 88081–88084

```
88083 Возвращает reinterpret_cast<const VkMicromapBuildInfoEXT *>( this )
```

<a id="sym-1966255"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::operator VkMicromapBuildInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88086 · function

```
VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::operator VkMicromapBuildInfoEXT*()
```

Границы Ctags · строки 88086–88089

```
88088 Возвращает reinterpret_cast<VkMicromapBuildInfoEXT *>( this )
```

<a id="sym-1966256"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88105 · function

```
VULKAN_HPP_NAMESPACE::MicromapBuildInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, type, flags, mode, dstMicromap, usageCountsCount, pUsageCounts, ppUsageCounts, data, scratchData, triangleArray, triangleArrayStride . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88105–88109

```
88107 Возвращает std::tie( sType, pNext, type, flags, mode, dstMicromap, usageCountsCount, pUsageCounts, ppUsageCounts, data, scratchData, triangleArray, triangleArrayStride )
```

<a id="sym-1966257"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::MicromapBuildSizesInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88151 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::MicromapBuildSizesInfoEXT(DeviceSize micromapSize_={},DeviceSize buildScratchSize_={},Bool32 discardable_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 88151–88160

```
88159 Пустое тело функции.
```

<a id="sym-1966258"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::MicromapBuildSizesInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88162 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::MicromapBuildSizesInfoEXT(MicromapBuildSizesInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966259"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::MicromapBuildSizesInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88164 · function

```
VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::MicromapBuildSizesInfoEXT(VkMicromapBuildSizesInfoEXT const & rhs)
```

AST · строки 88164–88167

```
88165 Инициализирует — : MicromapBuildSizesInfoEXT( *reinterpret_cast<MicromapBuildSizesInfoEXT const *>( &rhs ) )
88166 Пустое тело функции.
```

<a id="sym-1966260"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88169 · prototype

```
MicromapBuildSizesInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator =(MicromapBuildSizesInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966261"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88172 · function

```
MicromapBuildSizesInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator =(VkMicromapBuildSizesInfoEXT const & rhs)
```

Границы Ctags · строки 88172–88176

```
88174 Записывает в *this значение *reinterpret_cast<MicromapBuildSizesInfoEXT const *>( &rhs )
88175 Возвращает *this
```

<a id="sym-1966262"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88179 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildSizesInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 88179–88183

```
88181 Записывает в pNext значение pNext_
88182 Возвращает *this
```

<a id="sym-1966263"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88185 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildSizesInfoEXT && VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 88185–88189

```
88187 Записывает в pNext значение pNext_
88188 Возвращает std::move( *this )
```

<a id="sym-1966264"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::setMicromapSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88191 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildSizesInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::setMicromapSize(DeviceSize micromapSize_)
```

Границы Ctags · строки 88191–88195

```
88193 Записывает в micromapSize значение micromapSize_
88194 Возвращает *this
```

<a id="sym-1966265"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::setMicromapSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88197 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildSizesInfoEXT && VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::setMicromapSize(DeviceSize micromapSize_)
```

Границы Ctags · строки 88197–88201

```
88199 Записывает в micromapSize значение micromapSize_
88200 Возвращает std::move( *this )
```

<a id="sym-1966266"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::setBuildScratchSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88203 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildSizesInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::setBuildScratchSize(DeviceSize buildScratchSize_)
```

Границы Ctags · строки 88203–88207

```
88205 Записывает в buildScratchSize значение buildScratchSize_
88206 Возвращает *this
```

<a id="sym-1966267"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::setBuildScratchSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88209 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildSizesInfoEXT && VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::setBuildScratchSize(DeviceSize buildScratchSize_)
```

Границы Ctags · строки 88209–88213

```
88211 Записывает в buildScratchSize значение buildScratchSize_
88212 Возвращает std::move( *this )
```

<a id="sym-1966268"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::setDiscardable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88215 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildSizesInfoEXT & VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::setDiscardable(Bool32 discardable_)
```

Границы Ctags · строки 88215–88219

```
88217 Записывает в discardable значение discardable_
88218 Возвращает *this
```

<a id="sym-1966269"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::setDiscardable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88221 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapBuildSizesInfoEXT && VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::setDiscardable(Bool32 discardable_)
```

Границы Ctags · строки 88221–88225

```
88223 Записывает в discardable значение discardable_
88224 Возвращает std::move( *this )
```

<a id="sym-1966270"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator VkMicromapBuildSizesInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88228 · function

```
VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator VkMicromapBuildSizesInfoEXT const&() const
```

Границы Ctags · строки 88228–88231

```
88230 Возвращает *reinterpret_cast<const VkMicromapBuildSizesInfoEXT *>( this )
```

<a id="sym-1966271"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator VkMicromapBuildSizesInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88233 · function

```
VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator VkMicromapBuildSizesInfoEXT&()
```

Границы Ctags · строки 88233–88236

```
88235 Возвращает *reinterpret_cast<VkMicromapBuildSizesInfoEXT *>( this )
```

<a id="sym-1966272"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator VkMicromapBuildSizesInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88238 · function

```
VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator VkMicromapBuildSizesInfoEXT const*() const
```

Границы Ctags · строки 88238–88241

```
88240 Возвращает reinterpret_cast<const VkMicromapBuildSizesInfoEXT *>( this )
```

<a id="sym-1966273"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator VkMicromapBuildSizesInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88243 · function

```
VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator VkMicromapBuildSizesInfoEXT*()
```

Границы Ctags · строки 88243–88246

```
88245 Возвращает reinterpret_cast<VkMicromapBuildSizesInfoEXT *>( this )
```

<a id="sym-1966274"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88249 · function

```
std::tuple<StructureType const &,const void * const &,DeviceSize const &,DeviceSize const &,Bool32 const &> VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, micromapSize, buildScratchSize, discardable . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 88249–88252

```
88251 Возвращает std::tie( sType, pNext, micromapSize, buildScratchSize, discardable )
```

<a id="sym-1966275"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88256 · prototype

```
auto VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator <=>(MicromapBuildSizesInfoEXT const &) const
```

Явное объявление · строки 88256–88256

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966276"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88258 · function

```
bool VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator ==(MicromapBuildSizesInfoEXT const & rhs) const
```

AST · строки 88258–88266

```
88260 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
88261   Возвращает this->reflect() == rhs.reflect()
88262   Ветка препроцессора — # else
88263     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( micromapSize == rhs.micromapSize ) && ( buildScratchSize == rhs.buildScratchSize ) && ( discardable == rhs.discardable )
```

<a id="sym-1966277"></a>

## VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88268 · function

```
bool VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT::operator !=(MicromapBuildSizesInfoEXT const & rhs) const
```

AST · строки 88268–88271

```
88270 Возвращает !operator==( rhs )
```

<a id="sym-1966278"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::MicromapCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88305 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::MicromapCreateInfoEXT(MicromapCreateFlagsEXT createFlags_={},Buffer buffer_={},DeviceSize offset_={},DeviceSize size_={},MicromapTypeEXT type_=MicromapTypeEXT::eOpacityMicromap,DeviceAddress deviceAddress_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 88305–88320

```
88319 Пустое тело функции.
```

<a id="sym-1966279"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::MicromapCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88322 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::MicromapCreateInfoEXT(MicromapCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966280"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::MicromapCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88324 · function

```
VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::MicromapCreateInfoEXT(VkMicromapCreateInfoEXT const & rhs)
```

AST · строки 88324–88327

```
88325 Инициализирует — : MicromapCreateInfoEXT( *reinterpret_cast<MicromapCreateInfoEXT const *>( &rhs ) )
88326 Пустое тело функции.
```

<a id="sym-1966281"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88329 · prototype

```
MicromapCreateInfoEXT & VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator =(MicromapCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966282"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88332 · function

```
MicromapCreateInfoEXT & VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator =(VkMicromapCreateInfoEXT const & rhs)
```

Границы Ctags · строки 88332–88336

```
88334 Записывает в *this значение *reinterpret_cast<MicromapCreateInfoEXT const *>( &rhs )
88335 Возвращает *this
```

<a id="sym-1966283"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88339 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapCreateInfoEXT & VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 88339–88343

```
88341 Записывает в pNext значение pNext_
88342 Возвращает *this
```

<a id="sym-1966284"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88345 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapCreateInfoEXT && VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 88345–88349

```
88347 Записывает в pNext значение pNext_
88348 Возвращает std::move( *this )
```

<a id="sym-1966285"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88351 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapCreateInfoEXT & VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setCreateFlags(MicromapCreateFlagsEXT createFlags_)
```

Границы Ctags · строки 88351–88355

```
88353 Записывает в createFlags значение createFlags_
88354 Возвращает *this
```

<a id="sym-1966286"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88357 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapCreateInfoEXT && VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setCreateFlags(MicromapCreateFlagsEXT createFlags_)
```

Границы Ctags · строки 88357–88361

```
88359 Записывает в createFlags значение createFlags_
88360 Возвращает std::move( *this )
```

<a id="sym-1966287"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88363 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapCreateInfoEXT & VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 88363–88367

```
88365 Записывает в buffer значение buffer_
88366 Возвращает *this
```

<a id="sym-1966288"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88369 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapCreateInfoEXT && VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 88369–88373

```
88371 Записывает в buffer значение buffer_
88372 Возвращает std::move( *this )
```

<a id="sym-1966289"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88375 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapCreateInfoEXT & VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 88375–88379

```
88377 Записывает в offset значение offset_
88378 Возвращает *this
```

<a id="sym-1966290"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88381 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapCreateInfoEXT && VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setOffset(DeviceSize offset_)
```

Границы Ctags · строки 88381–88385

```
88383 Записывает в offset значение offset_
88384 Возвращает std::move( *this )
```

<a id="sym-1966291"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88387 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapCreateInfoEXT & VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setSize(DeviceSize size_)
```

Границы Ctags · строки 88387–88391

```
88389 Записывает в size значение size_
88390 Возвращает *this
```

<a id="sym-1966292"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88393 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapCreateInfoEXT && VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setSize(DeviceSize size_)
```

Границы Ctags · строки 88393–88397

```
88395 Записывает в size значение size_
88396 Возвращает std::move( *this )
```

<a id="sym-1966293"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88399 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapCreateInfoEXT & VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setType(MicromapTypeEXT type_)
```

Границы Ctags · строки 88399–88403

```
88401 Записывает в type значение type_
88402 Возвращает *this
```

<a id="sym-1966294"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88405 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapCreateInfoEXT && VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setType(MicromapTypeEXT type_)
```

Границы Ctags · строки 88405–88409

```
88407 Записывает в type значение type_
88408 Возвращает std::move( *this )
```

<a id="sym-1966295"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88411 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapCreateInfoEXT & VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setDeviceAddress(DeviceAddress deviceAddress_)
```

Границы Ctags · строки 88411–88415

```
88413 Записывает в deviceAddress значение deviceAddress_
88414 Возвращает *this
```

<a id="sym-1966296"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88417 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapCreateInfoEXT && VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::setDeviceAddress(DeviceAddress deviceAddress_)
```

Границы Ctags · строки 88417–88421

```
88419 Записывает в deviceAddress значение deviceAddress_
88420 Возвращает std::move( *this )
```

<a id="sym-1966297"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator VkMicromapCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88424 · function

```
VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator VkMicromapCreateInfoEXT const&() const
```

Границы Ctags · строки 88424–88427

```
88426 Возвращает *reinterpret_cast<const VkMicromapCreateInfoEXT *>( this )
```

<a id="sym-1966298"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator VkMicromapCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88429 · function

```
VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator VkMicromapCreateInfoEXT&()
```

Границы Ctags · строки 88429–88432

```
88431 Возвращает *reinterpret_cast<VkMicromapCreateInfoEXT *>( this )
```

<a id="sym-1966299"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator VkMicromapCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88434 · function

```
VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator VkMicromapCreateInfoEXT const*() const
```

Границы Ctags · строки 88434–88437

```
88436 Возвращает reinterpret_cast<const VkMicromapCreateInfoEXT *>( this )
```

<a id="sym-1966300"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator VkMicromapCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88439 · function

```
VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator VkMicromapCreateInfoEXT*()
```

Границы Ctags · строки 88439–88442

```
88441 Возвращает reinterpret_cast<VkMicromapCreateInfoEXT *>( this )
```

<a id="sym-1966301"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88453 · function

```
VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, createFlags, buffer, offset, size, type, deviceAddress . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88453–88456

```
88455 Возвращает std::tie( sType, pNext, createFlags, buffer, offset, size, type, deviceAddress )
```

<a id="sym-1966302"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88460 · prototype

```
auto VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator <=>(MicromapCreateInfoEXT const &) const
```

Явное объявление · строки 88460–88460

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966303"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88462 · function

```
bool VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator ==(MicromapCreateInfoEXT const & rhs) const
```

AST · строки 88462–88470

```
88464 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
88465   Возвращает this->reflect() == rhs.reflect()
88466   Ветка препроцессора — # else
88467     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( createFlags == rhs.createFlags ) && ( buffer == rhs.buffer ) && ( offset == rhs.offset ) && ( size == rhs.size ) && ( type == rhs.type ) && ( deviceAddress == rhs.deviceAddress )
```

<a id="sym-1966304"></a>

## VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88472 · function

```
bool VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT::operator !=(MicromapCreateInfoEXT const & rhs) const
```

AST · строки 88472–88475

```
88474 Возвращает !operator==( rhs )
```

<a id="sym-1966305"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::MicromapTriangleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88509 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::MicromapTriangleEXT(uint32_t dataOffset_={},uint16_t subdivisionLevel_={},uint16_t format_={} )
```

Границы Ctags · строки 88509–88514

```
88513 Пустое тело функции.
```

<a id="sym-1966306"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::MicromapTriangleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88516 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::MicromapTriangleEXT(MicromapTriangleEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966307"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::MicromapTriangleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88518 · function

```
VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::MicromapTriangleEXT(VkMicromapTriangleEXT const & rhs)
```

AST · строки 88518–88520

```
88518 Инициализирует — : MicromapTriangleEXT( *reinterpret_cast<MicromapTriangleEXT const *>( &rhs ) )
88519 Пустое тело функции.
```

<a id="sym-1966308"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88522 · prototype

```
MicromapTriangleEXT & VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator =(MicromapTriangleEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966309"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88525 · function

```
MicromapTriangleEXT & VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator =(VkMicromapTriangleEXT const & rhs)
```

Границы Ctags · строки 88525–88529

```
88527 Записывает в *this значение *reinterpret_cast<MicromapTriangleEXT const *>( &rhs )
88528 Возвращает *this
```

<a id="sym-1966310"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::setDataOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88532 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapTriangleEXT & VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::setDataOffset(uint32_t dataOffset_)
```

Границы Ctags · строки 88532–88536

```
88534 Записывает в dataOffset значение dataOffset_
88535 Возвращает *this
```

<a id="sym-1966311"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::setDataOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88538 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapTriangleEXT && VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::setDataOffset(uint32_t dataOffset_)
```

Границы Ctags · строки 88538–88542

```
88540 Записывает в dataOffset значение dataOffset_
88541 Возвращает std::move( *this )
```

<a id="sym-1966312"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::setSubdivisionLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88544 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapTriangleEXT & VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::setSubdivisionLevel(uint16_t subdivisionLevel_)
```

Границы Ctags · строки 88544–88548

```
88546 Записывает в subdivisionLevel значение subdivisionLevel_
88547 Возвращает *this
```

<a id="sym-1966313"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::setSubdivisionLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88550 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapTriangleEXT && VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::setSubdivisionLevel(uint16_t subdivisionLevel_)
```

Границы Ctags · строки 88550–88554

```
88552 Записывает в subdivisionLevel значение subdivisionLevel_
88553 Возвращает std::move( *this )
```

<a id="sym-1966314"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88556 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapTriangleEXT & VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::setFormat(uint16_t format_)
```

Границы Ctags · строки 88556–88560

```
88558 Записывает в format значение format_
88559 Возвращает *this
```

<a id="sym-1966315"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::setFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88562 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapTriangleEXT && VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::setFormat(uint16_t format_)
```

Границы Ctags · строки 88562–88566

```
88564 Записывает в format значение format_
88565 Возвращает std::move( *this )
```

<a id="sym-1966316"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator VkMicromapTriangleEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88569 · function

```
VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator VkMicromapTriangleEXT const&() const
```

Границы Ctags · строки 88569–88572

```
88571 Возвращает *reinterpret_cast<const VkMicromapTriangleEXT *>( this )
```

<a id="sym-1966317"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator VkMicromapTriangleEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88574 · function

```
VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator VkMicromapTriangleEXT&()
```

Границы Ctags · строки 88574–88577

```
88576 Возвращает *reinterpret_cast<VkMicromapTriangleEXT *>( this )
```

<a id="sym-1966318"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator VkMicromapTriangleEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88579 · function

```
VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator VkMicromapTriangleEXT const*() const
```

Границы Ctags · строки 88579–88582

```
88581 Возвращает reinterpret_cast<const VkMicromapTriangleEXT *>( this )
```

<a id="sym-1966319"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator VkMicromapTriangleEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88584 · function

```
VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator VkMicromapTriangleEXT*()
```

Границы Ctags · строки 88584–88587

```
88586 Возвращает reinterpret_cast<VkMicromapTriangleEXT *>( this )
```

<a id="sym-1966320"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88590 · function

```
std::tuple<uint32_t const &,uint16_t const &,uint16_t const &> VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::reflect() const
```

Возвращает результат std::tie с аргументами  dataOffset, subdivisionLevel, format . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 88590–88593

```
88592 Возвращает std::tie( dataOffset, subdivisionLevel, format )
```

<a id="sym-1966321"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88597 · prototype

```
auto VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator <=>(MicromapTriangleEXT const &) const
```

Явное объявление · строки 88597–88597

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966322"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88599 · function

```
bool VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator ==(MicromapTriangleEXT const & rhs) const
```

AST · строки 88599–88606

```
88601 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
88602   Возвращает this->reflect() == rhs.reflect()
88603   Ветка препроцессора — # else
88604     Возвращает ( dataOffset == rhs.dataOffset ) && ( subdivisionLevel == rhs.subdivisionLevel ) && ( format == rhs.format )
```

<a id="sym-1966323"></a>

## VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88608 · function

```
bool VULKAN_HPP_NAMESPACE::MicromapTriangleEXT::operator !=(MicromapTriangleEXT const & rhs) const
```

AST · строки 88608–88611

```
88610 Возвращает !operator==( rhs )
```

<a id="sym-1966324"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::MicromapVersionInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88637 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::MicromapVersionInfoEXT(const uint8_t * pVersionData_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 88637–88641

```
88640 Пустое тело функции.
```

<a id="sym-1966325"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::MicromapVersionInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88643 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::MicromapVersionInfoEXT(MicromapVersionInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966326"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::MicromapVersionInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88645 · function

```
VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::MicromapVersionInfoEXT(VkMicromapVersionInfoEXT const & rhs)
```

AST · строки 88645–88648

```
88646 Инициализирует — : MicromapVersionInfoEXT( *reinterpret_cast<MicromapVersionInfoEXT const *>( &rhs ) )
88647 Пустое тело функции.
```

<a id="sym-1966327"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88650 · prototype

```
MicromapVersionInfoEXT & VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator =(MicromapVersionInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966328"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88653 · function

```
MicromapVersionInfoEXT & VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator =(VkMicromapVersionInfoEXT const & rhs)
```

Границы Ctags · строки 88653–88657

```
88655 Записывает в *this значение *reinterpret_cast<MicromapVersionInfoEXT const *>( &rhs )
88656 Возвращает *this
```

<a id="sym-1966329"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88660 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapVersionInfoEXT & VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 88660–88664

```
88662 Записывает в pNext значение pNext_
88663 Возвращает *this
```

<a id="sym-1966330"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88666 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapVersionInfoEXT && VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 88666–88670

```
88668 Записывает в pNext значение pNext_
88669 Возвращает std::move( *this )
```

<a id="sym-1966331"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::setPVersionData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88672 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapVersionInfoEXT & VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::setPVersionData(const uint8_t * pVersionData_)
```

Границы Ctags · строки 88672–88676

```
88674 Записывает в pVersionData значение pVersionData_
88675 Возвращает *this
```

<a id="sym-1966332"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::setPVersionData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88678 · function

```
VULKAN_HPP_CONSTEXPR_14 MicromapVersionInfoEXT && VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::setPVersionData(const uint8_t * pVersionData_)
```

Границы Ctags · строки 88678–88682

```
88680 Записывает в pVersionData значение pVersionData_
88681 Возвращает std::move( *this )
```

<a id="sym-1966333"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator VkMicromapVersionInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88685 · function

```
VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator VkMicromapVersionInfoEXT const&() const
```

Границы Ctags · строки 88685–88688

```
88687 Возвращает *reinterpret_cast<const VkMicromapVersionInfoEXT *>( this )
```

<a id="sym-1966334"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator VkMicromapVersionInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88690 · function

```
VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator VkMicromapVersionInfoEXT&()
```

Границы Ctags · строки 88690–88693

```
88692 Возвращает *reinterpret_cast<VkMicromapVersionInfoEXT *>( this )
```

<a id="sym-1966335"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator VkMicromapVersionInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88695 · function

```
VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator VkMicromapVersionInfoEXT const*() const
```

Границы Ctags · строки 88695–88698

```
88697 Возвращает reinterpret_cast<const VkMicromapVersionInfoEXT *>( this )
```

<a id="sym-1966336"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator VkMicromapVersionInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88700 · function

```
VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator VkMicromapVersionInfoEXT*()
```

Границы Ctags · строки 88700–88703

```
88702 Возвращает reinterpret_cast<VkMicromapVersionInfoEXT *>( this )
```

<a id="sym-1966337"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88706 · function

```
std::tuple<StructureType const &,const void * const &,const uint8_t * const &> VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pVersionData . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 88706–88709

```
88708 Возвращает std::tie( sType, pNext, pVersionData )
```

<a id="sym-1966338"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88713 · prototype

```
auto VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator <=>(MicromapVersionInfoEXT const &) const
```

Явное объявление · строки 88713–88713

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966339"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88715 · function

```
bool VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator ==(MicromapVersionInfoEXT const & rhs) const
```

AST · строки 88715–88722

```
88717 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
88718   Возвращает this->reflect() == rhs.reflect()
88719   Ветка препроцессора — # else
88720     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pVersionData == rhs.pVersionData )
```

<a id="sym-1966340"></a>

## VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88724 · function

```
bool VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT::operator !=(MicromapVersionInfoEXT const & rhs) const
```

AST · строки 88724–88727

```
88726 Возвращает !operator==( rhs )
```

<a id="sym-1966341"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::MultiDrawIndexedInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88756 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::MultiDrawIndexedInfoEXT(uint32_t firstIndex_={},uint32_t indexCount_={},int32_t vertexOffset_={} )
```

Границы Ctags · строки 88756–88761

```
88760 Пустое тело функции.
```

<a id="sym-1966342"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::MultiDrawIndexedInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88763 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::MultiDrawIndexedInfoEXT(MultiDrawIndexedInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966343"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::MultiDrawIndexedInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88765 · function

```
VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::MultiDrawIndexedInfoEXT(VkMultiDrawIndexedInfoEXT const & rhs)
```

AST · строки 88765–88768

```
88766 Инициализирует — : MultiDrawIndexedInfoEXT( *reinterpret_cast<MultiDrawIndexedInfoEXT const *>( &rhs ) )
88767 Пустое тело функции.
```

<a id="sym-1966344"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88770 · prototype

```
MultiDrawIndexedInfoEXT & VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator =(MultiDrawIndexedInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966345"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88773 · function

```
MultiDrawIndexedInfoEXT & VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator =(VkMultiDrawIndexedInfoEXT const & rhs)
```

Границы Ctags · строки 88773–88777

```
88775 Записывает в *this значение *reinterpret_cast<MultiDrawIndexedInfoEXT const *>( &rhs )
88776 Возвращает *this
```

<a id="sym-1966346"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::setFirstIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88780 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiDrawIndexedInfoEXT & VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::setFirstIndex(uint32_t firstIndex_)
```

Границы Ctags · строки 88780–88784

```
88782 Записывает в firstIndex значение firstIndex_
88783 Возвращает *this
```

<a id="sym-1966347"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::setFirstIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88786 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiDrawIndexedInfoEXT && VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::setFirstIndex(uint32_t firstIndex_)
```

Границы Ctags · строки 88786–88790

```
88788 Записывает в firstIndex значение firstIndex_
88789 Возвращает std::move( *this )
```

<a id="sym-1966348"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::setIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88792 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiDrawIndexedInfoEXT & VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::setIndexCount(uint32_t indexCount_)
```

Границы Ctags · строки 88792–88796

```
88794 Записывает в indexCount значение indexCount_
88795 Возвращает *this
```

<a id="sym-1966349"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::setIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88798 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiDrawIndexedInfoEXT && VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::setIndexCount(uint32_t indexCount_)
```

Границы Ctags · строки 88798–88802

```
88800 Записывает в indexCount значение indexCount_
88801 Возвращает std::move( *this )
```

<a id="sym-1966350"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::setVertexOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88804 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiDrawIndexedInfoEXT & VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::setVertexOffset(int32_t vertexOffset_)
```

Границы Ctags · строки 88804–88808

```
88806 Записывает в vertexOffset значение vertexOffset_
88807 Возвращает *this
```

<a id="sym-1966351"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::setVertexOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88810 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiDrawIndexedInfoEXT && VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::setVertexOffset(int32_t vertexOffset_)
```

Границы Ctags · строки 88810–88814

```
88812 Записывает в vertexOffset значение vertexOffset_
88813 Возвращает std::move( *this )
```

<a id="sym-1966352"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator VkMultiDrawIndexedInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88817 · function

```
VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator VkMultiDrawIndexedInfoEXT const&() const
```

Границы Ctags · строки 88817–88820

```
88819 Возвращает *reinterpret_cast<const VkMultiDrawIndexedInfoEXT *>( this )
```

<a id="sym-1966353"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator VkMultiDrawIndexedInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88822 · function

```
VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator VkMultiDrawIndexedInfoEXT&()
```

Границы Ctags · строки 88822–88825

```
88824 Возвращает *reinterpret_cast<VkMultiDrawIndexedInfoEXT *>( this )
```

<a id="sym-1966354"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator VkMultiDrawIndexedInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88827 · function

```
VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator VkMultiDrawIndexedInfoEXT const*() const
```

Границы Ctags · строки 88827–88830

```
88829 Возвращает reinterpret_cast<const VkMultiDrawIndexedInfoEXT *>( this )
```

<a id="sym-1966355"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator VkMultiDrawIndexedInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88832 · function

```
VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator VkMultiDrawIndexedInfoEXT*()
```

Границы Ctags · строки 88832–88835

```
88834 Возвращает reinterpret_cast<VkMultiDrawIndexedInfoEXT *>( this )
```

<a id="sym-1966356"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88838 · function

```
std::tuple<uint32_t const &,uint32_t const &,int32_t const &> VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  firstIndex, indexCount, vertexOffset . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 88838–88841

```
88840 Возвращает std::tie( firstIndex, indexCount, vertexOffset )
```

<a id="sym-1966357"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88845 · prototype

```
auto VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator <=>(MultiDrawIndexedInfoEXT const &) const
```

Явное объявление · строки 88845–88845

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966358"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88847 · function

```
bool VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator ==(MultiDrawIndexedInfoEXT const & rhs) const
```

AST · строки 88847–88854

```
88849 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
88850   Возвращает this->reflect() == rhs.reflect()
88851   Ветка препроцессора — # else
88852     Возвращает ( firstIndex == rhs.firstIndex ) && ( indexCount == rhs.indexCount ) && ( vertexOffset == rhs.vertexOffset )
```

<a id="sym-1966359"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88856 · function

```
bool VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT::operator !=(MultiDrawIndexedInfoEXT const & rhs) const
```

AST · строки 88856–88859

```
88858 Возвращает !operator==( rhs )
```

<a id="sym-1966360"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::MultiDrawInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88882 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::MultiDrawInfoEXT(uint32_t firstVertex_={},uint32_t vertexCount_={} )
```

Границы Ctags · строки 88882–88886

```
88885 Пустое тело функции.
```

<a id="sym-1966361"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::MultiDrawInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88888 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::MultiDrawInfoEXT(MultiDrawInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966362"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::MultiDrawInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88890 · function

```
VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::MultiDrawInfoEXT(VkMultiDrawInfoEXT const & rhs)
```

AST · строки 88890–88890

```
88890 Инициализирует — : MultiDrawInfoEXT( *reinterpret_cast<MultiDrawInfoEXT const *>( &rhs ) )
88890 Пустое тело функции.
```

<a id="sym-1966363"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88892 · prototype

```
MultiDrawInfoEXT & VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator =(MultiDrawInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966364"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88895 · function

```
MultiDrawInfoEXT & VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator =(VkMultiDrawInfoEXT const & rhs)
```

Границы Ctags · строки 88895–88899

```
88897 Записывает в *this значение *reinterpret_cast<MultiDrawInfoEXT const *>( &rhs )
88898 Возвращает *this
```

<a id="sym-1966365"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::setFirstVertex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88902 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiDrawInfoEXT & VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::setFirstVertex(uint32_t firstVertex_)
```

Границы Ctags · строки 88902–88906

```
88904 Записывает в firstVertex значение firstVertex_
88905 Возвращает *this
```

<a id="sym-1966366"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::setFirstVertex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88908 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiDrawInfoEXT && VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::setFirstVertex(uint32_t firstVertex_)
```

Границы Ctags · строки 88908–88912

```
88910 Записывает в firstVertex значение firstVertex_
88911 Возвращает std::move( *this )
```

<a id="sym-1966367"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::setVertexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88914 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiDrawInfoEXT & VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::setVertexCount(uint32_t vertexCount_)
```

Границы Ctags · строки 88914–88918

```
88916 Записывает в vertexCount значение vertexCount_
88917 Возвращает *this
```

<a id="sym-1966368"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::setVertexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88920 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiDrawInfoEXT && VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::setVertexCount(uint32_t vertexCount_)
```

Границы Ctags · строки 88920–88924

```
88922 Записывает в vertexCount значение vertexCount_
88923 Возвращает std::move( *this )
```

<a id="sym-1966369"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator VkMultiDrawInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88927 · function

```
VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator VkMultiDrawInfoEXT const&() const
```

Границы Ctags · строки 88927–88930

```
88929 Возвращает *reinterpret_cast<const VkMultiDrawInfoEXT *>( this )
```

<a id="sym-1966370"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator VkMultiDrawInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88932 · function

```
VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator VkMultiDrawInfoEXT&()
```

Границы Ctags · строки 88932–88935

```
88934 Возвращает *reinterpret_cast<VkMultiDrawInfoEXT *>( this )
```

<a id="sym-1966371"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator VkMultiDrawInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88937 · function

```
VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator VkMultiDrawInfoEXT const*() const
```

Границы Ctags · строки 88937–88940

```
88939 Возвращает reinterpret_cast<const VkMultiDrawInfoEXT *>( this )
```

<a id="sym-1966372"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator VkMultiDrawInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88942 · function

```
VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator VkMultiDrawInfoEXT*()
```

Границы Ctags · строки 88942–88945

```
88944 Возвращает reinterpret_cast<VkMultiDrawInfoEXT *>( this )
```

<a id="sym-1966373"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88948 · function

```
std::tuple<uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  firstVertex, vertexCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 88948–88951

```
88950 Возвращает std::tie( firstVertex, vertexCount )
```

<a id="sym-1966374"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88955 · prototype

```
auto VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator <=>(MultiDrawInfoEXT const &) const
```

Явное объявление · строки 88955–88955

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966375"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88957 · function

```
bool VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator ==(MultiDrawInfoEXT const & rhs) const
```

AST · строки 88957–88964

```
88959 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
88960   Возвращает this->reflect() == rhs.reflect()
88961   Ветка препроцессора — # else
88962     Возвращает ( firstVertex == rhs.firstVertex ) && ( vertexCount == rhs.vertexCount )
```

<a id="sym-1966376"></a>

## VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88966 · function

```
bool VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT::operator !=(MultiDrawInfoEXT const & rhs) const
```

AST · строки 88966–88969

```
88968 Возвращает !operator==( rhs )
```

<a id="sym-1966377"></a>

## VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::MultisamplePropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 88994 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::MultisamplePropertiesEXT(Extent2D maxSampleLocationGridSize_={},void * pNext_=nullptr)
```

Границы Ctags · строки 88994–88998

```
88997 Пустое тело функции.
```

<a id="sym-1966378"></a>

## VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::MultisamplePropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89000 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::MultisamplePropertiesEXT(MultisamplePropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966379"></a>

## VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::MultisamplePropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89002 · function

```
VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::MultisamplePropertiesEXT(VkMultisamplePropertiesEXT const & rhs)
```

AST · строки 89002–89005

```
89003 Инициализирует — : MultisamplePropertiesEXT( *reinterpret_cast<MultisamplePropertiesEXT const *>( &rhs ) )
89004 Пустое тело функции.
```

<a id="sym-1966380"></a>

## VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89007 · prototype

```
MultisamplePropertiesEXT & VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator =(MultisamplePropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966381"></a>

## VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89010 · function

```
MultisamplePropertiesEXT & VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator =(VkMultisamplePropertiesEXT const & rhs)
```

Границы Ctags · строки 89010–89014

```
89012 Записывает в *this значение *reinterpret_cast<MultisamplePropertiesEXT const *>( &rhs )
89013 Возвращает *this
```

<a id="sym-1966382"></a>

## VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator VkMultisamplePropertiesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89016 · function

```
VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator VkMultisamplePropertiesEXT const&() const
```

Границы Ctags · строки 89016–89019

```
89018 Возвращает *reinterpret_cast<const VkMultisamplePropertiesEXT *>( this )
```

<a id="sym-1966383"></a>

## VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator VkMultisamplePropertiesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89021 · function

```
VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator VkMultisamplePropertiesEXT&()
```

Границы Ctags · строки 89021–89024

```
89023 Возвращает *reinterpret_cast<VkMultisamplePropertiesEXT *>( this )
```

<a id="sym-1966384"></a>

## VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator VkMultisamplePropertiesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89026 · function

```
VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator VkMultisamplePropertiesEXT const*() const
```

Границы Ctags · строки 89026–89029

```
89028 Возвращает reinterpret_cast<const VkMultisamplePropertiesEXT *>( this )
```

<a id="sym-1966385"></a>

## VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator VkMultisamplePropertiesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89031 · function

```
VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator VkMultisamplePropertiesEXT*()
```

Границы Ctags · строки 89031–89034

```
89033 Возвращает reinterpret_cast<VkMultisamplePropertiesEXT *>( this )
```

<a id="sym-1966386"></a>

## VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89037 · function

```
std::tuple<StructureType const &,void * const &,Extent2D const &> VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxSampleLocationGridSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 89037–89040

```
89039 Возвращает std::tie( sType, pNext, maxSampleLocationGridSize )
```

<a id="sym-1966387"></a>

## VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89044 · prototype

```
auto VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator <=>(MultisamplePropertiesEXT const &) const
```

Явное объявление · строки 89044–89044

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966388"></a>

## VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89046 · function

```
bool VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator ==(MultisamplePropertiesEXT const & rhs) const
```

AST · строки 89046–89053

```
89048 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
89049   Возвращает this->reflect() == rhs.reflect()
89050   Ветка препроцессора — # else
89051     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( maxSampleLocationGridSize == rhs.maxSampleLocationGridSize )
```

<a id="sym-1966389"></a>

## VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89055 · function

```
bool VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT::operator !=(MultisamplePropertiesEXT const & rhs) const
```

AST · строки 89055–89058

```
89057 Возвращает !operator==( rhs )
```

<a id="sym-1966390"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::MultisampledRenderToSingleSampledInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89091 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::MultisampledRenderToSingleSampledInfoEXT(Bool32 multisampledRenderToSingleSampledEnable_={},SampleCountFlagBits rasterizationSamples_=SampleCountFlagBits::e1,const void * pNext_=nullptr)
```

Границы Ctags · строки 89091–89098

```
89097 Пустое тело функции.
```

<a id="sym-1966391"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::MultisampledRenderToSingleSampledInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89100 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::MultisampledRenderToSingleSampledInfoEXT(MultisampledRenderToSingleSampledInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966392"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::MultisampledRenderToSingleSampledInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89102 · function

```
VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::MultisampledRenderToSingleSampledInfoEXT(VkMultisampledRenderToSingleSampledInfoEXT const & rhs)
```

AST · строки 89102–89105

```
89103 Инициализирует — : MultisampledRenderToSingleSampledInfoEXT( *reinterpret_cast<MultisampledRenderToSingleSampledInfoEXT const *>( &rhs ) )
89104 Пустое тело функции.
```

<a id="sym-1966393"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89107 · prototype

```
MultisampledRenderToSingleSampledInfoEXT & VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator =(MultisampledRenderToSingleSampledInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966394"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89110 · function

```
MultisampledRenderToSingleSampledInfoEXT & VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator =(VkMultisampledRenderToSingleSampledInfoEXT const & rhs)
```

Границы Ctags · строки 89110–89114

```
89112 Записывает в *this значение *reinterpret_cast<MultisampledRenderToSingleSampledInfoEXT const *>( &rhs )
89113 Возвращает *this
```

<a id="sym-1966395"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89117 · function

```
VULKAN_HPP_CONSTEXPR_14 MultisampledRenderToSingleSampledInfoEXT & VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 89117–89121

```
89119 Записывает в pNext значение pNext_
89120 Возвращает *this
```

<a id="sym-1966396"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89123 · function

```
VULKAN_HPP_CONSTEXPR_14 MultisampledRenderToSingleSampledInfoEXT && VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 89123–89127

```
89125 Записывает в pNext значение pNext_
89126 Возвращает std::move( *this )
```

<a id="sym-1966397"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::setMultisampledRenderToSingleSampledEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89130 · function

```
VULKAN_HPP_CONSTEXPR_14 MultisampledRenderToSingleSampledInfoEXT & VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::setMultisampledRenderToSingleSampledEnable(Bool32 multisampledRenderToSingleSampledEnable_)
```

AST · строки 89130–89135

```
89133 Записывает в multisampledRenderToSingleSampledEnable значение multisampledRenderToSingleSampledEnable_
89134 Возвращает *this
```

<a id="sym-1966398"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::setMultisampledRenderToSingleSampledEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89138 · function

```
VULKAN_HPP_CONSTEXPR_14 MultisampledRenderToSingleSampledInfoEXT && VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::setMultisampledRenderToSingleSampledEnable(Bool32 multisampledRenderToSingleSampledEnable_)
```

AST · строки 89138–89143

```
89141 Записывает в multisampledRenderToSingleSampledEnable значение multisampledRenderToSingleSampledEnable_
89142 Возвращает std::move( *this )
```

<a id="sym-1966399"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::setRasterizationSamples

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89145 · function

```
VULKAN_HPP_CONSTEXPR_14 MultisampledRenderToSingleSampledInfoEXT & VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::setRasterizationSamples(SampleCountFlagBits rasterizationSamples_)
```

Границы Ctags · строки 89145–89150

```
89148 Записывает в rasterizationSamples значение rasterizationSamples_
89149 Возвращает *this
```

<a id="sym-1966400"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::setRasterizationSamples

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89152 · function

```
VULKAN_HPP_CONSTEXPR_14 MultisampledRenderToSingleSampledInfoEXT && VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::setRasterizationSamples(SampleCountFlagBits rasterizationSamples_)
```

Границы Ctags · строки 89152–89157

```
89155 Записывает в rasterizationSamples значение rasterizationSamples_
89156 Возвращает std::move( *this )
```

<a id="sym-1966401"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator VkMultisampledRenderToSingleSampledInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89160 · function

```
VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator VkMultisampledRenderToSingleSampledInfoEXT const&() const
```

Границы Ctags · строки 89160–89163

```
89162 Возвращает *reinterpret_cast<const VkMultisampledRenderToSingleSampledInfoEXT *>( this )
```

<a id="sym-1966402"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator VkMultisampledRenderToSingleSampledInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89165 · function

```
VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator VkMultisampledRenderToSingleSampledInfoEXT&()
```

Границы Ctags · строки 89165–89168

```
89167 Возвращает *reinterpret_cast<VkMultisampledRenderToSingleSampledInfoEXT *>( this )
```

<a id="sym-1966403"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator VkMultisampledRenderToSingleSampledInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89170 · function

```
VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator VkMultisampledRenderToSingleSampledInfoEXT const*() const
```

Границы Ctags · строки 89170–89173

```
89172 Возвращает reinterpret_cast<const VkMultisampledRenderToSingleSampledInfoEXT *>( this )
```

<a id="sym-1966404"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator VkMultisampledRenderToSingleSampledInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89175 · function

```
VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator VkMultisampledRenderToSingleSampledInfoEXT*()
```

Границы Ctags · строки 89175–89178

```
89177 Возвращает reinterpret_cast<VkMultisampledRenderToSingleSampledInfoEXT *>( this )
```

<a id="sym-1966405"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89181 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &,SampleCountFlagBits const &> VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, multisampledRenderToSingleSampledEnable, rasterizationSamples . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 89181–89184

```
89183 Возвращает std::tie( sType, pNext, multisampledRenderToSingleSampledEnable, rasterizationSamples )
```

<a id="sym-1966406"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89188 · prototype

```
auto VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator <=>(MultisampledRenderToSingleSampledInfoEXT const &) const
```

Явное объявление · строки 89188–89188

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966407"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89190 · function

```
bool VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator ==(MultisampledRenderToSingleSampledInfoEXT const & rhs) const
```

AST · строки 89190–89198

```
89192 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
89193   Возвращает this->reflect() == rhs.reflect()
89194   Ветка препроцессора — # else
89195     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( multisampledRenderToSingleSampledEnable == rhs.multisampledRenderToSingleSampledEnable ) && ( rasterizationSamples == rhs.rasterizationSamples )
```

<a id="sym-1966408"></a>

## VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89200 · function

```
bool VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT::operator !=(MultisampledRenderToSingleSampledInfoEXT const & rhs) const
```

AST · строки 89200–89203

```
89202 Возвращает !operator==( rhs )
```

<a id="sym-1966409"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::MultiviewPerViewAttributesInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89237 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::MultiviewPerViewAttributesInfoNVX(Bool32 perViewAttributes_={},Bool32 perViewAttributesPositionXOnly_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 89237–89244

```
89243 Пустое тело функции.
```

<a id="sym-1966410"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::MultiviewPerViewAttributesInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89246 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::MultiviewPerViewAttributesInfoNVX(MultiviewPerViewAttributesInfoNVX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966411"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::MultiviewPerViewAttributesInfoNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89248 · function

```
VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::MultiviewPerViewAttributesInfoNVX(VkMultiviewPerViewAttributesInfoNVX const & rhs)
```

AST · строки 89248–89251

```
89249 Инициализирует — : MultiviewPerViewAttributesInfoNVX( *reinterpret_cast<MultiviewPerViewAttributesInfoNVX const *>( &rhs ) )
89250 Пустое тело функции.
```

<a id="sym-1966412"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89253 · prototype

```
MultiviewPerViewAttributesInfoNVX & VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator =(MultiviewPerViewAttributesInfoNVX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966413"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89256 · function

```
MultiviewPerViewAttributesInfoNVX & VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator =(VkMultiviewPerViewAttributesInfoNVX const & rhs)
```

Границы Ctags · строки 89256–89260

```
89258 Записывает в *this значение *reinterpret_cast<MultiviewPerViewAttributesInfoNVX const *>( &rhs )
89259 Возвращает *this
```

<a id="sym-1966414"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89263 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiviewPerViewAttributesInfoNVX & VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::setPNext(const void * pNext_)
```

Границы Ctags · строки 89263–89267

```
89265 Записывает в pNext значение pNext_
89266 Возвращает *this
```

<a id="sym-1966415"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89269 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiviewPerViewAttributesInfoNVX && VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::setPNext(const void * pNext_)
```

Границы Ctags · строки 89269–89273

```
89271 Записывает в pNext значение pNext_
89272 Возвращает std::move( *this )
```

<a id="sym-1966416"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::setPerViewAttributes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89275 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiviewPerViewAttributesInfoNVX & VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::setPerViewAttributes(Bool32 perViewAttributes_)
```

Границы Ctags · строки 89275–89279

```
89277 Записывает в perViewAttributes значение perViewAttributes_
89278 Возвращает *this
```

<a id="sym-1966417"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::setPerViewAttributes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89281 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiviewPerViewAttributesInfoNVX && VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::setPerViewAttributes(Bool32 perViewAttributes_)
```

Границы Ctags · строки 89281–89285

```
89283 Записывает в perViewAttributes значение perViewAttributes_
89284 Возвращает std::move( *this )
```

<a id="sym-1966418"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::setPerViewAttributesPositionXOnly

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89287 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiviewPerViewAttributesInfoNVX & VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::setPerViewAttributesPositionXOnly(Bool32 perViewAttributesPositionXOnly_)
```

Границы Ctags · строки 89287–89292

```
89290 Записывает в perViewAttributesPositionXOnly значение perViewAttributesPositionXOnly_
89291 Возвращает *this
```

<a id="sym-1966419"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::setPerViewAttributesPositionXOnly

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89294 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiviewPerViewAttributesInfoNVX && VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::setPerViewAttributesPositionXOnly(Bool32 perViewAttributesPositionXOnly_)
```

Границы Ctags · строки 89294–89299

```
89297 Записывает в perViewAttributesPositionXOnly значение perViewAttributesPositionXOnly_
89298 Возвращает std::move( *this )
```

<a id="sym-1966420"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator VkMultiviewPerViewAttributesInfoNVX const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89302 · function

```
VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator VkMultiviewPerViewAttributesInfoNVX const&() const
```

Границы Ctags · строки 89302–89305

```
89304 Возвращает *reinterpret_cast<const VkMultiviewPerViewAttributesInfoNVX *>( this )
```

<a id="sym-1966421"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator VkMultiviewPerViewAttributesInfoNVX&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89307 · function

```
VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator VkMultiviewPerViewAttributesInfoNVX&()
```

Границы Ctags · строки 89307–89310

```
89309 Возвращает *reinterpret_cast<VkMultiviewPerViewAttributesInfoNVX *>( this )
```

<a id="sym-1966422"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator VkMultiviewPerViewAttributesInfoNVX const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89312 · function

```
VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator VkMultiviewPerViewAttributesInfoNVX const*() const
```

Границы Ctags · строки 89312–89315

```
89314 Возвращает reinterpret_cast<const VkMultiviewPerViewAttributesInfoNVX *>( this )
```

<a id="sym-1966423"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator VkMultiviewPerViewAttributesInfoNVX*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89317 · function

```
VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator VkMultiviewPerViewAttributesInfoNVX*()
```

Границы Ctags · строки 89317–89320

```
89319 Возвращает reinterpret_cast<VkMultiviewPerViewAttributesInfoNVX *>( this )
```

<a id="sym-1966424"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89323 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, perViewAttributes, perViewAttributesPositionXOnly . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 89323–89326

```
89325 Возвращает std::tie( sType, pNext, perViewAttributes, perViewAttributesPositionXOnly )
```

<a id="sym-1966425"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89330 · prototype

```
auto VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator <=>(MultiviewPerViewAttributesInfoNVX const &) const
```

Явное объявление · строки 89330–89330

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966426"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89332 · function

```
bool VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator ==(MultiviewPerViewAttributesInfoNVX const & rhs) const
```

AST · строки 89332–89340

```
89334 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
89335   Возвращает this->reflect() == rhs.reflect()
89336   Ветка препроцессора — # else
89337     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( perViewAttributes == rhs.perViewAttributes ) && ( perViewAttributesPositionXOnly == rhs.perViewAttributesPositionXOnly )
```

<a id="sym-1966427"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89342 · function

```
bool VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX::operator !=(MultiviewPerViewAttributesInfoNVX const & rhs) const
```

AST · строки 89342–89345

```
89344 Возвращает !operator==( rhs )
```

<a id="sym-1966428"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89379 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM(uint32_t perViewRenderAreaCount_={},const Rect2D * pPerViewRenderAreas_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 89379–89386

```
89385 Пустое тело функции.
```

<a id="sym-1966429"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89389 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM(MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966430"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89391 · function

```
VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM(VkMultiviewPerViewRenderAreasRenderPassBeginInfoQCOM const & rhs)
```

AST · строки 89391–89394

```
89392 Инициализирует — : MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM( *reinterpret_cast<MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM const *>( &rhs ) )
89393 Пустое тело функции.
```

<a id="sym-1966431"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89397 · function

```
VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM(ArrayProxyNoTemporaries<const Rect2D> const & perViewRenderAreas_,const void * pNext_=nullptr)
```

AST · строки 89397–89400

```
89398 Инициализирует — : pNext( pNext_ ), perViewRenderAreaCount( static_cast<uint32_t>( perViewRenderAreas_.size() ) ), pPerViewRenderAreas( perViewRenderAreas_.data() )
89399 Пустое тело функции.
```

<a id="sym-1966432"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89404 · prototype

```
MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM & VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator =(MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966433"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89407 · function

```
MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM & VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator =(VkMultiviewPerViewRenderAreasRenderPassBeginInfoQCOM const & rhs)
```

Границы Ctags · строки 89407–89411

```
89409 Записывает в *this значение *reinterpret_cast<MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM const *>( &rhs )
89410 Возвращает *this
```

<a id="sym-1966434"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89414 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM & VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 89414–89418

```
89416 Записывает в pNext значение pNext_
89417 Возвращает *this
```

<a id="sym-1966435"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89420 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM && VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 89420–89424

```
89422 Записывает в pNext значение pNext_
89423 Возвращает std::move( *this )
```

<a id="sym-1966436"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::setPerViewRenderAreaCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89426 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM & VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::setPerViewRenderAreaCount(uint32_t perViewRenderAreaCount_)
```

Границы Ctags · строки 89426–89431

```
89429 Записывает в perViewRenderAreaCount значение perViewRenderAreaCount_
89430 Возвращает *this
```

<a id="sym-1966437"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::setPerViewRenderAreaCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89433 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM && VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::setPerViewRenderAreaCount(uint32_t perViewRenderAreaCount_)
```

Границы Ctags · строки 89433–89438

```
89436 Записывает в perViewRenderAreaCount значение perViewRenderAreaCount_
89437 Возвращает std::move( *this )
```

<a id="sym-1966438"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::setPPerViewRenderAreas

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89440 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM & VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::setPPerViewRenderAreas(const Rect2D * pPerViewRenderAreas_)
```

Границы Ctags · строки 89440–89445

```
89443 Записывает в pPerViewRenderAreas значение pPerViewRenderAreas_
89444 Возвращает *this
```

<a id="sym-1966439"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::setPPerViewRenderAreas

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89447 · function

```
VULKAN_HPP_CONSTEXPR_14 MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM && VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::setPPerViewRenderAreas(const Rect2D * pPerViewRenderAreas_)
```

Границы Ctags · строки 89447–89452

```
89450 Записывает в pPerViewRenderAreas значение pPerViewRenderAreas_
89451 Возвращает std::move( *this )
```

<a id="sym-1966440"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::setPerViewRenderAreas

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89456 · function

```
MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM & VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::setPerViewRenderAreas(ArrayProxyNoTemporaries<const Rect2D> const & perViewRenderAreas_)
```

AST · строки 89456–89461

```
89458 Записывает в perViewRenderAreaCount значение static_cast<uint32_t>( perViewRenderAreas_.size() )
89459 Записывает в pPerViewRenderAreas значение perViewRenderAreas_.data()
89460 Возвращает *this
```

<a id="sym-1966441"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator VkMultiviewPerViewRenderAreasRenderPassBeginInfoQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89465 · function

```
VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator VkMultiviewPerViewRenderAreasRenderPassBeginInfoQCOM const&() const
```

Границы Ctags · строки 89465–89468

```
89467 Возвращает *reinterpret_cast<const VkMultiviewPerViewRenderAreasRenderPassBeginInfoQCOM *>( this )
```

<a id="sym-1966442"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator VkMultiviewPerViewRenderAreasRenderPassBeginInfoQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89470 · function

```
VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator VkMultiviewPerViewRenderAreasRenderPassBeginInfoQCOM&()
```

Границы Ctags · строки 89470–89473

```
89472 Возвращает *reinterpret_cast<VkMultiviewPerViewRenderAreasRenderPassBeginInfoQCOM *>( this )
```

<a id="sym-1966443"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator VkMultiviewPerViewRenderAreasRenderPassBeginInfoQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89475 · function

```
VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator VkMultiviewPerViewRenderAreasRenderPassBeginInfoQCOM const*() const
```

Границы Ctags · строки 89475–89478

```
89477 Возвращает reinterpret_cast<const VkMultiviewPerViewRenderAreasRenderPassBeginInfoQCOM *>( this )
```

<a id="sym-1966444"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator VkMultiviewPerViewRenderAreasRenderPassBeginInfoQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89480 · function

```
VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator VkMultiviewPerViewRenderAreasRenderPassBeginInfoQCOM*()
```

Границы Ctags · строки 89480–89483

```
89482 Возвращает reinterpret_cast<VkMultiviewPerViewRenderAreasRenderPassBeginInfoQCOM *>( this )
```

<a id="sym-1966445"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89486 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const Rect2D * const &> VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, perViewRenderAreaCount, pPerViewRenderAreas . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 89486–89489

```
89488 Возвращает std::tie( sType, pNext, perViewRenderAreaCount, pPerViewRenderAreas )
```

<a id="sym-1966446"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89493 · prototype

```
auto VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator <=>(MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM const &) const
```

Явное объявление · строки 89493–89493

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966447"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89495 · function

```
bool VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator ==(MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM const & rhs) const
```

AST · строки 89495–89503

```
89497 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
89498   Возвращает this->reflect() == rhs.reflect()
89499   Ветка препроцессора — # else
89500     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( perViewRenderAreaCount == rhs.perViewRenderAreaCount ) && ( pPerViewRenderAreas == rhs.pPerViewRenderAreas )
```

<a id="sym-1966448"></a>

## VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89505 · function

```
bool VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM::operator !=(MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM const & rhs) const
```

AST · строки 89505–89508

```
89507 Возвращает !operator==( rhs )
```

<a id="sym-1966449"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::MutableDescriptorTypeListEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89538 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::MutableDescriptorTypeListEXT(uint32_t descriptorTypeCount_={},const DescriptorType * pDescriptorTypes_={} )
```

Границы Ctags · строки 89538–89542

```
89541 Пустое тело функции.
```

<a id="sym-1966450"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::MutableDescriptorTypeListEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89544 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::MutableDescriptorTypeListEXT(MutableDescriptorTypeListEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966451"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::MutableDescriptorTypeListEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89546 · function

```
VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::MutableDescriptorTypeListEXT(VkMutableDescriptorTypeListEXT const & rhs)
```

AST · строки 89546–89549

```
89547 Инициализирует — : MutableDescriptorTypeListEXT( *reinterpret_cast<MutableDescriptorTypeListEXT const *>( &rhs ) )
89548 Пустое тело функции.
```

<a id="sym-1966452"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::MutableDescriptorTypeListEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89552 · function

```
VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::MutableDescriptorTypeListEXT(ArrayProxyNoTemporaries<const DescriptorType> const & descriptorTypes_)
```

AST · строки 89552–89555

```
89553 Инициализирует — : descriptorTypeCount( static_cast<uint32_t>( descriptorTypes_.size() ) ), pDescriptorTypes( descriptorTypes_.data() )
89554 Пустое тело функции.
```

<a id="sym-1966453"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89558 · prototype

```
MutableDescriptorTypeListEXT & VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator =(MutableDescriptorTypeListEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966454"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89561 · function

```
MutableDescriptorTypeListEXT & VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator =(VkMutableDescriptorTypeListEXT const & rhs)
```

Границы Ctags · строки 89561–89565

```
89563 Записывает в *this значение *reinterpret_cast<MutableDescriptorTypeListEXT const *>( &rhs )
89564 Возвращает *this
```

<a id="sym-1966455"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::setDescriptorTypeCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89568 · function

```
VULKAN_HPP_CONSTEXPR_14 MutableDescriptorTypeListEXT & VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::setDescriptorTypeCount(uint32_t descriptorTypeCount_)
```

Границы Ctags · строки 89568–89572

```
89570 Записывает в descriptorTypeCount значение descriptorTypeCount_
89571 Возвращает *this
```

<a id="sym-1966456"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::setDescriptorTypeCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89574 · function

```
VULKAN_HPP_CONSTEXPR_14 MutableDescriptorTypeListEXT && VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::setDescriptorTypeCount(uint32_t descriptorTypeCount_)
```

Границы Ctags · строки 89574–89578

```
89576 Записывает в descriptorTypeCount значение descriptorTypeCount_
89577 Возвращает std::move( *this )
```

<a id="sym-1966457"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::setPDescriptorTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89580 · function

```
VULKAN_HPP_CONSTEXPR_14 MutableDescriptorTypeListEXT & VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::setPDescriptorTypes(const DescriptorType * pDescriptorTypes_)
```

Границы Ctags · строки 89580–89584

```
89582 Записывает в pDescriptorTypes значение pDescriptorTypes_
89583 Возвращает *this
```

<a id="sym-1966458"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::setPDescriptorTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89586 · function

```
VULKAN_HPP_CONSTEXPR_14 MutableDescriptorTypeListEXT && VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::setPDescriptorTypes(const DescriptorType * pDescriptorTypes_)
```

Границы Ctags · строки 89586–89590

```
89588 Записывает в pDescriptorTypes значение pDescriptorTypes_
89589 Возвращает std::move( *this )
```

<a id="sym-1966459"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::setDescriptorTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89593 · function

```
MutableDescriptorTypeListEXT & VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::setDescriptorTypes(ArrayProxyNoTemporaries<const DescriptorType> const & descriptorTypes_)
```

Границы Ctags · строки 89593–89598

```
89595 Записывает в descriptorTypeCount значение static_cast<uint32_t>( descriptorTypes_.size() )
89596 Записывает в pDescriptorTypes значение descriptorTypes_.data()
89597 Возвращает *this
```

<a id="sym-1966460"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator VkMutableDescriptorTypeListEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89602 · function

```
VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator VkMutableDescriptorTypeListEXT const&() const
```

Границы Ctags · строки 89602–89605

```
89604 Возвращает *reinterpret_cast<const VkMutableDescriptorTypeListEXT *>( this )
```

<a id="sym-1966461"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator VkMutableDescriptorTypeListEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89607 · function

```
VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator VkMutableDescriptorTypeListEXT&()
```

Границы Ctags · строки 89607–89610

```
89609 Возвращает *reinterpret_cast<VkMutableDescriptorTypeListEXT *>( this )
```

<a id="sym-1966462"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator VkMutableDescriptorTypeListEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89612 · function

```
VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator VkMutableDescriptorTypeListEXT const*() const
```

Границы Ctags · строки 89612–89615

```
89614 Возвращает reinterpret_cast<const VkMutableDescriptorTypeListEXT *>( this )
```

<a id="sym-1966463"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator VkMutableDescriptorTypeListEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89617 · function

```
VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator VkMutableDescriptorTypeListEXT*()
```

Границы Ctags · строки 89617–89620

```
89619 Возвращает reinterpret_cast<VkMutableDescriptorTypeListEXT *>( this )
```

<a id="sym-1966464"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89623 · function

```
std::tuple<uint32_t const &,const DescriptorType * const &> VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::reflect() const
```

Возвращает результат std::tie с аргументами  descriptorTypeCount, pDescriptorTypes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 89623–89626

```
89625 Возвращает std::tie( descriptorTypeCount, pDescriptorTypes )
```

<a id="sym-1966465"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89630 · prototype

```
auto VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator <=>(MutableDescriptorTypeListEXT const &) const
```

Явное объявление · строки 89630–89630

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966466"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89632 · function

```
bool VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator ==(MutableDescriptorTypeListEXT const & rhs) const
```

AST · строки 89632–89639

```
89634 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
89635   Возвращает this->reflect() == rhs.reflect()
89636   Ветка препроцессора — # else
89637     Возвращает ( descriptorTypeCount == rhs.descriptorTypeCount ) && ( pDescriptorTypes == rhs.pDescriptorTypes )
```

<a id="sym-1966467"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89641 · function

```
bool VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT::operator !=(MutableDescriptorTypeListEXT const & rhs) const
```

AST · строки 89641–89644

```
89643 Возвращает !operator==( rhs )
```

<a id="sym-1966468"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::MutableDescriptorTypeCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89671 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::MutableDescriptorTypeCreateInfoEXT(uint32_t mutableDescriptorTypeListCount_={},const MutableDescriptorTypeListEXT * pMutableDescriptorTypeLists_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 89671–89678

```
89677 Пустое тело функции.
```

<a id="sym-1966469"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::MutableDescriptorTypeCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89680 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::MutableDescriptorTypeCreateInfoEXT(MutableDescriptorTypeCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966470"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::MutableDescriptorTypeCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89682 · function

```
VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::MutableDescriptorTypeCreateInfoEXT(VkMutableDescriptorTypeCreateInfoEXT const & rhs)
```

AST · строки 89682–89685

```
89683 Инициализирует — : MutableDescriptorTypeCreateInfoEXT( *reinterpret_cast<MutableDescriptorTypeCreateInfoEXT const *>( &rhs ) )
89684 Пустое тело функции.
```

<a id="sym-1966471"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::MutableDescriptorTypeCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89688 · function

```
VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::MutableDescriptorTypeCreateInfoEXT(ArrayProxyNoTemporaries<const MutableDescriptorTypeListEXT> const & mutableDescriptorTypeLists_,const void * pNext_=nullptr)
```

AST · строки 89688–89694

```
89690 Инициализирует — : pNext( pNext_ ) , mutableDescriptorTypeListCount( static_cast<uint32_t>( mutableDescriptorTypeLists_.size() ) ) , pMutableDescriptorTypeLists( mutableDescriptorTypeLists_.data() )
89693 Пустое тело функции.
```

<a id="sym-1966472"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89697 · prototype

```
MutableDescriptorTypeCreateInfoEXT & VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator =(MutableDescriptorTypeCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966473"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89700 · function

```
MutableDescriptorTypeCreateInfoEXT & VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator =(VkMutableDescriptorTypeCreateInfoEXT const & rhs)
```

Границы Ctags · строки 89700–89704

```
89702 Записывает в *this значение *reinterpret_cast<MutableDescriptorTypeCreateInfoEXT const *>( &rhs )
89703 Возвращает *this
```

<a id="sym-1966474"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89707 · function

```
VULKAN_HPP_CONSTEXPR_14 MutableDescriptorTypeCreateInfoEXT & VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 89707–89711

```
89709 Записывает в pNext значение pNext_
89710 Возвращает *this
```

<a id="sym-1966475"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89713 · function

```
VULKAN_HPP_CONSTEXPR_14 MutableDescriptorTypeCreateInfoEXT && VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 89713–89717

```
89715 Записывает в pNext значение pNext_
89716 Возвращает std::move( *this )
```

<a id="sym-1966476"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::setMutableDescriptorTypeListCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89719 · function

```
VULKAN_HPP_CONSTEXPR_14 MutableDescriptorTypeCreateInfoEXT & VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::setMutableDescriptorTypeListCount(uint32_t mutableDescriptorTypeListCount_)
```

Границы Ctags · строки 89719–89724

```
89722 Записывает в mutableDescriptorTypeListCount значение mutableDescriptorTypeListCount_
89723 Возвращает *this
```

<a id="sym-1966477"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::setMutableDescriptorTypeListCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89726 · function

```
VULKAN_HPP_CONSTEXPR_14 MutableDescriptorTypeCreateInfoEXT && VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::setMutableDescriptorTypeListCount(uint32_t mutableDescriptorTypeListCount_)
```

Границы Ctags · строки 89726–89731

```
89729 Записывает в mutableDescriptorTypeListCount значение mutableDescriptorTypeListCount_
89730 Возвращает std::move( *this )
```

<a id="sym-1966478"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::setPMutableDescriptorTypeLists

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89734 · function

```
VULKAN_HPP_CONSTEXPR_14 MutableDescriptorTypeCreateInfoEXT & VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::setPMutableDescriptorTypeLists(const MutableDescriptorTypeListEXT * pMutableDescriptorTypeLists_)
```

AST · строки 89734–89739

```
89737 Записывает в pMutableDescriptorTypeLists значение pMutableDescriptorTypeLists_
89738 Возвращает *this
```

<a id="sym-1966479"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::setPMutableDescriptorTypeLists

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89742 · function

```
VULKAN_HPP_CONSTEXPR_14 MutableDescriptorTypeCreateInfoEXT && VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::setPMutableDescriptorTypeLists(const MutableDescriptorTypeListEXT * pMutableDescriptorTypeLists_)
```

AST · строки 89742–89747

```
89745 Записывает в pMutableDescriptorTypeLists значение pMutableDescriptorTypeLists_
89746 Возвращает std::move( *this )
```

<a id="sym-1966480"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::setMutableDescriptorTypeLists

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89751 · function

```
MutableDescriptorTypeCreateInfoEXT & VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::setMutableDescriptorTypeLists(ArrayProxyNoTemporaries<const MutableDescriptorTypeListEXT> const & mutableDescriptorTypeLists_)
```

AST · строки 89751–89756

```
89753 Записывает в mutableDescriptorTypeListCount значение static_cast<uint32_t>( mutableDescriptorTypeLists_.size() )
89754 Записывает в pMutableDescriptorTypeLists значение mutableDescriptorTypeLists_.data()
89755 Возвращает *this
```

<a id="sym-1966481"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator VkMutableDescriptorTypeCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89760 · function

```
VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator VkMutableDescriptorTypeCreateInfoEXT const&() const
```

Границы Ctags · строки 89760–89763

```
89762 Возвращает *reinterpret_cast<const VkMutableDescriptorTypeCreateInfoEXT *>( this )
```

<a id="sym-1966482"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator VkMutableDescriptorTypeCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89765 · function

```
VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator VkMutableDescriptorTypeCreateInfoEXT&()
```

Границы Ctags · строки 89765–89768

```
89767 Возвращает *reinterpret_cast<VkMutableDescriptorTypeCreateInfoEXT *>( this )
```

<a id="sym-1966483"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator VkMutableDescriptorTypeCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89770 · function

```
VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator VkMutableDescriptorTypeCreateInfoEXT const*() const
```

Границы Ctags · строки 89770–89773

```
89772 Возвращает reinterpret_cast<const VkMutableDescriptorTypeCreateInfoEXT *>( this )
```

<a id="sym-1966484"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator VkMutableDescriptorTypeCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89775 · function

```
VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator VkMutableDescriptorTypeCreateInfoEXT*()
```

Границы Ctags · строки 89775–89778

```
89777 Возвращает reinterpret_cast<VkMutableDescriptorTypeCreateInfoEXT *>( this )
```

<a id="sym-1966485"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89781 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const MutableDescriptorTypeListEXT * const &> VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, mutableDescriptorTypeListCount, pMutableDescriptorTypeLists . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 89781–89784

```
89783 Возвращает std::tie( sType, pNext, mutableDescriptorTypeListCount, pMutableDescriptorTypeLists )
```

<a id="sym-1966486"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89788 · prototype

```
auto VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator <=>(MutableDescriptorTypeCreateInfoEXT const &) const
```

Явное объявление · строки 89788–89788

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966487"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89790 · function

```
bool VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator ==(MutableDescriptorTypeCreateInfoEXT const & rhs) const
```

AST · строки 89790–89798

```
89792 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
89793   Возвращает this->reflect() == rhs.reflect()
89794   Ветка препроцессора — # else
89795     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( mutableDescriptorTypeListCount == rhs.mutableDescriptorTypeListCount ) && ( pMutableDescriptorTypeLists == rhs.pMutableDescriptorTypeLists )
```

<a id="sym-1966488"></a>

## VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89800 · function

```
bool VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT::operator !=(MutableDescriptorTypeCreateInfoEXT const & rhs) const
```

AST · строки 89800–89803

```
89802 Возвращает !operator==( rhs )
```

<a id="sym-1966489"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::NativeBufferFormatPropertiesOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89840 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::NativeBufferFormatPropertiesOHOS(Format format_=Format::eUndefined,uint64_t externalFormat_={},FormatFeatureFlags formatFeatures_={},ComponentMapping samplerYcbcrConversionComponents_={},SamplerYcbcrModelConversion suggestedYcbcrModel_=SamplerYcbcrModelConversion::eRgbIdentity,SamplerYcbcrRange suggestedYcbcrRange_=SamplerYcbcrRange::eItuFull,ChromaLocation suggestedXChromaOffset_=ChromaLocation::eCositedEven,ChromaLocation suggestedYChromaOffset_=ChromaLocation::eCositedEven,void * pNext_=nullptr)
```

Границы Ctags · строки 89840–89859

```
89858 Пустое тело функции.
```

<a id="sym-1966490"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::NativeBufferFormatPropertiesOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89861 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::NativeBufferFormatPropertiesOHOS(NativeBufferFormatPropertiesOHOS const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966491"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::NativeBufferFormatPropertiesOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89863 · function

```
VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::NativeBufferFormatPropertiesOHOS(VkNativeBufferFormatPropertiesOHOS const & rhs)
```

AST · строки 89863–89866

```
89864 Инициализирует — : NativeBufferFormatPropertiesOHOS( *reinterpret_cast<NativeBufferFormatPropertiesOHOS const *>( &rhs ) )
89865 Пустое тело функции.
```

<a id="sym-1966492"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89868 · prototype

```
NativeBufferFormatPropertiesOHOS & VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator =(NativeBufferFormatPropertiesOHOS const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966493"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89871 · function

```
NativeBufferFormatPropertiesOHOS & VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator =(VkNativeBufferFormatPropertiesOHOS const & rhs)
```

Границы Ctags · строки 89871–89875

```
89873 Записывает в *this значение *reinterpret_cast<NativeBufferFormatPropertiesOHOS const *>( &rhs )
89874 Возвращает *this
```

<a id="sym-1966494"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator VkNativeBufferFormatPropertiesOHOS const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89877 · function

```
VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator VkNativeBufferFormatPropertiesOHOS const&() const
```

Границы Ctags · строки 89877–89880

```
89879 Возвращает *reinterpret_cast<const VkNativeBufferFormatPropertiesOHOS *>( this )
```

<a id="sym-1966495"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator VkNativeBufferFormatPropertiesOHOS&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89882 · function

```
VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator VkNativeBufferFormatPropertiesOHOS&()
```

Границы Ctags · строки 89882–89885

```
89884 Возвращает *reinterpret_cast<VkNativeBufferFormatPropertiesOHOS *>( this )
```

<a id="sym-1966496"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator VkNativeBufferFormatPropertiesOHOS const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89887 · function

```
VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator VkNativeBufferFormatPropertiesOHOS const*() const
```

Границы Ctags · строки 89887–89890

```
89889 Возвращает reinterpret_cast<const VkNativeBufferFormatPropertiesOHOS *>( this )
```

<a id="sym-1966497"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator VkNativeBufferFormatPropertiesOHOS*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89892 · function

```
VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator VkNativeBufferFormatPropertiesOHOS*()
```

Границы Ctags · строки 89892–89895

```
89894 Возвращает reinterpret_cast<VkNativeBufferFormatPropertiesOHOS *>( this )
```

<a id="sym-1966498"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89908 · function

```
VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, format, externalFormat, formatFeatures, samplerYcbcrConversionComponents, suggestedYcbcrModel, suggestedYcbcrRange, suggestedXChromaOffset, suggestedYChromaOffset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89908–89920

```
89910 Возвращает std::tie( sType, pNext, format, externalFormat, formatFeatures, samplerYcbcrConversionComponents, suggestedYcbcrModel, suggestedYcbcrRange, suggestedXChromaOffset, suggestedYChromaOffset )
```

<a id="sym-1966499"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89924 · prototype

```
auto VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator <=>(NativeBufferFormatPropertiesOHOS const &) const
```

Явное объявление · строки 89924–89924

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966500"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89926 · function

```
bool VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator ==(NativeBufferFormatPropertiesOHOS const & rhs) const
```

AST · строки 89926–89936

```
89928 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
89929   Возвращает this->reflect() == rhs.reflect()
89930   Ветка препроцессора — # else
89931     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( format == rhs.format ) && ( externalFormat == rhs.externalFormat ) && ( formatFeatures == rhs.formatFeatures ) && ( samplerYcbcrConversionComponents == rhs.samplerYcbcrConversionComponents ) && ( suggestedYcbcrModel == rhs.suggestedYcbcrModel ) && ( suggestedYcbcrRange == rhs.suggestedYcbcrRange ) && ( suggestedXChromaOffset == rhs.suggestedXChromaOffset ) && ( suggestedYChromaOffset == rhs.suggestedYChromaOffset )
```

<a id="sym-1966501"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89938 · function

```
bool VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS::operator !=(NativeBufferFormatPropertiesOHOS const & rhs) const
```

AST · строки 89938–89941

```
89940 Возвращает !operator==( rhs )
```

<a id="sym-1966502"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::NativeBufferPropertiesOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89983 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::NativeBufferPropertiesOHOS(DeviceSize allocationSize_={},uint32_t memoryTypeBits_={},void * pNext_=nullptr)
```

AST · строки 89983–89988

```
89984 Инициализирует — : pNext{ pNext_ } , allocationSize{ allocationSize_ } , memoryTypeBits{ memoryTypeBits_ }
89987 Пустое тело функции.
```

<a id="sym-1966503"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::NativeBufferPropertiesOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89990 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::NativeBufferPropertiesOHOS(NativeBufferPropertiesOHOS const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966504"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::NativeBufferPropertiesOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89992 · function

```
VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::NativeBufferPropertiesOHOS(VkNativeBufferPropertiesOHOS const & rhs)
```

AST · строки 89992–89995

```
89993 Инициализирует — : NativeBufferPropertiesOHOS( *reinterpret_cast<NativeBufferPropertiesOHOS const *>( &rhs ) )
89994 Пустое тело функции.
```

<a id="sym-1966505"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 89997 · prototype

```
NativeBufferPropertiesOHOS & VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator =(NativeBufferPropertiesOHOS const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966506"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90000 · function

```
NativeBufferPropertiesOHOS & VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator =(VkNativeBufferPropertiesOHOS const & rhs)
```

Границы Ctags · строки 90000–90004

```
90002 Записывает в *this значение *reinterpret_cast<NativeBufferPropertiesOHOS const *>( &rhs )
90003 Возвращает *this
```

<a id="sym-1966507"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator VkNativeBufferPropertiesOHOS const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90006 · function

```
VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator VkNativeBufferPropertiesOHOS const&() const
```

Границы Ctags · строки 90006–90009

```
90008 Возвращает *reinterpret_cast<const VkNativeBufferPropertiesOHOS *>( this )
```

<a id="sym-1966508"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator VkNativeBufferPropertiesOHOS&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90011 · function

```
VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator VkNativeBufferPropertiesOHOS&()
```

Границы Ctags · строки 90011–90014

```
90013 Возвращает *reinterpret_cast<VkNativeBufferPropertiesOHOS *>( this )
```

<a id="sym-1966509"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator VkNativeBufferPropertiesOHOS const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90016 · function

```
VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator VkNativeBufferPropertiesOHOS const*() const
```

Границы Ctags · строки 90016–90019

```
90018 Возвращает reinterpret_cast<const VkNativeBufferPropertiesOHOS *>( this )
```

<a id="sym-1966510"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator VkNativeBufferPropertiesOHOS*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90021 · function

```
VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator VkNativeBufferPropertiesOHOS*()
```

Границы Ctags · строки 90021–90024

```
90023 Возвращает reinterpret_cast<VkNativeBufferPropertiesOHOS *>( this )
```

<a id="sym-1966511"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90027 · function

```
std::tuple<StructureType const &,void * const &,DeviceSize const &,uint32_t const &> VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, allocationSize, memoryTypeBits . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 90027–90030

```
90029 Возвращает std::tie( sType, pNext, allocationSize, memoryTypeBits )
```

<a id="sym-1966512"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90034 · prototype

```
auto VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator <=>(NativeBufferPropertiesOHOS const &) const
```

Явное объявление · строки 90034–90034

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966513"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90036 · function

```
bool VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator ==(NativeBufferPropertiesOHOS const & rhs) const
```

AST · строки 90036–90043

```
90038 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
90039   Возвращает this->reflect() == rhs.reflect()
90040   Ветка препроцессора — # else
90041     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( allocationSize == rhs.allocationSize ) && ( memoryTypeBits == rhs.memoryTypeBits )
```

<a id="sym-1966514"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90045 · function

```
bool VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS::operator !=(NativeBufferPropertiesOHOS const & rhs) const
```

AST · строки 90045–90048

```
90047 Возвращает !operator==( rhs )
```

<a id="sym-1966515"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::NativeBufferUsageOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90083 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::NativeBufferUsageOHOS(uint64_t OHOSNativeBufferUsage_={},void * pNext_=nullptr)
```

Границы Ctags · строки 90083–90087

```
90086 Пустое тело функции.
```

<a id="sym-1966516"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::NativeBufferUsageOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90089 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::NativeBufferUsageOHOS(NativeBufferUsageOHOS const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966517"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::NativeBufferUsageOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90091 · function

```
VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::NativeBufferUsageOHOS(VkNativeBufferUsageOHOS const & rhs)
```

AST · строки 90091–90094

```
90092 Инициализирует — : NativeBufferUsageOHOS( *reinterpret_cast<NativeBufferUsageOHOS const *>( &rhs ) )
90093 Пустое тело функции.
```

<a id="sym-1966518"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90096 · prototype

```
NativeBufferUsageOHOS & VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator =(NativeBufferUsageOHOS const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966519"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90099 · function

```
NativeBufferUsageOHOS & VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator =(VkNativeBufferUsageOHOS const & rhs)
```

Границы Ctags · строки 90099–90103

```
90101 Записывает в *this значение *reinterpret_cast<NativeBufferUsageOHOS const *>( &rhs )
90102 Возвращает *this
```

<a id="sym-1966520"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator VkNativeBufferUsageOHOS const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90105 · function

```
VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator VkNativeBufferUsageOHOS const&() const
```

Границы Ctags · строки 90105–90108

```
90107 Возвращает *reinterpret_cast<const VkNativeBufferUsageOHOS *>( this )
```

<a id="sym-1966521"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator VkNativeBufferUsageOHOS&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90110 · function

```
VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator VkNativeBufferUsageOHOS&()
```

Границы Ctags · строки 90110–90113

```
90112 Возвращает *reinterpret_cast<VkNativeBufferUsageOHOS *>( this )
```

<a id="sym-1966522"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator VkNativeBufferUsageOHOS const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90115 · function

```
VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator VkNativeBufferUsageOHOS const*() const
```

Границы Ctags · строки 90115–90118

```
90117 Возвращает reinterpret_cast<const VkNativeBufferUsageOHOS *>( this )
```

<a id="sym-1966523"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator VkNativeBufferUsageOHOS*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90120 · function

```
VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator VkNativeBufferUsageOHOS*()
```

Границы Ctags · строки 90120–90123

```
90122 Возвращает reinterpret_cast<VkNativeBufferUsageOHOS *>( this )
```

<a id="sym-1966524"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90126 · function

```
std::tuple<StructureType const &,void * const &,uint64_t const &> VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, OHOSNativeBufferUsage . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 90126–90129

```
90128 Возвращает std::tie( sType, pNext, OHOSNativeBufferUsage )
```

<a id="sym-1966525"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90133 · prototype

```
auto VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator <=>(NativeBufferUsageOHOS const &) const
```

Явное объявление · строки 90133–90133

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966526"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90135 · function

```
bool VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator ==(NativeBufferUsageOHOS const & rhs) const
```

AST · строки 90135–90142

```
90137 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
90138   Возвращает this->reflect() == rhs.reflect()
90139   Ветка препроцессора — # else
90140     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( OHOSNativeBufferUsage == rhs.OHOSNativeBufferUsage )
```

<a id="sym-1966527"></a>

## VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90144 · function

```
bool VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS::operator !=(NativeBufferUsageOHOS const & rhs) const
```

AST · строки 90144–90147

```
90146 Возвращает !operator==( rhs )
```

<a id="sym-1966528"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::OpaqueCaptureDataCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90181 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::OpaqueCaptureDataCreateInfoEXT(const HostAddressRangeConstEXT * pData_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 90181–90185

```
90184 Пустое тело функции.
```

<a id="sym-1966529"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::OpaqueCaptureDataCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90187 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::OpaqueCaptureDataCreateInfoEXT(OpaqueCaptureDataCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966530"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::OpaqueCaptureDataCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90189 · function

```
VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::OpaqueCaptureDataCreateInfoEXT(VkOpaqueCaptureDataCreateInfoEXT const & rhs)
```

AST · строки 90189–90192

```
90190 Инициализирует — : OpaqueCaptureDataCreateInfoEXT( *reinterpret_cast<OpaqueCaptureDataCreateInfoEXT const *>( &rhs ) )
90191 Пустое тело функции.
```

<a id="sym-1966531"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90194 · prototype

```
OpaqueCaptureDataCreateInfoEXT & VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator =(OpaqueCaptureDataCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966532"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90197 · function

```
OpaqueCaptureDataCreateInfoEXT & VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator =(VkOpaqueCaptureDataCreateInfoEXT const & rhs)
```

Границы Ctags · строки 90197–90201

```
90199 Записывает в *this значение *reinterpret_cast<OpaqueCaptureDataCreateInfoEXT const *>( &rhs )
90200 Возвращает *this
```

<a id="sym-1966533"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90204 · function

```
VULKAN_HPP_CONSTEXPR_14 OpaqueCaptureDataCreateInfoEXT & VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 90204–90208

```
90206 Записывает в pNext значение pNext_
90207 Возвращает *this
```

<a id="sym-1966534"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90210 · function

```
VULKAN_HPP_CONSTEXPR_14 OpaqueCaptureDataCreateInfoEXT && VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 90210–90214

```
90212 Записывает в pNext значение pNext_
90213 Возвращает std::move( *this )
```

<a id="sym-1966535"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::setPData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90216 · function

```
VULKAN_HPP_CONSTEXPR_14 OpaqueCaptureDataCreateInfoEXT & VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::setPData(const HostAddressRangeConstEXT * pData_)
```

Границы Ctags · строки 90216–90220

```
90218 Записывает в pData значение pData_
90219 Возвращает *this
```

<a id="sym-1966536"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::setPData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90222 · function

```
VULKAN_HPP_CONSTEXPR_14 OpaqueCaptureDataCreateInfoEXT && VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::setPData(const HostAddressRangeConstEXT * pData_)
```

Границы Ctags · строки 90222–90226

```
90224 Записывает в pData значение pData_
90225 Возвращает std::move( *this )
```

<a id="sym-1966537"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator VkOpaqueCaptureDataCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90229 · function

```
VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator VkOpaqueCaptureDataCreateInfoEXT const&() const
```

Границы Ctags · строки 90229–90232

```
90231 Возвращает *reinterpret_cast<const VkOpaqueCaptureDataCreateInfoEXT *>( this )
```

<a id="sym-1966538"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator VkOpaqueCaptureDataCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90234 · function

```
VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator VkOpaqueCaptureDataCreateInfoEXT&()
```

Границы Ctags · строки 90234–90237

```
90236 Возвращает *reinterpret_cast<VkOpaqueCaptureDataCreateInfoEXT *>( this )
```

<a id="sym-1966539"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator VkOpaqueCaptureDataCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90239 · function

```
VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator VkOpaqueCaptureDataCreateInfoEXT const*() const
```

Границы Ctags · строки 90239–90242

```
90241 Возвращает reinterpret_cast<const VkOpaqueCaptureDataCreateInfoEXT *>( this )
```

<a id="sym-1966540"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator VkOpaqueCaptureDataCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90244 · function

```
VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator VkOpaqueCaptureDataCreateInfoEXT*()
```

Границы Ctags · строки 90244–90247

```
90246 Возвращает reinterpret_cast<VkOpaqueCaptureDataCreateInfoEXT *>( this )
```

<a id="sym-1966541"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90250 · function

```
std::tuple<StructureType const &,const void * const &,const HostAddressRangeConstEXT * const &> VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pData . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 90250–90253

```
90252 Возвращает std::tie( sType, pNext, pData )
```

<a id="sym-1966542"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90257 · prototype

```
auto VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator <=>(OpaqueCaptureDataCreateInfoEXT const &) const
```

Явное объявление · строки 90257–90257

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966543"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90259 · function

```
bool VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator ==(OpaqueCaptureDataCreateInfoEXT const & rhs) const
```

AST · строки 90259–90266

```
90261 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
90262   Возвращает this->reflect() == rhs.reflect()
90263   Ветка препроцессора — # else
90264     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pData == rhs.pData )
```

<a id="sym-1966544"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90268 · function

```
bool VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT::operator !=(OpaqueCaptureDataCreateInfoEXT const & rhs) const
```

AST · строки 90268–90271

```
90270 Возвращает !operator==( rhs )
```

<a id="sym-1966545"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::OpaqueCaptureDescriptorDataCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90304 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::OpaqueCaptureDescriptorDataCreateInfoEXT(const void * opaqueCaptureDescriptorData_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 90304–90309

```
90308 Пустое тело функции.
```

<a id="sym-1966546"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::OpaqueCaptureDescriptorDataCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90311 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::OpaqueCaptureDescriptorDataCreateInfoEXT(OpaqueCaptureDescriptorDataCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966547"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::OpaqueCaptureDescriptorDataCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90313 · function

```
VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::OpaqueCaptureDescriptorDataCreateInfoEXT(VkOpaqueCaptureDescriptorDataCreateInfoEXT const & rhs)
```

AST · строки 90313–90316

```
90314 Инициализирует — : OpaqueCaptureDescriptorDataCreateInfoEXT( *reinterpret_cast<OpaqueCaptureDescriptorDataCreateInfoEXT const *>( &rhs ) )
90315 Пустое тело функции.
```

<a id="sym-1966548"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90318 · prototype

```
OpaqueCaptureDescriptorDataCreateInfoEXT & VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator =(OpaqueCaptureDescriptorDataCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966549"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90321 · function

```
OpaqueCaptureDescriptorDataCreateInfoEXT & VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator =(VkOpaqueCaptureDescriptorDataCreateInfoEXT const & rhs)
```

Границы Ctags · строки 90321–90325

```
90323 Записывает в *this значение *reinterpret_cast<OpaqueCaptureDescriptorDataCreateInfoEXT const *>( &rhs )
90324 Возвращает *this
```

<a id="sym-1966550"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90328 · function

```
VULKAN_HPP_CONSTEXPR_14 OpaqueCaptureDescriptorDataCreateInfoEXT & VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 90328–90332

```
90330 Записывает в pNext значение pNext_
90331 Возвращает *this
```

<a id="sym-1966551"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90334 · function

```
VULKAN_HPP_CONSTEXPR_14 OpaqueCaptureDescriptorDataCreateInfoEXT && VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 90334–90338

```
90336 Записывает в pNext значение pNext_
90337 Возвращает std::move( *this )
```

<a id="sym-1966552"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::setOpaqueCaptureDescriptorData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90340 · function

```
VULKAN_HPP_CONSTEXPR_14 OpaqueCaptureDescriptorDataCreateInfoEXT & VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::setOpaqueCaptureDescriptorData(const void * opaqueCaptureDescriptorData_)
```

Границы Ctags · строки 90340–90345

```
90343 Записывает в opaqueCaptureDescriptorData значение opaqueCaptureDescriptorData_
90344 Возвращает *this
```

<a id="sym-1966553"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::setOpaqueCaptureDescriptorData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90347 · function

```
VULKAN_HPP_CONSTEXPR_14 OpaqueCaptureDescriptorDataCreateInfoEXT && VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::setOpaqueCaptureDescriptorData(const void * opaqueCaptureDescriptorData_)
```

Границы Ctags · строки 90347–90352

```
90350 Записывает в opaqueCaptureDescriptorData значение opaqueCaptureDescriptorData_
90351 Возвращает std::move( *this )
```

<a id="sym-1966554"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator VkOpaqueCaptureDescriptorDataCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90355 · function

```
VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator VkOpaqueCaptureDescriptorDataCreateInfoEXT const&() const
```

Границы Ctags · строки 90355–90358

```
90357 Возвращает *reinterpret_cast<const VkOpaqueCaptureDescriptorDataCreateInfoEXT *>( this )
```

<a id="sym-1966555"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator VkOpaqueCaptureDescriptorDataCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90360 · function

```
VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator VkOpaqueCaptureDescriptorDataCreateInfoEXT&()
```

Границы Ctags · строки 90360–90363

```
90362 Возвращает *reinterpret_cast<VkOpaqueCaptureDescriptorDataCreateInfoEXT *>( this )
```

<a id="sym-1966556"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator VkOpaqueCaptureDescriptorDataCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90365 · function

```
VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator VkOpaqueCaptureDescriptorDataCreateInfoEXT const*() const
```

Границы Ctags · строки 90365–90368

```
90367 Возвращает reinterpret_cast<const VkOpaqueCaptureDescriptorDataCreateInfoEXT *>( this )
```

<a id="sym-1966557"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator VkOpaqueCaptureDescriptorDataCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90370 · function

```
VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator VkOpaqueCaptureDescriptorDataCreateInfoEXT*()
```

Границы Ctags · строки 90370–90373

```
90372 Возвращает reinterpret_cast<VkOpaqueCaptureDescriptorDataCreateInfoEXT *>( this )
```

<a id="sym-1966558"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90376 · function

```
std::tuple<StructureType const &,const void * const &,const void * const &> VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, opaqueCaptureDescriptorData . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 90376–90379

```
90378 Возвращает std::tie( sType, pNext, opaqueCaptureDescriptorData )
```

<a id="sym-1966559"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90383 · prototype

```
auto VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator <=>(OpaqueCaptureDescriptorDataCreateInfoEXT const &) const
```

Явное объявление · строки 90383–90383

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966560"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90385 · function

```
bool VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator ==(OpaqueCaptureDescriptorDataCreateInfoEXT const & rhs) const
```

AST · строки 90385–90392

```
90387 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
90388   Возвращает this->reflect() == rhs.reflect()
90389   Ветка препроцессора — # else
90390     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( opaqueCaptureDescriptorData == rhs.opaqueCaptureDescriptorData )
```

<a id="sym-1966561"></a>

## VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90394 · function

```
bool VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT::operator !=(OpaqueCaptureDescriptorDataCreateInfoEXT const & rhs) const
```

AST · строки 90394–90397

```
90396 Возвращает !operator==( rhs )
```

<a id="sym-1966562"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::OpticalFlowExecuteInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90429 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::OpticalFlowExecuteInfoNV(OpticalFlowExecuteFlagsNV flags_={},uint32_t regionCount_={},const Rect2D * pRegions_={},void * pNext_=nullptr)
```

Границы Ctags · строки 90429–90438

```
90437 Пустое тело функции.
```

<a id="sym-1966563"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::OpticalFlowExecuteInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90440 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::OpticalFlowExecuteInfoNV(OpticalFlowExecuteInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966564"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::OpticalFlowExecuteInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90442 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::OpticalFlowExecuteInfoNV(VkOpticalFlowExecuteInfoNV const & rhs)
```

AST · строки 90442–90445

```
90443 Инициализирует — : OpticalFlowExecuteInfoNV( *reinterpret_cast<OpticalFlowExecuteInfoNV const *>( &rhs ) )
90444 Пустое тело функции.
```

<a id="sym-1966565"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::OpticalFlowExecuteInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90448 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::OpticalFlowExecuteInfoNV(OpticalFlowExecuteFlagsNV flags_,ArrayProxyNoTemporaries<const Rect2D> const & regions_,void * pNext_=nullptr)
```

AST · строки 90448–90451

```
90449 Инициализирует — : pNext( pNext_ ), flags( flags_ ), regionCount( static_cast<uint32_t>( regions_.size() ) ), pRegions( regions_.data() )
90450 Пустое тело функции.
```

<a id="sym-1966566"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90454 · prototype

```
OpticalFlowExecuteInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator =(OpticalFlowExecuteInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966567"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90457 · function

```
OpticalFlowExecuteInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator =(VkOpticalFlowExecuteInfoNV const & rhs)
```

Границы Ctags · строки 90457–90461

```
90459 Записывает в *this значение *reinterpret_cast<OpticalFlowExecuteInfoNV const *>( &rhs )
90460 Возвращает *this
```

<a id="sym-1966568"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90464 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowExecuteInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setPNext(void * pNext_)
```

Границы Ctags · строки 90464–90468

```
90466 Записывает в pNext значение pNext_
90467 Возвращает *this
```

<a id="sym-1966569"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90470 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowExecuteInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setPNext(void * pNext_)
```

Границы Ctags · строки 90470–90474

```
90472 Записывает в pNext значение pNext_
90473 Возвращает std::move( *this )
```

<a id="sym-1966570"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90476 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowExecuteInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setFlags(OpticalFlowExecuteFlagsNV flags_)
```

Границы Ctags · строки 90476–90480

```
90478 Записывает в flags значение flags_
90479 Возвращает *this
```

<a id="sym-1966571"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90482 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowExecuteInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setFlags(OpticalFlowExecuteFlagsNV flags_)
```

Границы Ctags · строки 90482–90486

```
90484 Записывает в flags значение flags_
90485 Возвращает std::move( *this )
```

<a id="sym-1966572"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setRegionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90488 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowExecuteInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setRegionCount(uint32_t regionCount_)
```

Границы Ctags · строки 90488–90492

```
90490 Записывает в regionCount значение regionCount_
90491 Возвращает *this
```

<a id="sym-1966573"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setRegionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90494 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowExecuteInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setRegionCount(uint32_t regionCount_)
```

Границы Ctags · строки 90494–90498

```
90496 Записывает в regionCount значение regionCount_
90497 Возвращает std::move( *this )
```

<a id="sym-1966574"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setPRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90500 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowExecuteInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setPRegions(const Rect2D * pRegions_)
```

Границы Ctags · строки 90500–90504

```
90502 Записывает в pRegions значение pRegions_
90503 Возвращает *this
```

<a id="sym-1966575"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setPRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90506 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowExecuteInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setPRegions(const Rect2D * pRegions_)
```

Границы Ctags · строки 90506–90510

```
90508 Записывает в pRegions значение pRegions_
90509 Возвращает std::move( *this )
```

<a id="sym-1966576"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90513 · function

```
OpticalFlowExecuteInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::setRegions(ArrayProxyNoTemporaries<const Rect2D> const & regions_)
```

Границы Ctags · строки 90513–90518

```
90515 Записывает в regionCount значение static_cast<uint32_t>( regions_.size() )
90516 Записывает в pRegions значение regions_.data()
90517 Возвращает *this
```

<a id="sym-1966577"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator VkOpticalFlowExecuteInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90522 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator VkOpticalFlowExecuteInfoNV const&() const
```

Границы Ctags · строки 90522–90525

```
90524 Возвращает *reinterpret_cast<const VkOpticalFlowExecuteInfoNV *>( this )
```

<a id="sym-1966578"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator VkOpticalFlowExecuteInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90527 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator VkOpticalFlowExecuteInfoNV&()
```

Границы Ctags · строки 90527–90530

```
90529 Возвращает *reinterpret_cast<VkOpticalFlowExecuteInfoNV *>( this )
```

<a id="sym-1966579"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator VkOpticalFlowExecuteInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90532 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator VkOpticalFlowExecuteInfoNV const*() const
```

Границы Ctags · строки 90532–90535

```
90534 Возвращает reinterpret_cast<const VkOpticalFlowExecuteInfoNV *>( this )
```

<a id="sym-1966580"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator VkOpticalFlowExecuteInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90537 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator VkOpticalFlowExecuteInfoNV*()
```

Границы Ctags · строки 90537–90540

```
90539 Возвращает reinterpret_cast<VkOpticalFlowExecuteInfoNV *>( this )
```

<a id="sym-1966581"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90544 · function

```
std::tuple<StructureType const &,void * const &,OpticalFlowExecuteFlagsNV const &,uint32_t const &,const Rect2D * const &> VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, regionCount, pRegions . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90544–90547

```
90546 Возвращает std::tie( sType, pNext, flags, regionCount, pRegions )
```

<a id="sym-1966582"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90551 · prototype

```
auto VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator <=>(OpticalFlowExecuteInfoNV const &) const
```

Явное объявление · строки 90551–90551

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966583"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90553 · function

```
bool VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator ==(OpticalFlowExecuteInfoNV const & rhs) const
```

AST · строки 90553–90560

```
90555 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
90556   Возвращает this->reflect() == rhs.reflect()
90557   Ветка препроцессора — # else
90558     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( regionCount == rhs.regionCount ) && ( pRegions == rhs.pRegions )
```

<a id="sym-1966584"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90562 · function

```
bool VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV::operator !=(OpticalFlowExecuteInfoNV const & rhs) const
```

AST · строки 90562–90565

```
90564 Возвращает !operator==( rhs )
```

<a id="sym-1966585"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::OpticalFlowImageFormatInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90599 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::OpticalFlowImageFormatInfoNV(OpticalFlowUsageFlagsNV usage_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 90599–90603

```
90602 Пустое тело функции.
```

<a id="sym-1966586"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::OpticalFlowImageFormatInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90605 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::OpticalFlowImageFormatInfoNV(OpticalFlowImageFormatInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966587"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::OpticalFlowImageFormatInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90607 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::OpticalFlowImageFormatInfoNV(VkOpticalFlowImageFormatInfoNV const & rhs)
```

AST · строки 90607–90610

```
90608 Инициализирует — : OpticalFlowImageFormatInfoNV( *reinterpret_cast<OpticalFlowImageFormatInfoNV const *>( &rhs ) )
90609 Пустое тело функции.
```

<a id="sym-1966588"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90612 · prototype

```
OpticalFlowImageFormatInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator =(OpticalFlowImageFormatInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966589"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90615 · function

```
OpticalFlowImageFormatInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator =(VkOpticalFlowImageFormatInfoNV const & rhs)
```

Границы Ctags · строки 90615–90619

```
90617 Записывает в *this значение *reinterpret_cast<OpticalFlowImageFormatInfoNV const *>( &rhs )
90618 Возвращает *this
```

<a id="sym-1966590"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90622 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowImageFormatInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 90622–90626

```
90624 Записывает в pNext значение pNext_
90625 Возвращает *this
```

<a id="sym-1966591"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90628 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowImageFormatInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 90628–90632

```
90630 Записывает в pNext значение pNext_
90631 Возвращает std::move( *this )
```

<a id="sym-1966592"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::setUsage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90634 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowImageFormatInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::setUsage(OpticalFlowUsageFlagsNV usage_)
```

Границы Ctags · строки 90634–90638

```
90636 Записывает в usage значение usage_
90637 Возвращает *this
```

<a id="sym-1966593"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::setUsage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90640 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowImageFormatInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::setUsage(OpticalFlowUsageFlagsNV usage_)
```

Границы Ctags · строки 90640–90644

```
90642 Записывает в usage значение usage_
90643 Возвращает std::move( *this )
```

<a id="sym-1966594"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator VkOpticalFlowImageFormatInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90647 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator VkOpticalFlowImageFormatInfoNV const&() const
```

Границы Ctags · строки 90647–90650

```
90649 Возвращает *reinterpret_cast<const VkOpticalFlowImageFormatInfoNV *>( this )
```

<a id="sym-1966595"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator VkOpticalFlowImageFormatInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90652 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator VkOpticalFlowImageFormatInfoNV&()
```

Границы Ctags · строки 90652–90655

```
90654 Возвращает *reinterpret_cast<VkOpticalFlowImageFormatInfoNV *>( this )
```

<a id="sym-1966596"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator VkOpticalFlowImageFormatInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90657 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator VkOpticalFlowImageFormatInfoNV const*() const
```

Границы Ctags · строки 90657–90660

```
90659 Возвращает reinterpret_cast<const VkOpticalFlowImageFormatInfoNV *>( this )
```

<a id="sym-1966597"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator VkOpticalFlowImageFormatInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90662 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator VkOpticalFlowImageFormatInfoNV*()
```

Границы Ctags · строки 90662–90665

```
90664 Возвращает reinterpret_cast<VkOpticalFlowImageFormatInfoNV *>( this )
```

<a id="sym-1966598"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90668 · function

```
std::tuple<StructureType const &,const void * const &,OpticalFlowUsageFlagsNV const &> VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, usage . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 90668–90671

```
90670 Возвращает std::tie( sType, pNext, usage )
```

<a id="sym-1966599"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90675 · prototype

```
auto VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator <=>(OpticalFlowImageFormatInfoNV const &) const
```

Явное объявление · строки 90675–90675

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966600"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90677 · function

```
bool VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator ==(OpticalFlowImageFormatInfoNV const & rhs) const
```

AST · строки 90677–90684

```
90679 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
90680   Возвращает this->reflect() == rhs.reflect()
90681   Ветка препроцессора — # else
90682     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( usage == rhs.usage )
```

<a id="sym-1966601"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90686 · function

```
bool VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV::operator !=(OpticalFlowImageFormatInfoNV const & rhs) const
```

AST · строки 90686–90689

```
90688 Возвращает !operator==( rhs )
```

<a id="sym-1966602"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::OpticalFlowImageFormatPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90722 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::OpticalFlowImageFormatPropertiesNV(Format format_=Format::eUndefined,void * pNext_=nullptr)
```

Границы Ctags · строки 90722–90726

```
90725 Пустое тело функции.
```

<a id="sym-1966603"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::OpticalFlowImageFormatPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90728 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::OpticalFlowImageFormatPropertiesNV(OpticalFlowImageFormatPropertiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966604"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::OpticalFlowImageFormatPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90730 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::OpticalFlowImageFormatPropertiesNV(VkOpticalFlowImageFormatPropertiesNV const & rhs)
```

AST · строки 90730–90733

```
90731 Инициализирует — : OpticalFlowImageFormatPropertiesNV( *reinterpret_cast<OpticalFlowImageFormatPropertiesNV const *>( &rhs ) )
90732 Пустое тело функции.
```

<a id="sym-1966605"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90735 · prototype

```
OpticalFlowImageFormatPropertiesNV & VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator =(OpticalFlowImageFormatPropertiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966606"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90738 · function

```
OpticalFlowImageFormatPropertiesNV & VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator =(VkOpticalFlowImageFormatPropertiesNV const & rhs)
```

Границы Ctags · строки 90738–90742

```
90740 Записывает в *this значение *reinterpret_cast<OpticalFlowImageFormatPropertiesNV const *>( &rhs )
90741 Возвращает *this
```

<a id="sym-1966607"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator VkOpticalFlowImageFormatPropertiesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90744 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator VkOpticalFlowImageFormatPropertiesNV const&() const
```

Границы Ctags · строки 90744–90747

```
90746 Возвращает *reinterpret_cast<const VkOpticalFlowImageFormatPropertiesNV *>( this )
```

<a id="sym-1966608"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator VkOpticalFlowImageFormatPropertiesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90749 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator VkOpticalFlowImageFormatPropertiesNV&()
```

Границы Ctags · строки 90749–90752

```
90751 Возвращает *reinterpret_cast<VkOpticalFlowImageFormatPropertiesNV *>( this )
```

<a id="sym-1966609"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator VkOpticalFlowImageFormatPropertiesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90754 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator VkOpticalFlowImageFormatPropertiesNV const*() const
```

Границы Ctags · строки 90754–90757

```
90756 Возвращает reinterpret_cast<const VkOpticalFlowImageFormatPropertiesNV *>( this )
```

<a id="sym-1966610"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator VkOpticalFlowImageFormatPropertiesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90759 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator VkOpticalFlowImageFormatPropertiesNV*()
```

Границы Ctags · строки 90759–90762

```
90761 Возвращает reinterpret_cast<VkOpticalFlowImageFormatPropertiesNV *>( this )
```

<a id="sym-1966611"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90765 · function

```
std::tuple<StructureType const &,void * const &,Format const &> VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, format . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 90765–90768

```
90767 Возвращает std::tie( sType, pNext, format )
```

<a id="sym-1966612"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90772 · prototype

```
auto VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator <=>(OpticalFlowImageFormatPropertiesNV const &) const
```

Явное объявление · строки 90772–90772

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966613"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90774 · function

```
bool VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator ==(OpticalFlowImageFormatPropertiesNV const & rhs) const
```

AST · строки 90774–90781

```
90776 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
90777   Возвращает this->reflect() == rhs.reflect()
90778   Ветка препроцессора — # else
90779     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( format == rhs.format )
```

<a id="sym-1966614"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90783 · function

```
bool VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV::operator !=(OpticalFlowImageFormatPropertiesNV const & rhs) const
```

AST · строки 90783–90786

```
90785 Возвращает !operator==( rhs )
```

<a id="sym-1966615"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::OpticalFlowSessionCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90819 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::OpticalFlowSessionCreateInfoNV(uint32_t width_={},uint32_t height_={},Format imageFormat_=Format::eUndefined,Format flowVectorFormat_=Format::eUndefined,Format costFormat_=Format::eUndefined,OpticalFlowGridSizeFlagsNV outputGridSize_={},OpticalFlowGridSizeFlagsNV hintGridSize_={},OpticalFlowPerformanceLevelNV performanceLevel_=OpticalFlowPerformanceLevelNV::eUnknown,OpticalFlowSessionCreateFlagsNV flags_={},void * pNext_=nullptr)
```

Границы Ctags · строки 90819–90840

```
90839 Пустое тело функции.
```

<a id="sym-1966616"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::OpticalFlowSessionCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90842 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::OpticalFlowSessionCreateInfoNV(OpticalFlowSessionCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966617"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::OpticalFlowSessionCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90844 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::OpticalFlowSessionCreateInfoNV(VkOpticalFlowSessionCreateInfoNV const & rhs)
```

AST · строки 90844–90847

```
90845 Инициализирует — : OpticalFlowSessionCreateInfoNV( *reinterpret_cast<OpticalFlowSessionCreateInfoNV const *>( &rhs ) )
90846 Пустое тело функции.
```

<a id="sym-1966618"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90849 · prototype

```
OpticalFlowSessionCreateInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator =(OpticalFlowSessionCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966619"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90852 · function

```
OpticalFlowSessionCreateInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator =(VkOpticalFlowSessionCreateInfoNV const & rhs)
```

Границы Ctags · строки 90852–90856

```
90854 Записывает в *this значение *reinterpret_cast<OpticalFlowSessionCreateInfoNV const *>( &rhs )
90855 Возвращает *this
```

<a id="sym-1966620"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90859 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setPNext(void * pNext_)
```

Границы Ctags · строки 90859–90863

```
90861 Записывает в pNext значение pNext_
90862 Возвращает *this
```

<a id="sym-1966621"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90865 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setPNext(void * pNext_)
```

Границы Ctags · строки 90865–90869

```
90867 Записывает в pNext значение pNext_
90868 Возвращает std::move( *this )
```

<a id="sym-1966622"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90871 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setWidth(uint32_t width_)
```

Границы Ctags · строки 90871–90875

```
90873 Записывает в width значение width_
90874 Возвращает *this
```

<a id="sym-1966623"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90877 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setWidth(uint32_t width_)
```

Границы Ctags · строки 90877–90881

```
90879 Записывает в width значение width_
90880 Возвращает std::move( *this )
```

<a id="sym-1966624"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90883 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setHeight(uint32_t height_)
```

Границы Ctags · строки 90883–90887

```
90885 Записывает в height значение height_
90886 Возвращает *this
```

<a id="sym-1966625"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90889 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setHeight(uint32_t height_)
```

Границы Ctags · строки 90889–90893

```
90891 Записывает в height значение height_
90892 Возвращает std::move( *this )
```

<a id="sym-1966626"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setImageFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90895 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setImageFormat(Format imageFormat_)
```

Границы Ctags · строки 90895–90899

```
90897 Записывает в imageFormat значение imageFormat_
90898 Возвращает *this
```

<a id="sym-1966627"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setImageFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90901 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setImageFormat(Format imageFormat_)
```

Границы Ctags · строки 90901–90905

```
90903 Записывает в imageFormat значение imageFormat_
90904 Возвращает std::move( *this )
```

<a id="sym-1966628"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setFlowVectorFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90907 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setFlowVectorFormat(Format flowVectorFormat_)
```

Границы Ctags · строки 90907–90911

```
90909 Записывает в flowVectorFormat значение flowVectorFormat_
90910 Возвращает *this
```

<a id="sym-1966629"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setFlowVectorFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90913 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setFlowVectorFormat(Format flowVectorFormat_)
```

Границы Ctags · строки 90913–90917

```
90915 Записывает в flowVectorFormat значение flowVectorFormat_
90916 Возвращает std::move( *this )
```

<a id="sym-1966630"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setCostFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90919 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setCostFormat(Format costFormat_)
```

Границы Ctags · строки 90919–90923

```
90921 Записывает в costFormat значение costFormat_
90922 Возвращает *this
```

<a id="sym-1966631"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setCostFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90925 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setCostFormat(Format costFormat_)
```

Границы Ctags · строки 90925–90929

```
90927 Записывает в costFormat значение costFormat_
90928 Возвращает std::move( *this )
```

<a id="sym-1966632"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setOutputGridSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90931 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setOutputGridSize(OpticalFlowGridSizeFlagsNV outputGridSize_)
```

Границы Ctags · строки 90931–90935

```
90933 Записывает в outputGridSize значение outputGridSize_
90934 Возвращает *this
```

<a id="sym-1966633"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setOutputGridSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90937 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setOutputGridSize(OpticalFlowGridSizeFlagsNV outputGridSize_)
```

Границы Ctags · строки 90937–90941

```
90939 Записывает в outputGridSize значение outputGridSize_
90940 Возвращает std::move( *this )
```

<a id="sym-1966634"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setHintGridSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90943 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setHintGridSize(OpticalFlowGridSizeFlagsNV hintGridSize_)
```

Границы Ctags · строки 90943–90947

```
90945 Записывает в hintGridSize значение hintGridSize_
90946 Возвращает *this
```

<a id="sym-1966635"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setHintGridSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90949 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setHintGridSize(OpticalFlowGridSizeFlagsNV hintGridSize_)
```

Границы Ctags · строки 90949–90953

```
90951 Записывает в hintGridSize значение hintGridSize_
90952 Возвращает std::move( *this )
```

<a id="sym-1966636"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setPerformanceLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90955 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setPerformanceLevel(OpticalFlowPerformanceLevelNV performanceLevel_)
```

Границы Ctags · строки 90955–90959

```
90957 Записывает в performanceLevel значение performanceLevel_
90958 Возвращает *this
```

<a id="sym-1966637"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setPerformanceLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90961 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setPerformanceLevel(OpticalFlowPerformanceLevelNV performanceLevel_)
```

Границы Ctags · строки 90961–90965

```
90963 Записывает в performanceLevel значение performanceLevel_
90964 Возвращает std::move( *this )
```

<a id="sym-1966638"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90967 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setFlags(OpticalFlowSessionCreateFlagsNV flags_)
```

Границы Ctags · строки 90967–90971

```
90969 Записывает в flags значение flags_
90970 Возвращает *this
```

<a id="sym-1966639"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90973 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreateInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::setFlags(OpticalFlowSessionCreateFlagsNV flags_)
```

Границы Ctags · строки 90973–90977

```
90975 Записывает в flags значение flags_
90976 Возвращает std::move( *this )
```

<a id="sym-1966640"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator VkOpticalFlowSessionCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90980 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator VkOpticalFlowSessionCreateInfoNV const&() const
```

Границы Ctags · строки 90980–90983

```
90982 Возвращает *reinterpret_cast<const VkOpticalFlowSessionCreateInfoNV *>( this )
```

<a id="sym-1966641"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator VkOpticalFlowSessionCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90985 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator VkOpticalFlowSessionCreateInfoNV&()
```

Границы Ctags · строки 90985–90988

```
90987 Возвращает *reinterpret_cast<VkOpticalFlowSessionCreateInfoNV *>( this )
```

<a id="sym-1966642"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator VkOpticalFlowSessionCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90990 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator VkOpticalFlowSessionCreateInfoNV const*() const
```

Границы Ctags · строки 90990–90993

```
90992 Возвращает reinterpret_cast<const VkOpticalFlowSessionCreateInfoNV *>( this )
```

<a id="sym-1966643"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator VkOpticalFlowSessionCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 90995 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator VkOpticalFlowSessionCreateInfoNV*()
```

Границы Ctags · строки 90995–90998

```
90997 Возвращает reinterpret_cast<VkOpticalFlowSessionCreateInfoNV *>( this )
```

<a id="sym-1966644"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91012 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, width, height, imageFormat, flowVectorFormat, costFormat, outputGridSize, hintGridSize, performanceLevel, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91012–91015

```
91014 Возвращает std::tie( sType, pNext, width, height, imageFormat, flowVectorFormat, costFormat, outputGridSize, hintGridSize, performanceLevel, flags )
```

<a id="sym-1966645"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91019 · prototype

```
auto VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator <=>(OpticalFlowSessionCreateInfoNV const &) const
```

Явное объявление · строки 91019–91019

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966646"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91021 · function

```
bool VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator ==(OpticalFlowSessionCreateInfoNV const & rhs) const
```

AST · строки 91021–91030

```
91023 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
91024   Возвращает this->reflect() == rhs.reflect()
91025   Ветка препроцессора — # else
91026     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( width == rhs.width ) && ( height == rhs.height ) && ( imageFormat == rhs.imageFormat ) && ( flowVectorFormat == rhs.flowVectorFormat ) && ( costFormat == rhs.costFormat ) && ( outputGridSize == rhs.outputGridSize ) && ( hintGridSize == rhs.hintGridSize ) && ( performanceLevel == rhs.performanceLevel ) && ( flags == rhs.flags )
```

<a id="sym-1966647"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91032 · function

```
bool VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV::operator !=(OpticalFlowSessionCreateInfoNV const & rhs) const
```

AST · строки 91032–91035

```
91034 Возвращает !operator==( rhs )
```

<a id="sym-1966648"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::OpticalFlowSessionCreatePrivateDataInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91076 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::OpticalFlowSessionCreatePrivateDataInfoNV(uint32_t id_={},uint32_t size_={},const void * pPrivateData_={},void * pNext_=nullptr)
```

Границы Ctags · строки 91076–91085

```
91084 Пустое тело функции.
```

<a id="sym-1966649"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::OpticalFlowSessionCreatePrivateDataInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91087 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::OpticalFlowSessionCreatePrivateDataInfoNV(OpticalFlowSessionCreatePrivateDataInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966650"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::OpticalFlowSessionCreatePrivateDataInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91089 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::OpticalFlowSessionCreatePrivateDataInfoNV(VkOpticalFlowSessionCreatePrivateDataInfoNV const & rhs)
```

AST · строки 91089–91092

```
91090 Инициализирует — : OpticalFlowSessionCreatePrivateDataInfoNV( *reinterpret_cast<OpticalFlowSessionCreatePrivateDataInfoNV const *>( &rhs ) )
91091 Пустое тело функции.
```

<a id="sym-1966651"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91094 · prototype

```
OpticalFlowSessionCreatePrivateDataInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator =(OpticalFlowSessionCreatePrivateDataInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966652"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91097 · function

```
OpticalFlowSessionCreatePrivateDataInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator =(VkOpticalFlowSessionCreatePrivateDataInfoNV const & rhs)
```

Границы Ctags · строки 91097–91101

```
91099 Записывает в *this значение *reinterpret_cast<OpticalFlowSessionCreatePrivateDataInfoNV const *>( &rhs )
91100 Возвращает *this
```

<a id="sym-1966653"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91104 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreatePrivateDataInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::setPNext(void * pNext_)
```

Границы Ctags · строки 91104–91108

```
91106 Записывает в pNext значение pNext_
91107 Возвращает *this
```

<a id="sym-1966654"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91110 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreatePrivateDataInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::setPNext(void * pNext_)
```

Границы Ctags · строки 91110–91114

```
91112 Записывает в pNext значение pNext_
91113 Возвращает std::move( *this )
```

<a id="sym-1966655"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::setId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91116 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreatePrivateDataInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::setId(uint32_t id_)
```

Границы Ctags · строки 91116–91120

```
91118 Записывает в id значение id_
91119 Возвращает *this
```

<a id="sym-1966656"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::setId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91122 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreatePrivateDataInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::setId(uint32_t id_)
```

Границы Ctags · строки 91122–91126

```
91124 Записывает в id значение id_
91125 Возвращает std::move( *this )
```

<a id="sym-1966657"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91128 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreatePrivateDataInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::setSize(uint32_t size_)
```

Границы Ctags · строки 91128–91132

```
91130 Записывает в size значение size_
91131 Возвращает *this
```

<a id="sym-1966658"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91134 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreatePrivateDataInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::setSize(uint32_t size_)
```

Границы Ctags · строки 91134–91138

```
91136 Записывает в size значение size_
91137 Возвращает std::move( *this )
```

<a id="sym-1966659"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::setPPrivateData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91140 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreatePrivateDataInfoNV & VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::setPPrivateData(const void * pPrivateData_)
```

Границы Ctags · строки 91140–91144

```
91142 Записывает в pPrivateData значение pPrivateData_
91143 Возвращает *this
```

<a id="sym-1966660"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::setPPrivateData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91146 · function

```
VULKAN_HPP_CONSTEXPR_14 OpticalFlowSessionCreatePrivateDataInfoNV && VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::setPPrivateData(const void * pPrivateData_)
```

Границы Ctags · строки 91146–91150

```
91148 Записывает в pPrivateData значение pPrivateData_
91149 Возвращает std::move( *this )
```

<a id="sym-1966661"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator VkOpticalFlowSessionCreatePrivateDataInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91153 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator VkOpticalFlowSessionCreatePrivateDataInfoNV const&() const
```

Границы Ctags · строки 91153–91156

```
91155 Возвращает *reinterpret_cast<const VkOpticalFlowSessionCreatePrivateDataInfoNV *>( this )
```

<a id="sym-1966662"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator VkOpticalFlowSessionCreatePrivateDataInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91158 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator VkOpticalFlowSessionCreatePrivateDataInfoNV&()
```

Границы Ctags · строки 91158–91161

```
91160 Возвращает *reinterpret_cast<VkOpticalFlowSessionCreatePrivateDataInfoNV *>( this )
```

<a id="sym-1966663"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator VkOpticalFlowSessionCreatePrivateDataInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91163 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator VkOpticalFlowSessionCreatePrivateDataInfoNV const*() const
```

Границы Ctags · строки 91163–91166

```
91165 Возвращает reinterpret_cast<const VkOpticalFlowSessionCreatePrivateDataInfoNV *>( this )
```

<a id="sym-1966664"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator VkOpticalFlowSessionCreatePrivateDataInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91168 · function

```
VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator VkOpticalFlowSessionCreatePrivateDataInfoNV*()
```

Границы Ctags · строки 91168–91171

```
91170 Возвращает reinterpret_cast<VkOpticalFlowSessionCreatePrivateDataInfoNV *>( this )
```

<a id="sym-1966665"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91174 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,uint32_t const &,const void * const &> VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, id, size, pPrivateData . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91174–91177

```
91176 Возвращает std::tie( sType, pNext, id, size, pPrivateData )
```

<a id="sym-1966666"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91181 · prototype

```
auto VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator <=>(OpticalFlowSessionCreatePrivateDataInfoNV const &) const
```

Явное объявление · строки 91181–91181

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966667"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91183 · function

```
bool VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator ==(OpticalFlowSessionCreatePrivateDataInfoNV const & rhs) const
```

AST · строки 91183–91190

```
91185 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
91186   Возвращает this->reflect() == rhs.reflect()
91187   Ветка препроцессора — # else
91188     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( id == rhs.id ) && ( size == rhs.size ) && ( pPrivateData == rhs.pPrivateData )
```

<a id="sym-1966668"></a>

## VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91192 · function

```
bool VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV::operator !=(OpticalFlowSessionCreatePrivateDataInfoNV const & rhs) const
```

AST · строки 91192–91195

```
91194 Возвращает !operator==( rhs )
```

<a id="sym-1966669"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::OutOfBandQueueTypeInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91229 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::OutOfBandQueueTypeInfoNV(OutOfBandQueueTypeNV queueType_=OutOfBandQueueTypeNV::eRender,const void * pNext_=nullptr)
```

Границы Ctags · строки 91229–91234

```
91233 Пустое тело функции.
```

<a id="sym-1966670"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::OutOfBandQueueTypeInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91236 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::OutOfBandQueueTypeInfoNV(OutOfBandQueueTypeInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966671"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::OutOfBandQueueTypeInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91238 · function

```
VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::OutOfBandQueueTypeInfoNV(VkOutOfBandQueueTypeInfoNV const & rhs)
```

AST · строки 91238–91241

```
91239 Инициализирует — : OutOfBandQueueTypeInfoNV( *reinterpret_cast<OutOfBandQueueTypeInfoNV const *>( &rhs ) )
91240 Пустое тело функции.
```

<a id="sym-1966672"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91243 · prototype

```
OutOfBandQueueTypeInfoNV & VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator =(OutOfBandQueueTypeInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966673"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91246 · function

```
OutOfBandQueueTypeInfoNV & VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator =(VkOutOfBandQueueTypeInfoNV const & rhs)
```

Границы Ctags · строки 91246–91250

```
91248 Записывает в *this значение *reinterpret_cast<OutOfBandQueueTypeInfoNV const *>( &rhs )
91249 Возвращает *this
```

<a id="sym-1966674"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91253 · function

```
VULKAN_HPP_CONSTEXPR_14 OutOfBandQueueTypeInfoNV & VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 91253–91257

```
91255 Записывает в pNext значение pNext_
91256 Возвращает *this
```

<a id="sym-1966675"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91259 · function

```
VULKAN_HPP_CONSTEXPR_14 OutOfBandQueueTypeInfoNV && VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 91259–91263

```
91261 Записывает в pNext значение pNext_
91262 Возвращает std::move( *this )
```

<a id="sym-1966676"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::setQueueType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91265 · function

```
VULKAN_HPP_CONSTEXPR_14 OutOfBandQueueTypeInfoNV & VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::setQueueType(OutOfBandQueueTypeNV queueType_)
```

Границы Ctags · строки 91265–91269

```
91267 Записывает в queueType значение queueType_
91268 Возвращает *this
```

<a id="sym-1966677"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::setQueueType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91271 · function

```
VULKAN_HPP_CONSTEXPR_14 OutOfBandQueueTypeInfoNV && VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::setQueueType(OutOfBandQueueTypeNV queueType_)
```

Границы Ctags · строки 91271–91275

```
91273 Записывает в queueType значение queueType_
91274 Возвращает std::move( *this )
```

<a id="sym-1966678"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator VkOutOfBandQueueTypeInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91278 · function

```
VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator VkOutOfBandQueueTypeInfoNV const&() const
```

Границы Ctags · строки 91278–91281

```
91280 Возвращает *reinterpret_cast<const VkOutOfBandQueueTypeInfoNV *>( this )
```

<a id="sym-1966679"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator VkOutOfBandQueueTypeInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91283 · function

```
VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator VkOutOfBandQueueTypeInfoNV&()
```

Границы Ctags · строки 91283–91286

```
91285 Возвращает *reinterpret_cast<VkOutOfBandQueueTypeInfoNV *>( this )
```

<a id="sym-1966680"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator VkOutOfBandQueueTypeInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91288 · function

```
VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator VkOutOfBandQueueTypeInfoNV const*() const
```

Границы Ctags · строки 91288–91291

```
91290 Возвращает reinterpret_cast<const VkOutOfBandQueueTypeInfoNV *>( this )
```

<a id="sym-1966681"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator VkOutOfBandQueueTypeInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91293 · function

```
VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator VkOutOfBandQueueTypeInfoNV*()
```

Границы Ctags · строки 91293–91296

```
91295 Возвращает reinterpret_cast<VkOutOfBandQueueTypeInfoNV *>( this )
```

<a id="sym-1966682"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91299 · function

```
std::tuple<StructureType const &,const void * const &,OutOfBandQueueTypeNV const &> VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, queueType . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91299–91302

```
91301 Возвращает std::tie( sType, pNext, queueType )
```

<a id="sym-1966683"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91306 · prototype

```
auto VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator <=>(OutOfBandQueueTypeInfoNV const &) const
```

Явное объявление · строки 91306–91306

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966684"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91308 · function

```
bool VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator ==(OutOfBandQueueTypeInfoNV const & rhs) const
```

AST · строки 91308–91315

```
91310 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
91311   Возвращает this->reflect() == rhs.reflect()
91312   Ветка препроцессора — # else
91313     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( queueType == rhs.queueType )
```

<a id="sym-1966685"></a>

## VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91317 · function

```
bool VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV::operator !=(OutOfBandQueueTypeInfoNV const & rhs) const
```

AST · строки 91317–91320

```
91319 Возвращает !operator==( rhs )
```

<a id="sym-1966686"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::PartitionedAccelerationStructureFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91353 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::PartitionedAccelerationStructureFlagsNV(Bool32 enablePartitionTranslation_={},void * pNext_=nullptr)
```

Границы Ctags · строки 91353–91357

```
91356 Пустое тело функции.
```

<a id="sym-1966687"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::PartitionedAccelerationStructureFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91359 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::PartitionedAccelerationStructureFlagsNV(PartitionedAccelerationStructureFlagsNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966688"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::PartitionedAccelerationStructureFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91361 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::PartitionedAccelerationStructureFlagsNV(VkPartitionedAccelerationStructureFlagsNV const & rhs)
```

AST · строки 91361–91364

```
91362 Инициализирует — : PartitionedAccelerationStructureFlagsNV( *reinterpret_cast<PartitionedAccelerationStructureFlagsNV const *>( &rhs ) )
91363 Пустое тело функции.
```

<a id="sym-1966689"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91366 · prototype

```
PartitionedAccelerationStructureFlagsNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator =(PartitionedAccelerationStructureFlagsNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966690"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91369 · function

```
PartitionedAccelerationStructureFlagsNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator =(VkPartitionedAccelerationStructureFlagsNV const & rhs)
```

Границы Ctags · строки 91369–91373

```
91371 Записывает в *this значение *reinterpret_cast<PartitionedAccelerationStructureFlagsNV const *>( &rhs )
91372 Возвращает *this
```

<a id="sym-1966691"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91376 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureFlagsNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::setPNext(void * pNext_)
```

Границы Ctags · строки 91376–91380

```
91378 Записывает в pNext значение pNext_
91379 Возвращает *this
```

<a id="sym-1966692"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91382 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureFlagsNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::setPNext(void * pNext_)
```

Границы Ctags · строки 91382–91386

```
91384 Записывает в pNext значение pNext_
91385 Возвращает std::move( *this )
```

<a id="sym-1966693"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::setEnablePartitionTranslation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91388 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureFlagsNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::setEnablePartitionTranslation(Bool32 enablePartitionTranslation_)
```

Границы Ctags · строки 91388–91392

```
91390 Записывает в enablePartitionTranslation значение enablePartitionTranslation_
91391 Возвращает *this
```

<a id="sym-1966694"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::setEnablePartitionTranslation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91394 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureFlagsNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::setEnablePartitionTranslation(Bool32 enablePartitionTranslation_)
```

Границы Ctags · строки 91394–91399

```
91397 Записывает в enablePartitionTranslation значение enablePartitionTranslation_
91398 Возвращает std::move( *this )
```

<a id="sym-1966695"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator VkPartitionedAccelerationStructureFlagsNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91402 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator VkPartitionedAccelerationStructureFlagsNV const&() const
```

Границы Ctags · строки 91402–91405

```
91404 Возвращает *reinterpret_cast<const VkPartitionedAccelerationStructureFlagsNV *>( this )
```

<a id="sym-1966696"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator VkPartitionedAccelerationStructureFlagsNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91407 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator VkPartitionedAccelerationStructureFlagsNV&()
```

Границы Ctags · строки 91407–91410

```
91409 Возвращает *reinterpret_cast<VkPartitionedAccelerationStructureFlagsNV *>( this )
```

<a id="sym-1966697"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator VkPartitionedAccelerationStructureFlagsNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91412 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator VkPartitionedAccelerationStructureFlagsNV const*() const
```

Границы Ctags · строки 91412–91415

```
91414 Возвращает reinterpret_cast<const VkPartitionedAccelerationStructureFlagsNV *>( this )
```

<a id="sym-1966698"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator VkPartitionedAccelerationStructureFlagsNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91417 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator VkPartitionedAccelerationStructureFlagsNV*()
```

Границы Ctags · строки 91417–91420

```
91419 Возвращает reinterpret_cast<VkPartitionedAccelerationStructureFlagsNV *>( this )
```

<a id="sym-1966699"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91423 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, enablePartitionTranslation . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91423–91426

```
91425 Возвращает std::tie( sType, pNext, enablePartitionTranslation )
```

<a id="sym-1966700"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91430 · prototype

```
auto VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator <=>(PartitionedAccelerationStructureFlagsNV const &) const
```

Явное объявление · строки 91430–91430

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966701"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91432 · function

```
bool VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator ==(PartitionedAccelerationStructureFlagsNV const & rhs) const
```

AST · строки 91432–91439

```
91434 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
91435   Возвращает this->reflect() == rhs.reflect()
91436   Ветка препроцессора — # else
91437     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( enablePartitionTranslation == rhs.enablePartitionTranslation )
```

<a id="sym-1966702"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91441 · function

```
bool VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV::operator !=(PartitionedAccelerationStructureFlagsNV const & rhs) const
```

AST · строки 91441–91444

```
91443 Возвращает !operator==( rhs )
```

<a id="sym-1966703"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::PartitionedAccelerationStructureUpdateInstanceDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91474 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::PartitionedAccelerationStructureUpdateInstanceDataNV(uint32_t instanceIndex_={},uint32_t instanceContributionToHitGroupIndex_={},DeviceAddress accelerationStructure_={} )
```

Границы Ctags · строки 91474–91481

```
91480 Пустое тело функции.
```

<a id="sym-1966704"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::PartitionedAccelerationStructureUpdateInstanceDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91484 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::PartitionedAccelerationStructureUpdateInstanceDataNV(PartitionedAccelerationStructureUpdateInstanceDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966705"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::PartitionedAccelerationStructureUpdateInstanceDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91486 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::PartitionedAccelerationStructureUpdateInstanceDataNV(VkPartitionedAccelerationStructureUpdateInstanceDataNV const & rhs)
```

AST · строки 91486–91489

```
91487 Инициализирует — : PartitionedAccelerationStructureUpdateInstanceDataNV( *reinterpret_cast<PartitionedAccelerationStructureUpdateInstanceDataNV const *>( &rhs ) )
91488 Пустое тело функции.
```

<a id="sym-1966706"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91492 · prototype

```
PartitionedAccelerationStructureUpdateInstanceDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator =(PartitionedAccelerationStructureUpdateInstanceDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966707"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91495 · function

```
PartitionedAccelerationStructureUpdateInstanceDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator =(VkPartitionedAccelerationStructureUpdateInstanceDataNV const & rhs)
```

Границы Ctags · строки 91495–91499

```
91497 Записывает в *this значение *reinterpret_cast<PartitionedAccelerationStructureUpdateInstanceDataNV const *>( &rhs )
91498 Возвращает *this
```

<a id="sym-1966708"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::setInstanceIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91502 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureUpdateInstanceDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::setInstanceIndex(uint32_t instanceIndex_)
```

Границы Ctags · строки 91502–91506

```
91504 Записывает в instanceIndex значение instanceIndex_
91505 Возвращает *this
```

<a id="sym-1966709"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::setInstanceIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91508 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureUpdateInstanceDataNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::setInstanceIndex(uint32_t instanceIndex_)
```

Границы Ctags · строки 91508–91512

```
91510 Записывает в instanceIndex значение instanceIndex_
91511 Возвращает std::move( *this )
```

<a id="sym-1966710"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::setInstanceContributionToHitGroupIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91515 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureUpdateInstanceDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::setInstanceContributionToHitGroupIndex(uint32_t instanceContributionToHitGroupIndex_)
```

AST · строки 91515–91520

```
91518 Записывает в instanceContributionToHitGroupIndex значение instanceContributionToHitGroupIndex_
91519 Возвращает *this
```

<a id="sym-1966711"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::setInstanceContributionToHitGroupIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91523 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureUpdateInstanceDataNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::setInstanceContributionToHitGroupIndex(uint32_t instanceContributionToHitGroupIndex_)
```

AST · строки 91523–91528

```
91526 Записывает в instanceContributionToHitGroupIndex значение instanceContributionToHitGroupIndex_
91527 Возвращает std::move( *this )
```

<a id="sym-1966712"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::setAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91530 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureUpdateInstanceDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::setAccelerationStructure(DeviceAddress accelerationStructure_)
```

Границы Ctags · строки 91530–91535

```
91533 Записывает в accelerationStructure значение accelerationStructure_
91534 Возвращает *this
```

<a id="sym-1966713"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::setAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91537 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureUpdateInstanceDataNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::setAccelerationStructure(DeviceAddress accelerationStructure_)
```

Границы Ctags · строки 91537–91542

```
91540 Записывает в accelerationStructure значение accelerationStructure_
91541 Возвращает std::move( *this )
```

<a id="sym-1966714"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator VkPartitionedAccelerationStructureUpdateInstanceDataNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91545 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator VkPartitionedAccelerationStructureUpdateInstanceDataNV const&() const
```

Границы Ctags · строки 91545–91548

```
91547 Возвращает *reinterpret_cast<const VkPartitionedAccelerationStructureUpdateInstanceDataNV *>( this )
```

<a id="sym-1966715"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator VkPartitionedAccelerationStructureUpdateInstanceDataNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91550 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator VkPartitionedAccelerationStructureUpdateInstanceDataNV&()
```

Границы Ctags · строки 91550–91553

```
91552 Возвращает *reinterpret_cast<VkPartitionedAccelerationStructureUpdateInstanceDataNV *>( this )
```

<a id="sym-1966716"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator VkPartitionedAccelerationStructureUpdateInstanceDataNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91555 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator VkPartitionedAccelerationStructureUpdateInstanceDataNV const*() const
```

Границы Ctags · строки 91555–91558

```
91557 Возвращает reinterpret_cast<const VkPartitionedAccelerationStructureUpdateInstanceDataNV *>( this )
```

<a id="sym-1966717"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator VkPartitionedAccelerationStructureUpdateInstanceDataNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91560 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator VkPartitionedAccelerationStructureUpdateInstanceDataNV*()
```

Границы Ctags · строки 91560–91563

```
91562 Возвращает reinterpret_cast<VkPartitionedAccelerationStructureUpdateInstanceDataNV *>( this )
```

<a id="sym-1966718"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91566 · function

```
std::tuple<uint32_t const &,uint32_t const &,DeviceAddress const &> VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::reflect() const
```

Возвращает результат std::tie с аргументами  instanceIndex, instanceContributionToHitGroupIndex, accelerationStructure . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91566–91569

```
91568 Возвращает std::tie( instanceIndex, instanceContributionToHitGroupIndex, accelerationStructure )
```

<a id="sym-1966719"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91573 · prototype

```
auto VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator <=>(PartitionedAccelerationStructureUpdateInstanceDataNV const &) const
```

Явное объявление · строки 91573–91573

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966720"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91575 · function

```
bool VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator ==(PartitionedAccelerationStructureUpdateInstanceDataNV const & rhs) const
```

AST · строки 91575–91583

```
91577 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
91578   Возвращает this->reflect() == rhs.reflect()
91579   Ветка препроцессора — # else
91580     Возвращает ( instanceIndex == rhs.instanceIndex ) && ( instanceContributionToHitGroupIndex == rhs.instanceContributionToHitGroupIndex ) && ( accelerationStructure == rhs.accelerationStructure )
```

<a id="sym-1966721"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91585 · function

```
bool VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV::operator !=(PartitionedAccelerationStructureUpdateInstanceDataNV const & rhs) const
```

AST · строки 91585–91588

```
91587 Возвращает !operator==( rhs )
```

<a id="sym-1966722"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::PartitionedAccelerationStructureWriteInstanceDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91612 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::PartitionedAccelerationStructureWriteInstanceDataNV(TransformMatrixKHR transform_={},std::array<float,6> const & explicitAABB_={},uint32_t instanceID_={},uint32_t instanceMask_={},uint32_t instanceContributionToHitGroupIndex_={},PartitionedAccelerationStructureInstanceFlagsNV instanceFlags_={},uint32_t instanceIndex_={},uint32_t partitionIndex_={},DeviceAddress accelerationStructure_={} )
```

Границы Ctags · строки 91612–91631

```
91630 Пустое тело функции.
```

<a id="sym-1966723"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::PartitionedAccelerationStructureWriteInstanceDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91634 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::PartitionedAccelerationStructureWriteInstanceDataNV(PartitionedAccelerationStructureWriteInstanceDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966724"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::PartitionedAccelerationStructureWriteInstanceDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91636 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::PartitionedAccelerationStructureWriteInstanceDataNV(VkPartitionedAccelerationStructureWriteInstanceDataNV const & rhs)
```

AST · строки 91636–91639

```
91637 Инициализирует — : PartitionedAccelerationStructureWriteInstanceDataNV( *reinterpret_cast<PartitionedAccelerationStructureWriteInstanceDataNV const *>( &rhs ) )
91638 Пустое тело функции.
```

<a id="sym-1966725"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91642 · prototype

```
PartitionedAccelerationStructureWriteInstanceDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator =(PartitionedAccelerationStructureWriteInstanceDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966726"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91645 · function

```
PartitionedAccelerationStructureWriteInstanceDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator =(VkPartitionedAccelerationStructureWriteInstanceDataNV const & rhs)
```

Границы Ctags · строки 91645–91649

```
91647 Записывает в *this значение *reinterpret_cast<PartitionedAccelerationStructureWriteInstanceDataNV const *>( &rhs )
91648 Возвращает *this
```

<a id="sym-1966727"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setTransform

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91652 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setTransform(TransformMatrixKHR const & transform_)
```

Границы Ctags · строки 91652–91656

```
91654 Записывает в transform значение transform_
91655 Возвращает *this
```

<a id="sym-1966728"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setTransform

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91658 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setTransform(TransformMatrixKHR const & transform_)
```

Границы Ctags · строки 91658–91662

```
91660 Записывает в transform значение transform_
91661 Возвращает std::move( *this )
```

<a id="sym-1966729"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setExplicitAABB

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91664 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setExplicitAABB(std::array<float,6> explicitAABB_)
```

Границы Ctags · строки 91664–91668

```
91666 Записывает в explicitAABB значение explicitAABB_
91667 Возвращает *this
```

<a id="sym-1966730"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setExplicitAABB

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91670 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setExplicitAABB(std::array<float,6> explicitAABB_)
```

Границы Ctags · строки 91670–91674

```
91672 Записывает в explicitAABB значение explicitAABB_
91673 Возвращает std::move( *this )
```

<a id="sym-1966731"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91676 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceID(uint32_t instanceID_)
```

Границы Ctags · строки 91676–91680

```
91678 Записывает в instanceID значение instanceID_
91679 Возвращает *this
```

<a id="sym-1966732"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91682 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceID(uint32_t instanceID_)
```

Границы Ctags · строки 91682–91686

```
91684 Записывает в instanceID значение instanceID_
91685 Возвращает std::move( *this )
```

<a id="sym-1966733"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91688 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceMask(uint32_t instanceMask_)
```

Границы Ctags · строки 91688–91692

```
91690 Записывает в instanceMask значение instanceMask_
91691 Возвращает *this
```

<a id="sym-1966734"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91694 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceMask(uint32_t instanceMask_)
```

Границы Ctags · строки 91694–91698

```
91696 Записывает в instanceMask значение instanceMask_
91697 Возвращает std::move( *this )
```

<a id="sym-1966735"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceContributionToHitGroupIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91701 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceContributionToHitGroupIndex(uint32_t instanceContributionToHitGroupIndex_)
```

AST · строки 91701–91706

```
91704 Записывает в instanceContributionToHitGroupIndex значение instanceContributionToHitGroupIndex_
91705 Возвращает *this
```

<a id="sym-1966736"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceContributionToHitGroupIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91709 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceContributionToHitGroupIndex(uint32_t instanceContributionToHitGroupIndex_)
```

AST · строки 91709–91714

```
91712 Записывает в instanceContributionToHitGroupIndex значение instanceContributionToHitGroupIndex_
91713 Возвращает std::move( *this )
```

<a id="sym-1966737"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91717 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceFlags(PartitionedAccelerationStructureInstanceFlagsNV instanceFlags_)
```

AST · строки 91717–91722

```
91720 Записывает в instanceFlags значение instanceFlags_
91721 Возвращает *this
```

<a id="sym-1966738"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91725 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceFlags(PartitionedAccelerationStructureInstanceFlagsNV instanceFlags_)
```

AST · строки 91725–91730

```
91728 Записывает в instanceFlags значение instanceFlags_
91729 Возвращает std::move( *this )
```

<a id="sym-1966739"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91732 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceIndex(uint32_t instanceIndex_)
```

Границы Ctags · строки 91732–91736

```
91734 Записывает в instanceIndex значение instanceIndex_
91735 Возвращает *this
```

<a id="sym-1966740"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91738 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setInstanceIndex(uint32_t instanceIndex_)
```

Границы Ctags · строки 91738–91742

```
91740 Записывает в instanceIndex значение instanceIndex_
91741 Возвращает std::move( *this )
```

<a id="sym-1966741"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setPartitionIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91744 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setPartitionIndex(uint32_t partitionIndex_)
```

Границы Ctags · строки 91744–91748

```
91746 Записывает в partitionIndex значение partitionIndex_
91747 Возвращает *this
```

<a id="sym-1966742"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setPartitionIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91750 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setPartitionIndex(uint32_t partitionIndex_)
```

Границы Ctags · строки 91750–91754

```
91752 Записывает в partitionIndex значение partitionIndex_
91753 Возвращает std::move( *this )
```

<a id="sym-1966743"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91756 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setAccelerationStructure(DeviceAddress accelerationStructure_)
```

Границы Ctags · строки 91756–91761

```
91759 Записывает в accelerationStructure значение accelerationStructure_
91760 Возвращает *this
```

<a id="sym-1966744"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91763 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWriteInstanceDataNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::setAccelerationStructure(DeviceAddress accelerationStructure_)
```

Границы Ctags · строки 91763–91768

```
91766 Записывает в accelerationStructure значение accelerationStructure_
91767 Возвращает std::move( *this )
```

<a id="sym-1966745"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator VkPartitionedAccelerationStructureWriteInstanceDataNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91771 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator VkPartitionedAccelerationStructureWriteInstanceDataNV const&() const
```

Границы Ctags · строки 91771–91774

```
91773 Возвращает *reinterpret_cast<const VkPartitionedAccelerationStructureWriteInstanceDataNV *>( this )
```

<a id="sym-1966746"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator VkPartitionedAccelerationStructureWriteInstanceDataNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91776 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator VkPartitionedAccelerationStructureWriteInstanceDataNV&()
```

Границы Ctags · строки 91776–91779

```
91778 Возвращает *reinterpret_cast<VkPartitionedAccelerationStructureWriteInstanceDataNV *>( this )
```

<a id="sym-1966747"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator VkPartitionedAccelerationStructureWriteInstanceDataNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91781 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator VkPartitionedAccelerationStructureWriteInstanceDataNV const*() const
```

Границы Ctags · строки 91781–91784

```
91783 Возвращает reinterpret_cast<const VkPartitionedAccelerationStructureWriteInstanceDataNV *>( this )
```

<a id="sym-1966748"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator VkPartitionedAccelerationStructureWriteInstanceDataNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91786 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator VkPartitionedAccelerationStructureWriteInstanceDataNV*()
```

Границы Ctags · строки 91786–91789

```
91788 Возвращает reinterpret_cast<VkPartitionedAccelerationStructureWriteInstanceDataNV *>( this )
```

<a id="sym-1966749"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91801 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::reflect() const
```

Возвращает результат std::tie с аргументами  transform, explicitAABB, instanceID, instanceMask, instanceContributionToHitGroupIndex, instanceFlags, instanceIndex, partitionIndex, accelerationStructure . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91801–91812

```
91803 Возвращает std::tie( transform, explicitAABB, instanceID, instanceMask, instanceContributionToHitGroupIndex, instanceFlags, instanceIndex, partitionIndex, accelerationStructure )
```

<a id="sym-1966750"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91816 · prototype

```
auto VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator <=>(PartitionedAccelerationStructureWriteInstanceDataNV const &) const
```

Явное объявление · строки 91816–91816

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966751"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91818 · function

```
bool VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator ==(PartitionedAccelerationStructureWriteInstanceDataNV const & rhs) const
```

AST · строки 91818–91828

```
91820 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
91821   Возвращает this->reflect() == rhs.reflect()
91822   Ветка препроцессора — # else
91823     Возвращает ( transform == rhs.transform ) && ( explicitAABB == rhs.explicitAABB ) && ( instanceID == rhs.instanceID ) && ( instanceMask == rhs.instanceMask ) && ( instanceContributionToHitGroupIndex == rhs.instanceContributionToHitGroupIndex ) && ( instanceFlags == rhs.instanceFlags ) && ( instanceIndex == rhs.instanceIndex ) && ( partitionIndex == rhs.partitionIndex ) && ( accelerationStructure == rhs.accelerationStructure )
```

<a id="sym-1966752"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91830 · function

```
bool VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV::operator !=(PartitionedAccelerationStructureWriteInstanceDataNV const & rhs) const
```

AST · строки 91830–91833

```
91832 Возвращает !operator==( rhs )
```

<a id="sym-1966753"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::PartitionedAccelerationStructureWritePartitionTranslationDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91864 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::PartitionedAccelerationStructureWritePartitionTranslationDataNV(uint32_t partitionIndex_={},std::array<float,3> const & partitionTranslation_={} )
```

AST · строки 91864–91869

```
91866 Инициализирует — : partitionIndex{ partitionIndex_ } , partitionTranslation{ partitionTranslation_ }
91868 Пустое тело функции.
```

<a id="sym-1966754"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::PartitionedAccelerationStructureWritePartitionTranslationDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91871 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::PartitionedAccelerationStructureWritePartitionTranslationDataNV(PartitionedAccelerationStructureWritePartitionTranslationDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966755"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::PartitionedAccelerationStructureWritePartitionTranslationDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91874 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::PartitionedAccelerationStructureWritePartitionTranslationDataNV(VkPartitionedAccelerationStructureWritePartitionTranslationDataNV const & rhs)
```

AST · строки 91874–91879

```
91876 Инициализирует — : PartitionedAccelerationStructureWritePartitionTranslationDataNV( *reinterpret_cast<PartitionedAccelerationStructureWritePartitionTranslationDataNV const *>( &rhs ) )
91878 Пустое тело функции.
```

<a id="sym-1966756"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91882 · prototype

```
PartitionedAccelerationStructureWritePartitionTranslationDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator =(PartitionedAccelerationStructureWritePartitionTranslationDataNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966757"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91886 · function

```
PartitionedAccelerationStructureWritePartitionTranslationDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator =(VkPartitionedAccelerationStructureWritePartitionTranslationDataNV const & rhs)
```

AST · строки 91886–91890

```
91888 Записывает в *this значение *reinterpret_cast<PartitionedAccelerationStructureWritePartitionTranslationDataNV const *>( &rhs )
91889 Возвращает *this
```

<a id="sym-1966758"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::setPartitionIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91893 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWritePartitionTranslationDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::setPartitionIndex(uint32_t partitionIndex_)
```

Границы Ctags · строки 91893–91898

```
91896 Записывает в partitionIndex значение partitionIndex_
91897 Возвращает *this
```

<a id="sym-1966759"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::setPartitionIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91900 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWritePartitionTranslationDataNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::setPartitionIndex(uint32_t partitionIndex_)
```

Границы Ctags · строки 91900–91905

```
91903 Записывает в partitionIndex значение partitionIndex_
91904 Возвращает std::move( *this )
```

<a id="sym-1966760"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::setPartitionTranslation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91908 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWritePartitionTranslationDataNV & VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::setPartitionTranslation(std::array<float,3> partitionTranslation_)
```

AST · строки 91908–91913

```
91911 Записывает в partitionTranslation значение partitionTranslation_
91912 Возвращает *this
```

<a id="sym-1966761"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::setPartitionTranslation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91916 · function

```
VULKAN_HPP_CONSTEXPR_14 PartitionedAccelerationStructureWritePartitionTranslationDataNV && VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::setPartitionTranslation(std::array<float,3> partitionTranslation_)
```

AST · строки 91916–91921

```
91919 Записывает в partitionTranslation значение partitionTranslation_
91920 Возвращает std::move( *this )
```

<a id="sym-1966762"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator VkPartitionedAccelerationStructureWritePartitionTranslationDataNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91924 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator VkPartitionedAccelerationStructureWritePartitionTranslationDataNV const&() const
```

Границы Ctags · строки 91924–91927

```
91926 Возвращает *reinterpret_cast<const VkPartitionedAccelerationStructureWritePartitionTranslationDataNV *>( this )
```

<a id="sym-1966763"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator VkPartitionedAccelerationStructureWritePartitionTranslationDataNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91929 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator VkPartitionedAccelerationStructureWritePartitionTranslationDataNV&()
```

Границы Ctags · строки 91929–91932

```
91931 Возвращает *reinterpret_cast<VkPartitionedAccelerationStructureWritePartitionTranslationDataNV *>( this )
```

<a id="sym-1966764"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator VkPartitionedAccelerationStructureWritePartitionTranslationDataNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91934 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator VkPartitionedAccelerationStructureWritePartitionTranslationDataNV const*() const
```

Границы Ctags · строки 91934–91937

```
91936 Возвращает reinterpret_cast<const VkPartitionedAccelerationStructureWritePartitionTranslationDataNV *>( this )
```

<a id="sym-1966765"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator VkPartitionedAccelerationStructureWritePartitionTranslationDataNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91939 · function

```
VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator VkPartitionedAccelerationStructureWritePartitionTranslationDataNV*()
```

Границы Ctags · строки 91939–91942

```
91941 Возвращает reinterpret_cast<VkPartitionedAccelerationStructureWritePartitionTranslationDataNV *>( this )
```

<a id="sym-1966766"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91945 · function

```
std::tuple<uint32_t const &,ArrayWrapper1D<float,3> const &> VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::reflect() const
```

Возвращает результат std::tie с аргументами  partitionIndex, partitionTranslation . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91945–91948

```
91947 Возвращает std::tie( partitionIndex, partitionTranslation )
```

<a id="sym-1966767"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91952 · prototype

```
auto VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator <=>(PartitionedAccelerationStructureWritePartitionTranslationDataNV const &) const
```

Явное объявление · строки 91952–91952

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966768"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91954 · function

```
bool VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator ==(PartitionedAccelerationStructureWritePartitionTranslationDataNV const & rhs) const
```

AST · строки 91954–91961

```
91956 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
91957   Возвращает this->reflect() == rhs.reflect()
91958   Ветка препроцессора — # else
91959     Возвращает ( partitionIndex == rhs.partitionIndex ) && ( partitionTranslation == rhs.partitionTranslation )
```

<a id="sym-1966769"></a>

## VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91963 · function

```
bool VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV::operator !=(PartitionedAccelerationStructureWritePartitionTranslationDataNV const & rhs) const
```

AST · строки 91963–91966

```
91965 Возвращает !operator==( rhs )
```

<a id="sym-1966770"></a>

## VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::PresentStageTimeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91988 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::PresentStageTimeEXT(PresentStageFlagsEXT stage_={},uint64_t time_={} )
```

Границы Ctags · строки 91988–91992

```
91991 Пустое тело функции.
```

<a id="sym-1966771"></a>

## VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::PresentStageTimeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91994 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::PresentStageTimeEXT(PresentStageTimeEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966772"></a>

## VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::PresentStageTimeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 91996 · function

```
VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::PresentStageTimeEXT(VkPresentStageTimeEXT const & rhs)
```

AST · строки 91996–91998

```
91996 Инициализирует — : PresentStageTimeEXT( *reinterpret_cast<PresentStageTimeEXT const *>( &rhs ) )
91997 Пустое тело функции.
```

<a id="sym-1966773"></a>

## VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92000 · prototype

```
PresentStageTimeEXT & VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator =(PresentStageTimeEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966774"></a>

## VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92003 · function

```
PresentStageTimeEXT & VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator =(VkPresentStageTimeEXT const & rhs)
```

Границы Ctags · строки 92003–92007

```
92005 Записывает в *this значение *reinterpret_cast<PresentStageTimeEXT const *>( &rhs )
92006 Возвращает *this
```

<a id="sym-1966775"></a>

## VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator VkPresentStageTimeEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92009 · function

```
VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator VkPresentStageTimeEXT const&() const
```

Границы Ctags · строки 92009–92012

```
92011 Возвращает *reinterpret_cast<const VkPresentStageTimeEXT *>( this )
```

<a id="sym-1966776"></a>

## VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator VkPresentStageTimeEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92014 · function

```
VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator VkPresentStageTimeEXT&()
```

Границы Ctags · строки 92014–92017

```
92016 Возвращает *reinterpret_cast<VkPresentStageTimeEXT *>( this )
```

<a id="sym-1966777"></a>

## VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator VkPresentStageTimeEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92019 · function

```
VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator VkPresentStageTimeEXT const*() const
```

Границы Ctags · строки 92019–92022

```
92021 Возвращает reinterpret_cast<const VkPresentStageTimeEXT *>( this )
```

<a id="sym-1966778"></a>

## VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator VkPresentStageTimeEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92024 · function

```
VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator VkPresentStageTimeEXT*()
```

Границы Ctags · строки 92024–92027

```
92026 Возвращает reinterpret_cast<VkPresentStageTimeEXT *>( this )
```

<a id="sym-1966779"></a>

## VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92030 · function

```
std::tuple<PresentStageFlagsEXT const &,uint64_t const &> VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::reflect() const
```

Возвращает результат std::tie с аргументами  stage, time . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92030–92033

```
92032 Возвращает std::tie( stage, time )
```

<a id="sym-1966780"></a>

## VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92037 · prototype

```
auto VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator <=>(PresentStageTimeEXT const &) const
```

Явное объявление · строки 92037–92037

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966781"></a>

## VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92039 · function

```
bool VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator ==(PresentStageTimeEXT const & rhs) const
```

AST · строки 92039–92046

```
92041 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
92042   Возвращает this->reflect() == rhs.reflect()
92043   Ветка препроцессора — # else
92044     Возвращает ( stage == rhs.stage ) && ( time == rhs.time )
```

<a id="sym-1966782"></a>

## VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92048 · function

```
bool VULKAN_HPP_NAMESPACE::PresentStageTimeEXT::operator !=(PresentStageTimeEXT const & rhs) const
```

AST · строки 92048–92051

```
92050 Возвращает !operator==( rhs )
```

<a id="sym-1966783"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::PastPresentationTimingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92076 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::PastPresentationTimingEXT(uint64_t presentId_={},uint64_t targetTime_={},uint32_t presentStageCount_={},PresentStageTimeEXT * pPresentStages_={},TimeDomainKHR timeDomain_=TimeDomainKHR::eDevice,uint64_t timeDomainId_={},Bool32 reportComplete_={},void * pNext_=nullptr)
```

Границы Ctags · строки 92076–92093

```
92092 Пустое тело функции.
```

<a id="sym-1966784"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::PastPresentationTimingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92095 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::PastPresentationTimingEXT(PastPresentationTimingEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966785"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::PastPresentationTimingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92097 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::PastPresentationTimingEXT(VkPastPresentationTimingEXT const & rhs)
```

AST · строки 92097–92100

```
92098 Инициализирует — : PastPresentationTimingEXT( *reinterpret_cast<PastPresentationTimingEXT const *>( &rhs ) )
92099 Пустое тело функции.
```

<a id="sym-1966786"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92102 · prototype

```
PastPresentationTimingEXT & VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator =(PastPresentationTimingEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966787"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92105 · function

```
PastPresentationTimingEXT & VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator =(VkPastPresentationTimingEXT const & rhs)
```

Границы Ctags · строки 92105–92109

```
92107 Записывает в *this значение *reinterpret_cast<PastPresentationTimingEXT const *>( &rhs )
92108 Возвращает *this
```

<a id="sym-1966788"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator VkPastPresentationTimingEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92111 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator VkPastPresentationTimingEXT const&() const
```

Границы Ctags · строки 92111–92114

```
92113 Возвращает *reinterpret_cast<const VkPastPresentationTimingEXT *>( this )
```

<a id="sym-1966789"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator VkPastPresentationTimingEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92116 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator VkPastPresentationTimingEXT&()
```

Границы Ctags · строки 92116–92119

```
92118 Возвращает *reinterpret_cast<VkPastPresentationTimingEXT *>( this )
```

<a id="sym-1966790"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator VkPastPresentationTimingEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92121 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator VkPastPresentationTimingEXT const*() const
```

Границы Ctags · строки 92121–92124

```
92123 Возвращает reinterpret_cast<const VkPastPresentationTimingEXT *>( this )
```

<a id="sym-1966791"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator VkPastPresentationTimingEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92126 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator VkPastPresentationTimingEXT*()
```

Границы Ctags · строки 92126–92129

```
92128 Возвращает reinterpret_cast<VkPastPresentationTimingEXT *>( this )
```

<a id="sym-1966792"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92141 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, presentId, targetTime, presentStageCount, pPresentStages, timeDomain, timeDomainId, reportComplete . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92141–92144

```
92143 Возвращает std::tie( sType, pNext, presentId, targetTime, presentStageCount, pPresentStages, timeDomain, timeDomainId, reportComplete )
```

<a id="sym-1966793"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92148 · prototype

```
auto VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator <=>(PastPresentationTimingEXT const &) const
```

Явное объявление · строки 92148–92148

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966794"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92150 · function

```
bool VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator ==(PastPresentationTimingEXT const & rhs) const
```

AST · строки 92150–92159

```
92152 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
92153   Возвращает this->reflect() == rhs.reflect()
92154   Ветка препроцессора — # else
92155     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( presentId == rhs.presentId ) && ( targetTime == rhs.targetTime ) && ( presentStageCount == rhs.presentStageCount ) && ( pPresentStages == rhs.pPresentStages ) && ( timeDomain == rhs.timeDomain ) && ( timeDomainId == rhs.timeDomainId ) && ( reportComplete == rhs.reportComplete )
```

<a id="sym-1966795"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92161 · function

```
bool VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT::operator !=(PastPresentationTimingEXT const & rhs) const
```

AST · строки 92161–92164

```
92163 Возвращает !operator==( rhs )
```

<a id="sym-1966796"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::PastPresentationTimingGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92199 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::PastPresentationTimingGOOGLE(uint32_t presentID_={},uint64_t desiredPresentTime_={},uint64_t actualPresentTime_={},uint64_t earliestPresentTime_={},uint64_t presentMargin_={} )
```

Границы Ctags · строки 92199–92210

```
92209 Пустое тело функции.
```

<a id="sym-1966797"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::PastPresentationTimingGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92212 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::PastPresentationTimingGOOGLE(PastPresentationTimingGOOGLE const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966798"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::PastPresentationTimingGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92214 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::PastPresentationTimingGOOGLE(VkPastPresentationTimingGOOGLE const & rhs)
```

AST · строки 92214–92217

```
92215 Инициализирует — : PastPresentationTimingGOOGLE( *reinterpret_cast<PastPresentationTimingGOOGLE const *>( &rhs ) )
92216 Пустое тело функции.
```

<a id="sym-1966799"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92219 · prototype

```
PastPresentationTimingGOOGLE & VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator =(PastPresentationTimingGOOGLE const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966800"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92222 · function

```
PastPresentationTimingGOOGLE & VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator =(VkPastPresentationTimingGOOGLE const & rhs)
```

Границы Ctags · строки 92222–92226

```
92224 Записывает в *this значение *reinterpret_cast<PastPresentationTimingGOOGLE const *>( &rhs )
92225 Возвращает *this
```

<a id="sym-1966801"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator VkPastPresentationTimingGOOGLE const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92228 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator VkPastPresentationTimingGOOGLE const&() const
```

Границы Ctags · строки 92228–92231

```
92230 Возвращает *reinterpret_cast<const VkPastPresentationTimingGOOGLE *>( this )
```

<a id="sym-1966802"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator VkPastPresentationTimingGOOGLE&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92233 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator VkPastPresentationTimingGOOGLE&()
```

Границы Ctags · строки 92233–92236

```
92235 Возвращает *reinterpret_cast<VkPastPresentationTimingGOOGLE *>( this )
```

<a id="sym-1966803"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator VkPastPresentationTimingGOOGLE const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92238 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator VkPastPresentationTimingGOOGLE const*() const
```

Границы Ctags · строки 92238–92241

```
92240 Возвращает reinterpret_cast<const VkPastPresentationTimingGOOGLE *>( this )
```

<a id="sym-1966804"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator VkPastPresentationTimingGOOGLE*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92243 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator VkPastPresentationTimingGOOGLE*()
```

Границы Ctags · строки 92243–92246

```
92245 Возвращает reinterpret_cast<VkPastPresentationTimingGOOGLE *>( this )
```

<a id="sym-1966805"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92249 · function

```
std::tuple<uint32_t const &,uint64_t const &,uint64_t const &,uint64_t const &,uint64_t const &> VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::reflect() const
```

Возвращает результат std::tie с аргументами  presentID, desiredPresentTime, actualPresentTime, earliestPresentTime, presentMargin . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92249–92252

```
92251 Возвращает std::tie( presentID, desiredPresentTime, actualPresentTime, earliestPresentTime, presentMargin )
```

<a id="sym-1966806"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92256 · prototype

```
auto VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator <=>(PastPresentationTimingGOOGLE const &) const
```

Явное объявление · строки 92256–92256

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966807"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92258 · function

```
bool VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator ==(PastPresentationTimingGOOGLE const & rhs) const
```

AST · строки 92258–92266

```
92260 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
92261   Возвращает this->reflect() == rhs.reflect()
92262   Ветка препроцессора — # else
92263     Возвращает ( presentID == rhs.presentID ) && ( desiredPresentTime == rhs.desiredPresentTime ) && ( actualPresentTime == rhs.actualPresentTime ) && ( earliestPresentTime == rhs.earliestPresentTime ) && ( presentMargin == rhs.presentMargin )
```

<a id="sym-1966808"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92268 · function

```
bool VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE::operator !=(PastPresentationTimingGOOGLE const & rhs) const
```

AST · строки 92268–92271

```
92270 Возвращает !operator==( rhs )
```

<a id="sym-1966809"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::PastPresentationTimingInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92300 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::PastPresentationTimingInfoEXT(PastPresentationTimingFlagsEXT flags_={},SwapchainKHR swapchain_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 92300–92307

```
92306 Пустое тело функции.
```

<a id="sym-1966810"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::PastPresentationTimingInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92309 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::PastPresentationTimingInfoEXT(PastPresentationTimingInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966811"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::PastPresentationTimingInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92311 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::PastPresentationTimingInfoEXT(VkPastPresentationTimingInfoEXT const & rhs)
```

AST · строки 92311–92314

```
92312 Инициализирует — : PastPresentationTimingInfoEXT( *reinterpret_cast<PastPresentationTimingInfoEXT const *>( &rhs ) )
92313 Пустое тело функции.
```

<a id="sym-1966812"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92316 · prototype

```
PastPresentationTimingInfoEXT & VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator =(PastPresentationTimingInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966813"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92319 · function

```
PastPresentationTimingInfoEXT & VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator =(VkPastPresentationTimingInfoEXT const & rhs)
```

Границы Ctags · строки 92319–92323

```
92321 Записывает в *this значение *reinterpret_cast<PastPresentationTimingInfoEXT const *>( &rhs )
92322 Возвращает *this
```

<a id="sym-1966814"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92326 · function

```
VULKAN_HPP_CONSTEXPR_14 PastPresentationTimingInfoEXT & VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 92326–92330

```
92328 Записывает в pNext значение pNext_
92329 Возвращает *this
```

<a id="sym-1966815"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92332 · function

```
VULKAN_HPP_CONSTEXPR_14 PastPresentationTimingInfoEXT && VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 92332–92336

```
92334 Записывает в pNext значение pNext_
92335 Возвращает std::move( *this )
```

<a id="sym-1966816"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92338 · function

```
VULKAN_HPP_CONSTEXPR_14 PastPresentationTimingInfoEXT & VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::setFlags(PastPresentationTimingFlagsEXT flags_)
```

Границы Ctags · строки 92338–92342

```
92340 Записывает в flags значение flags_
92341 Возвращает *this
```

<a id="sym-1966817"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92344 · function

```
VULKAN_HPP_CONSTEXPR_14 PastPresentationTimingInfoEXT && VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::setFlags(PastPresentationTimingFlagsEXT flags_)
```

Границы Ctags · строки 92344–92348

```
92346 Записывает в flags значение flags_
92347 Возвращает std::move( *this )
```

<a id="sym-1966818"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::setSwapchain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92350 · function

```
VULKAN_HPP_CONSTEXPR_14 PastPresentationTimingInfoEXT & VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::setSwapchain(SwapchainKHR swapchain_)
```

Границы Ctags · строки 92350–92354

```
92352 Записывает в swapchain значение swapchain_
92353 Возвращает *this
```

<a id="sym-1966819"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::setSwapchain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92356 · function

```
VULKAN_HPP_CONSTEXPR_14 PastPresentationTimingInfoEXT && VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::setSwapchain(SwapchainKHR swapchain_)
```

Границы Ctags · строки 92356–92360

```
92358 Записывает в swapchain значение swapchain_
92359 Возвращает std::move( *this )
```

<a id="sym-1966820"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator VkPastPresentationTimingInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92363 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator VkPastPresentationTimingInfoEXT const&() const
```

Границы Ctags · строки 92363–92366

```
92365 Возвращает *reinterpret_cast<const VkPastPresentationTimingInfoEXT *>( this )
```

<a id="sym-1966821"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator VkPastPresentationTimingInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92368 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator VkPastPresentationTimingInfoEXT&()
```

Границы Ctags · строки 92368–92371

```
92370 Возвращает *reinterpret_cast<VkPastPresentationTimingInfoEXT *>( this )
```

<a id="sym-1966822"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator VkPastPresentationTimingInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92373 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator VkPastPresentationTimingInfoEXT const*() const
```

Границы Ctags · строки 92373–92376

```
92375 Возвращает reinterpret_cast<const VkPastPresentationTimingInfoEXT *>( this )
```

<a id="sym-1966823"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator VkPastPresentationTimingInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92378 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator VkPastPresentationTimingInfoEXT*()
```

Границы Ctags · строки 92378–92381

```
92380 Возвращает reinterpret_cast<VkPastPresentationTimingInfoEXT *>( this )
```

<a id="sym-1966824"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92384 · function

```
std::tuple<StructureType const &,const void * const &,PastPresentationTimingFlagsEXT const &,SwapchainKHR const &> VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, swapchain . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92384–92387

```
92386 Возвращает std::tie( sType, pNext, flags, swapchain )
```

<a id="sym-1966825"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92391 · prototype

```
auto VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator <=>(PastPresentationTimingInfoEXT const &) const
```

Явное объявление · строки 92391–92391

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966826"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92393 · function

```
bool VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator ==(PastPresentationTimingInfoEXT const & rhs) const
```

AST · строки 92393–92400

```
92395 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
92396   Возвращает this->reflect() == rhs.reflect()
92397   Ветка препроцессора — # else
92398     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( swapchain == rhs.swapchain )
```

<a id="sym-1966827"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92402 · function

```
bool VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT::operator !=(PastPresentationTimingInfoEXT const & rhs) const
```

AST · строки 92402–92405

```
92404 Возвращает !operator==( rhs )
```

<a id="sym-1966828"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::PastPresentationTimingPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92439 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::PastPresentationTimingPropertiesEXT(uint64_t timingPropertiesCounter_={},uint64_t timeDomainsCounter_={},uint32_t presentationTimingCount_={},PastPresentationTimingEXT * pPresentationTimings_={},void * pNext_=nullptr)
```

Границы Ctags · строки 92439–92450

```
92449 Пустое тело функции.
```

<a id="sym-1966829"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::PastPresentationTimingPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92452 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::PastPresentationTimingPropertiesEXT(PastPresentationTimingPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966830"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::PastPresentationTimingPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92454 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::PastPresentationTimingPropertiesEXT(VkPastPresentationTimingPropertiesEXT const & rhs)
```

AST · строки 92454–92457

```
92455 Инициализирует — : PastPresentationTimingPropertiesEXT( *reinterpret_cast<PastPresentationTimingPropertiesEXT const *>( &rhs ) )
92456 Пустое тело функции.
```

<a id="sym-1966831"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92459 · prototype

```
PastPresentationTimingPropertiesEXT & VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator =(PastPresentationTimingPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966832"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92462 · function

```
PastPresentationTimingPropertiesEXT & VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator =(VkPastPresentationTimingPropertiesEXT const & rhs)
```

Границы Ctags · строки 92462–92466

```
92464 Записывает в *this значение *reinterpret_cast<PastPresentationTimingPropertiesEXT const *>( &rhs )
92465 Возвращает *this
```

<a id="sym-1966833"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator VkPastPresentationTimingPropertiesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92468 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator VkPastPresentationTimingPropertiesEXT const&() const
```

Границы Ctags · строки 92468–92471

```
92470 Возвращает *reinterpret_cast<const VkPastPresentationTimingPropertiesEXT *>( this )
```

<a id="sym-1966834"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator VkPastPresentationTimingPropertiesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92473 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator VkPastPresentationTimingPropertiesEXT&()
```

Границы Ctags · строки 92473–92476

```
92475 Возвращает *reinterpret_cast<VkPastPresentationTimingPropertiesEXT *>( this )
```

<a id="sym-1966835"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator VkPastPresentationTimingPropertiesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92478 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator VkPastPresentationTimingPropertiesEXT const*() const
```

Границы Ctags · строки 92478–92481

```
92480 Возвращает reinterpret_cast<const VkPastPresentationTimingPropertiesEXT *>( this )
```

<a id="sym-1966836"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator VkPastPresentationTimingPropertiesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92483 · function

```
VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator VkPastPresentationTimingPropertiesEXT*()
```

Границы Ctags · строки 92483–92486

```
92485 Возвращает reinterpret_cast<VkPastPresentationTimingPropertiesEXT *>( this )
```

<a id="sym-1966837"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92490 · function

```
std::tuple<StructureType const &,void * const &,uint64_t const &,uint64_t const &,uint32_t const &,PastPresentationTimingEXT * const &> VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, timingPropertiesCounter, timeDomainsCounter, presentationTimingCount, pPresentationTimings . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92490–92493

```
92492 Возвращает std::tie( sType, pNext, timingPropertiesCounter, timeDomainsCounter, presentationTimingCount, pPresentationTimings )
```

<a id="sym-1966838"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92497 · prototype

```
auto VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator <=>(PastPresentationTimingPropertiesEXT const &) const
```

Явное объявление · строки 92497–92497

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966839"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92499 · function

```
bool VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator ==(PastPresentationTimingPropertiesEXT const & rhs) const
```

AST · строки 92499–92508

```
92501 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
92502   Возвращает this->reflect() == rhs.reflect()
92503   Ветка препроцессора — # else
92504     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( timingPropertiesCounter == rhs.timingPropertiesCounter ) && ( timeDomainsCounter == rhs.timeDomainsCounter ) && ( presentationTimingCount == rhs.presentationTimingCount ) && ( pPresentationTimings == rhs.pPresentationTimings )
```

<a id="sym-1966840"></a>

## VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92510 · function

```
bool VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT::operator !=(PastPresentationTimingPropertiesEXT const & rhs) const
```

AST · строки 92510–92513

```
92512 Возвращает !operator==( rhs )
```

<a id="sym-1966841"></a>

## VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::PerTileBeginInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92548 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::PerTileBeginInfoQCOM(const void * pNext_=nullptr)
```

Границы Ctags · строки 92548–92548

```
92548 Пустое тело функции.
```

<a id="sym-1966842"></a>

## VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::PerTileBeginInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92550 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::PerTileBeginInfoQCOM(PerTileBeginInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966843"></a>

## VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::PerTileBeginInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92552 · function

```
VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::PerTileBeginInfoQCOM(VkPerTileBeginInfoQCOM const & rhs)
```

AST · строки 92552–92555

```
92553 Инициализирует — : PerTileBeginInfoQCOM( *reinterpret_cast<PerTileBeginInfoQCOM const *>( &rhs ) )
92554 Пустое тело функции.
```

<a id="sym-1966844"></a>

## VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92557 · prototype

```
PerTileBeginInfoQCOM & VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator =(PerTileBeginInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966845"></a>

## VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92560 · function

```
PerTileBeginInfoQCOM & VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator =(VkPerTileBeginInfoQCOM const & rhs)
```

Границы Ctags · строки 92560–92564

```
92562 Записывает в *this значение *reinterpret_cast<PerTileBeginInfoQCOM const *>( &rhs )
92563 Возвращает *this
```

<a id="sym-1966846"></a>

## VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92567 · function

```
VULKAN_HPP_CONSTEXPR_14 PerTileBeginInfoQCOM & VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 92567–92571

```
92569 Записывает в pNext значение pNext_
92570 Возвращает *this
```

<a id="sym-1966847"></a>

## VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92573 · function

```
VULKAN_HPP_CONSTEXPR_14 PerTileBeginInfoQCOM && VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 92573–92577

```
92575 Записывает в pNext значение pNext_
92576 Возвращает std::move( *this )
```

<a id="sym-1966848"></a>

## VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator VkPerTileBeginInfoQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92580 · function

```
VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator VkPerTileBeginInfoQCOM const&() const
```

Границы Ctags · строки 92580–92583

```
92582 Возвращает *reinterpret_cast<const VkPerTileBeginInfoQCOM *>( this )
```

<a id="sym-1966849"></a>

## VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator VkPerTileBeginInfoQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92585 · function

```
VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator VkPerTileBeginInfoQCOM&()
```

Границы Ctags · строки 92585–92588

```
92587 Возвращает *reinterpret_cast<VkPerTileBeginInfoQCOM *>( this )
```

<a id="sym-1966850"></a>

## VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator VkPerTileBeginInfoQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92590 · function

```
VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator VkPerTileBeginInfoQCOM const*() const
```

Границы Ctags · строки 92590–92593

```
92592 Возвращает reinterpret_cast<const VkPerTileBeginInfoQCOM *>( this )
```

<a id="sym-1966851"></a>

## VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator VkPerTileBeginInfoQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92595 · function

```
VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator VkPerTileBeginInfoQCOM*()
```

Границы Ctags · строки 92595–92598

```
92597 Возвращает reinterpret_cast<VkPerTileBeginInfoQCOM *>( this )
```

<a id="sym-1966852"></a>

## VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92601 · function

```
std::tuple<StructureType const &,const void * const &> VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92601–92604

```
92603 Возвращает std::tie( sType, pNext )
```

<a id="sym-1966853"></a>

## VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92608 · prototype

```
auto VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator <=>(PerTileBeginInfoQCOM const &) const
```

Явное объявление · строки 92608–92608

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966854"></a>

## VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92610 · function

```
bool VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator ==(PerTileBeginInfoQCOM const & rhs) const
```

AST · строки 92610–92617

```
92612 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
92613   Возвращает this->reflect() == rhs.reflect()
92614   Ветка препроцессора — # else
92615     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext )
```

<a id="sym-1966855"></a>

## VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92619 · function

```
bool VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM::operator !=(PerTileBeginInfoQCOM const & rhs) const
```

AST · строки 92619–92622

```
92621 Возвращает !operator==( rhs )
```

<a id="sym-1966856"></a>

## VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::PerTileEndInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92653 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::PerTileEndInfoQCOM(const void * pNext_=nullptr)
```

Границы Ctags · строки 92653–92653

```
92653 Пустое тело функции.
```

<a id="sym-1966857"></a>

## VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::PerTileEndInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92655 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::PerTileEndInfoQCOM(PerTileEndInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966858"></a>

## VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::PerTileEndInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92657 · function

```
VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::PerTileEndInfoQCOM(VkPerTileEndInfoQCOM const & rhs)
```

AST · строки 92657–92657

```
92657 Инициализирует — : PerTileEndInfoQCOM( *reinterpret_cast<PerTileEndInfoQCOM const *>( &rhs ) )
92657 Пустое тело функции.
```

<a id="sym-1966859"></a>

## VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92659 · prototype

```
PerTileEndInfoQCOM & VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator =(PerTileEndInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966860"></a>

## VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92662 · function

```
PerTileEndInfoQCOM & VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator =(VkPerTileEndInfoQCOM const & rhs)
```

Границы Ctags · строки 92662–92666

```
92664 Записывает в *this значение *reinterpret_cast<PerTileEndInfoQCOM const *>( &rhs )
92665 Возвращает *this
```

<a id="sym-1966861"></a>

## VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92669 · function

```
VULKAN_HPP_CONSTEXPR_14 PerTileEndInfoQCOM & VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 92669–92673

```
92671 Записывает в pNext значение pNext_
92672 Возвращает *this
```

<a id="sym-1966862"></a>

## VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92675 · function

```
VULKAN_HPP_CONSTEXPR_14 PerTileEndInfoQCOM && VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 92675–92679

```
92677 Записывает в pNext значение pNext_
92678 Возвращает std::move( *this )
```

<a id="sym-1966863"></a>

## VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator VkPerTileEndInfoQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92682 · function

```
VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator VkPerTileEndInfoQCOM const&() const
```

Границы Ctags · строки 92682–92685

```
92684 Возвращает *reinterpret_cast<const VkPerTileEndInfoQCOM *>( this )
```

<a id="sym-1966864"></a>

## VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator VkPerTileEndInfoQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92687 · function

```
VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator VkPerTileEndInfoQCOM&()
```

Границы Ctags · строки 92687–92690

```
92689 Возвращает *reinterpret_cast<VkPerTileEndInfoQCOM *>( this )
```

<a id="sym-1966865"></a>

## VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator VkPerTileEndInfoQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92692 · function

```
VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator VkPerTileEndInfoQCOM const*() const
```

Границы Ctags · строки 92692–92695

```
92694 Возвращает reinterpret_cast<const VkPerTileEndInfoQCOM *>( this )
```

<a id="sym-1966866"></a>

## VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator VkPerTileEndInfoQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92697 · function

```
VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator VkPerTileEndInfoQCOM*()
```

Границы Ctags · строки 92697–92700

```
92699 Возвращает reinterpret_cast<VkPerTileEndInfoQCOM *>( this )
```

<a id="sym-1966867"></a>

## VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92703 · function

```
std::tuple<StructureType const &,const void * const &> VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92703–92706

```
92705 Возвращает std::tie( sType, pNext )
```

<a id="sym-1966868"></a>

## VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92710 · prototype

```
auto VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator <=>(PerTileEndInfoQCOM const &) const
```

Явное объявление · строки 92710–92710

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966869"></a>

## VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92712 · function

```
bool VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator ==(PerTileEndInfoQCOM const & rhs) const
```

AST · строки 92712–92719

```
92714 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
92715   Возвращает this->reflect() == rhs.reflect()
92716   Ветка препроцессора — # else
92717     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext )
```

<a id="sym-1966870"></a>

## VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92721 · function

```
bool VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM::operator !=(PerTileEndInfoQCOM const & rhs) const
```

AST · строки 92721–92724

```
92723 Возвращает !operator==( rhs )
```

<a id="sym-1966871"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::PerformanceConfigurationAcquireInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92756 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::PerformanceConfigurationAcquireInfoINTEL(PerformanceConfigurationTypeINTEL type_=PerformanceConfigurationTypeINTEL::eCommandQueueMetricsDiscoveryActivated,const void * pNext_=nullptr)
```

Границы Ctags · строки 92756–92762

```
92761 Пустое тело функции.
```

<a id="sym-1966872"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::PerformanceConfigurationAcquireInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92764 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::PerformanceConfigurationAcquireInfoINTEL(PerformanceConfigurationAcquireInfoINTEL const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966873"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::PerformanceConfigurationAcquireInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92766 · function

```
VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::PerformanceConfigurationAcquireInfoINTEL(VkPerformanceConfigurationAcquireInfoINTEL const & rhs)
```

AST · строки 92766–92769

```
92767 Инициализирует — : PerformanceConfigurationAcquireInfoINTEL( *reinterpret_cast<PerformanceConfigurationAcquireInfoINTEL const *>( &rhs ) )
92768 Пустое тело функции.
```

<a id="sym-1966874"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92771 · prototype

```
PerformanceConfigurationAcquireInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator =(PerformanceConfigurationAcquireInfoINTEL const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966875"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92774 · function

```
PerformanceConfigurationAcquireInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator =(VkPerformanceConfigurationAcquireInfoINTEL const & rhs)
```

Границы Ctags · строки 92774–92778

```
92776 Записывает в *this значение *reinterpret_cast<PerformanceConfigurationAcquireInfoINTEL const *>( &rhs )
92777 Возвращает *this
```

<a id="sym-1966876"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92781 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceConfigurationAcquireInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::setPNext(const void * pNext_)
```

Границы Ctags · строки 92781–92785

```
92783 Записывает в pNext значение pNext_
92784 Возвращает *this
```

<a id="sym-1966877"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92787 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceConfigurationAcquireInfoINTEL && VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::setPNext(const void * pNext_)
```

Границы Ctags · строки 92787–92791

```
92789 Записывает в pNext значение pNext_
92790 Возвращает std::move( *this )
```

<a id="sym-1966878"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92793 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceConfigurationAcquireInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::setType(PerformanceConfigurationTypeINTEL type_)
```

Границы Ctags · строки 92793–92797

```
92795 Записывает в type значение type_
92796 Возвращает *this
```

<a id="sym-1966879"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92799 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceConfigurationAcquireInfoINTEL && VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::setType(PerformanceConfigurationTypeINTEL type_)
```

Границы Ctags · строки 92799–92803

```
92801 Записывает в type значение type_
92802 Возвращает std::move( *this )
```

<a id="sym-1966880"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator VkPerformanceConfigurationAcquireInfoINTEL const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92806 · function

```
VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator VkPerformanceConfigurationAcquireInfoINTEL const&() const
```

Границы Ctags · строки 92806–92809

```
92808 Возвращает *reinterpret_cast<const VkPerformanceConfigurationAcquireInfoINTEL *>( this )
```

<a id="sym-1966881"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator VkPerformanceConfigurationAcquireInfoINTEL&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92811 · function

```
VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator VkPerformanceConfigurationAcquireInfoINTEL&()
```

Границы Ctags · строки 92811–92814

```
92813 Возвращает *reinterpret_cast<VkPerformanceConfigurationAcquireInfoINTEL *>( this )
```

<a id="sym-1966882"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator VkPerformanceConfigurationAcquireInfoINTEL const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92816 · function

```
VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator VkPerformanceConfigurationAcquireInfoINTEL const*() const
```

Границы Ctags · строки 92816–92819

```
92818 Возвращает reinterpret_cast<const VkPerformanceConfigurationAcquireInfoINTEL *>( this )
```

<a id="sym-1966883"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator VkPerformanceConfigurationAcquireInfoINTEL*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92821 · function

```
VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator VkPerformanceConfigurationAcquireInfoINTEL*()
```

Границы Ctags · строки 92821–92824

```
92823 Возвращает reinterpret_cast<VkPerformanceConfigurationAcquireInfoINTEL *>( this )
```

<a id="sym-1966884"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92827 · function

```
std::tuple<StructureType const &,const void * const &,PerformanceConfigurationTypeINTEL const &> VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, type . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92827–92830

```
92829 Возвращает std::tie( sType, pNext, type )
```

<a id="sym-1966885"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92834 · prototype

```
auto VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator <=>(PerformanceConfigurationAcquireInfoINTEL const &) const
```

Явное объявление · строки 92834–92834

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966886"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92836 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator ==(PerformanceConfigurationAcquireInfoINTEL const & rhs) const
```

AST · строки 92836–92843

```
92838 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
92839   Возвращает this->reflect() == rhs.reflect()
92840   Ветка препроцессора — # else
92841     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( type == rhs.type )
```

<a id="sym-1966887"></a>

## VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92845 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL::operator !=(PerformanceConfigurationAcquireInfoINTEL const & rhs) const
```

AST · строки 92845–92848

```
92847 Возвращает !operator==( rhs )
```

<a id="sym-1966888"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterARM::PerformanceCounterARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92880 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerformanceCounterARM::PerformanceCounterARM(uint32_t counterID_={},void * pNext_=nullptr)
```

Границы Ctags · строки 92880–92884

```
92883 Пустое тело функции.
```

<a id="sym-1966889"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterARM::PerformanceCounterARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92886 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerformanceCounterARM::PerformanceCounterARM(PerformanceCounterARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966890"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterARM::PerformanceCounterARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92888 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterARM::PerformanceCounterARM(VkPerformanceCounterARM const & rhs)
```

AST · строки 92888–92891

```
92889 Инициализирует — : PerformanceCounterARM( *reinterpret_cast<PerformanceCounterARM const *>( &rhs ) )
92890 Пустое тело функции.
```

<a id="sym-1966891"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92893 · prototype

```
PerformanceCounterARM & VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator =(PerformanceCounterARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966892"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92896 · function

```
PerformanceCounterARM & VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator =(VkPerformanceCounterARM const & rhs)
```

Границы Ctags · строки 92896–92900

```
92898 Записывает в *this значение *reinterpret_cast<PerformanceCounterARM const *>( &rhs )
92899 Возвращает *this
```

<a id="sym-1966893"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator VkPerformanceCounterARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92902 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator VkPerformanceCounterARM const&() const
```

Границы Ctags · строки 92902–92905

```
92904 Возвращает *reinterpret_cast<const VkPerformanceCounterARM *>( this )
```

<a id="sym-1966894"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator VkPerformanceCounterARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92907 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator VkPerformanceCounterARM&()
```

Границы Ctags · строки 92907–92910

```
92909 Возвращает *reinterpret_cast<VkPerformanceCounterARM *>( this )
```

<a id="sym-1966895"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator VkPerformanceCounterARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92912 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator VkPerformanceCounterARM const*() const
```

Границы Ctags · строки 92912–92915

```
92914 Возвращает reinterpret_cast<const VkPerformanceCounterARM *>( this )
```

<a id="sym-1966896"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator VkPerformanceCounterARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92917 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator VkPerformanceCounterARM*()
```

Границы Ctags · строки 92917–92920

```
92919 Возвращает reinterpret_cast<VkPerformanceCounterARM *>( this )
```

<a id="sym-1966897"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92923 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::PerformanceCounterARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, counterID . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92923–92926

```
92925 Возвращает std::tie( sType, pNext, counterID )
```

<a id="sym-1966898"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92930 · prototype

```
auto VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator <=>(PerformanceCounterARM const &) const
```

Явное объявление · строки 92930–92930

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966899"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92932 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator ==(PerformanceCounterARM const & rhs) const
```

AST · строки 92932–92939

```
92934 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
92935   Возвращает this->reflect() == rhs.reflect()
92936   Ветка препроцессора — # else
92937     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( counterID == rhs.counterID )
```

<a id="sym-1966900"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92941 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceCounterARM::operator !=(PerformanceCounterARM const & rhs) const
```

AST · строки 92941–92944

```
92943 Возвращает !operator==( rhs )
```

<a id="sym-1966901"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::PerformanceCounterDescriptionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92977 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::PerformanceCounterDescriptionARM(PerformanceCounterDescriptionFlagsARM flags_={},std::array<char,VK_MAX_DESCRIPTION_SIZE> const & name_={},void * pNext_=nullptr)
```

Границы Ctags · строки 92977–92984

```
92983 Пустое тело функции.
```

<a id="sym-1966902"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::PerformanceCounterDescriptionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92986 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::PerformanceCounterDescriptionARM(PerformanceCounterDescriptionARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966903"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::PerformanceCounterDescriptionARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92988 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::PerformanceCounterDescriptionARM(VkPerformanceCounterDescriptionARM const & rhs)
```

AST · строки 92988–92991

```
92989 Инициализирует — : PerformanceCounterDescriptionARM( *reinterpret_cast<PerformanceCounterDescriptionARM const *>( &rhs ) )
92990 Пустое тело функции.
```

<a id="sym-1966904"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92993 · prototype

```
PerformanceCounterDescriptionARM & VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator =(PerformanceCounterDescriptionARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966905"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 92996 · function

```
PerformanceCounterDescriptionARM & VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator =(VkPerformanceCounterDescriptionARM const & rhs)
```

Границы Ctags · строки 92996–93000

```
92998 Записывает в *this значение *reinterpret_cast<PerformanceCounterDescriptionARM const *>( &rhs )
92999 Возвращает *this
```

<a id="sym-1966906"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator VkPerformanceCounterDescriptionARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93002 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator VkPerformanceCounterDescriptionARM const&() const
```

Границы Ctags · строки 93002–93005

```
93004 Возвращает *reinterpret_cast<const VkPerformanceCounterDescriptionARM *>( this )
```

<a id="sym-1966907"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator VkPerformanceCounterDescriptionARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93007 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator VkPerformanceCounterDescriptionARM&()
```

Границы Ctags · строки 93007–93010

```
93009 Возвращает *reinterpret_cast<VkPerformanceCounterDescriptionARM *>( this )
```

<a id="sym-1966908"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator VkPerformanceCounterDescriptionARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93012 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator VkPerformanceCounterDescriptionARM const*() const
```

Границы Ctags · строки 93012–93015

```
93014 Возвращает reinterpret_cast<const VkPerformanceCounterDescriptionARM *>( this )
```

<a id="sym-1966909"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator VkPerformanceCounterDescriptionARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93017 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator VkPerformanceCounterDescriptionARM*()
```

Границы Ctags · строки 93017–93020

```
93019 Возвращает reinterpret_cast<VkPerformanceCounterDescriptionARM *>( this )
```

<a id="sym-1966910"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93024 · function

```
std::tuple<StructureType const &,void * const &,PerformanceCounterDescriptionFlagsARM const &,ArrayWrapper1D<char,VK_MAX_DESCRIPTION_SIZE> const &> VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, name . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93024–93027

```
93026 Возвращает std::tie( sType, pNext, flags, name )
```

<a id="sym-1966911"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93031 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator <=>(PerformanceCounterDescriptionARM const & rhs) const
```

AST · строки 93031–93043

```
93033 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
93034   Возвращает cmp
93035 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
93036   Возвращает cmp
93037 Если ( auto cmp = flags <=> rhs.flags; cmp != 0 )
93038   Возвращает cmp
93039 Если ( auto cmp = strcmp( name, rhs.name ); cmp != 0 )
93040   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
93042 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1966912"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93046 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator ==(PerformanceCounterDescriptionARM const & rhs) const
```

AST · строки 93046–93049

```
93048 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( strcmp( name, rhs.name ) == 0 )
```

<a id="sym-1966913"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93051 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM::operator !=(PerformanceCounterDescriptionARM const & rhs) const
```

AST · строки 93051–93054

```
93053 Возвращает !operator==( rhs )
```

<a id="sym-1966914"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::PerformanceCounterDescriptionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93087 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::PerformanceCounterDescriptionKHR(PerformanceCounterDescriptionFlagsKHR flags_={},std::array<char,VK_MAX_DESCRIPTION_SIZE> const & name_={},std::array<char,VK_MAX_DESCRIPTION_SIZE> const & category_={},std::array<char,VK_MAX_DESCRIPTION_SIZE> const & description_={},void * pNext_=nullptr)
```

Границы Ctags · строки 93087–93098

```
93097 Пустое тело функции.
```

<a id="sym-1966915"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::PerformanceCounterDescriptionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93100 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::PerformanceCounterDescriptionKHR(PerformanceCounterDescriptionKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966916"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::PerformanceCounterDescriptionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93102 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::PerformanceCounterDescriptionKHR(VkPerformanceCounterDescriptionKHR const & rhs)
```

AST · строки 93102–93105

```
93103 Инициализирует — : PerformanceCounterDescriptionKHR( *reinterpret_cast<PerformanceCounterDescriptionKHR const *>( &rhs ) )
93104 Пустое тело функции.
```

<a id="sym-1966917"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93107 · prototype

```
PerformanceCounterDescriptionKHR & VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator =(PerformanceCounterDescriptionKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966918"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93110 · function

```
PerformanceCounterDescriptionKHR & VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator =(VkPerformanceCounterDescriptionKHR const & rhs)
```

Границы Ctags · строки 93110–93114

```
93112 Записывает в *this значение *reinterpret_cast<PerformanceCounterDescriptionKHR const *>( &rhs )
93113 Возвращает *this
```

<a id="sym-1966919"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator VkPerformanceCounterDescriptionKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93116 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator VkPerformanceCounterDescriptionKHR const&() const
```

Границы Ctags · строки 93116–93119

```
93118 Возвращает *reinterpret_cast<const VkPerformanceCounterDescriptionKHR *>( this )
```

<a id="sym-1966920"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator VkPerformanceCounterDescriptionKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93121 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator VkPerformanceCounterDescriptionKHR&()
```

Границы Ctags · строки 93121–93124

```
93123 Возвращает *reinterpret_cast<VkPerformanceCounterDescriptionKHR *>( this )
```

<a id="sym-1966921"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator VkPerformanceCounterDescriptionKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93126 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator VkPerformanceCounterDescriptionKHR const*() const
```

Границы Ctags · строки 93126–93129

```
93128 Возвращает reinterpret_cast<const VkPerformanceCounterDescriptionKHR *>( this )
```

<a id="sym-1966922"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator VkPerformanceCounterDescriptionKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93131 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator VkPerformanceCounterDescriptionKHR*()
```

Границы Ctags · строки 93131–93134

```
93133 Возвращает reinterpret_cast<VkPerformanceCounterDescriptionKHR *>( this )
```

<a id="sym-1966923"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93143 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, name, category, description . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93143–93146

```
93145 Возвращает std::tie( sType, pNext, flags, name, category, description )
```

<a id="sym-1966924"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93150 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator <=>(PerformanceCounterDescriptionKHR const & rhs) const
```

AST · строки 93150–93166

```
93152 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
93153   Возвращает cmp
93154 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
93155   Возвращает cmp
93156 Если ( auto cmp = flags <=> rhs.flags; cmp != 0 )
93157   Возвращает cmp
93158 Если ( auto cmp = strcmp( name, rhs.name ); cmp != 0 )
93159   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
93160 Если ( auto cmp = strcmp( category, rhs.category ); cmp != 0 )
93161   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
93162 Если ( auto cmp = strcmp( description, rhs.description ); cmp != 0 )
93163   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
93165 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1966925"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93169 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator ==(PerformanceCounterDescriptionKHR const & rhs) const
```

AST · строки 93169–93173

```
93171 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( strcmp( name, rhs.name ) == 0 ) && ( strcmp( category, rhs.category ) == 0 ) && ( strcmp( description, rhs.description ) == 0 )
```

<a id="sym-1966926"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93175 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR::operator !=(PerformanceCounterDescriptionKHR const & rhs) const
```

AST · строки 93175–93178

```
93177 Возвращает !operator==( rhs )
```

<a id="sym-1966927"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::PerformanceCounterKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93212 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::PerformanceCounterKHR(PerformanceCounterUnitKHR unit_=PerformanceCounterUnitKHR::eGeneric,PerformanceCounterScopeKHR scope_=PerformanceCounterScopeKHR::eCommandBuffer,PerformanceCounterStorageKHR storage_=PerformanceCounterStorageKHR::eInt32,std::array<uint8_t,VK_UUID_SIZE> const & uuid_={},void * pNext_=nullptr)
```

Границы Ctags · строки 93212–93223

```
93222 Пустое тело функции.
```

<a id="sym-1966928"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::PerformanceCounterKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93225 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::PerformanceCounterKHR(PerformanceCounterKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966929"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::PerformanceCounterKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93227 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::PerformanceCounterKHR(VkPerformanceCounterKHR const & rhs)
```

AST · строки 93227–93230

```
93228 Инициализирует — : PerformanceCounterKHR( *reinterpret_cast<PerformanceCounterKHR const *>( &rhs ) )
93229 Пустое тело функции.
```

<a id="sym-1966930"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93232 · prototype

```
PerformanceCounterKHR & VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator =(PerformanceCounterKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966931"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93235 · function

```
PerformanceCounterKHR & VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator =(VkPerformanceCounterKHR const & rhs)
```

Границы Ctags · строки 93235–93239

```
93237 Записывает в *this значение *reinterpret_cast<PerformanceCounterKHR const *>( &rhs )
93238 Возвращает *this
```

<a id="sym-1966932"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator VkPerformanceCounterKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93241 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator VkPerformanceCounterKHR const&() const
```

Границы Ctags · строки 93241–93244

```
93243 Возвращает *reinterpret_cast<const VkPerformanceCounterKHR *>( this )
```

<a id="sym-1966933"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator VkPerformanceCounterKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93246 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator VkPerformanceCounterKHR&()
```

Границы Ctags · строки 93246–93249

```
93248 Возвращает *reinterpret_cast<VkPerformanceCounterKHR *>( this )
```

<a id="sym-1966934"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator VkPerformanceCounterKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93251 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator VkPerformanceCounterKHR const*() const
```

Границы Ctags · строки 93251–93254

```
93253 Возвращает reinterpret_cast<const VkPerformanceCounterKHR *>( this )
```

<a id="sym-1966935"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator VkPerformanceCounterKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93256 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator VkPerformanceCounterKHR*()
```

Границы Ctags · строки 93256–93259

```
93258 Возвращает reinterpret_cast<VkPerformanceCounterKHR *>( this )
```

<a id="sym-1966936"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93268 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, unit, scope, storage, uuid . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93268–93271

```
93270 Возвращает std::tie( sType, pNext, unit, scope, storage, uuid )
```

<a id="sym-1966937"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93275 · prototype

```
auto VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator <=>(PerformanceCounterKHR const &) const
```

Явное объявление · строки 93275–93275

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966938"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93277 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator ==(PerformanceCounterKHR const & rhs) const
```

AST · строки 93277–93285

```
93279 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
93280   Возвращает this->reflect() == rhs.reflect()
93281   Ветка препроцессора — # else
93282     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( unit == rhs.unit ) && ( scope == rhs.scope ) && ( storage == rhs.storage ) && ( uuid == rhs.uuid )
```

<a id="sym-1966939"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93287 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceCounterKHR::operator !=(PerformanceCounterKHR const & rhs) const
```

AST · строки 93287–93290

```
93289 Возвращает !operator==( rhs )
```

<a id="sym-1966940"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::PerformanceCounterResultKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93321 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::PerformanceCounterResultKHR(int32_t int32_={} )
```

Границы Ctags · строки 93321–93321

```
93321 Пустое тело функции.
```

<a id="sym-1966941"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::PerformanceCounterResultKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93323 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::PerformanceCounterResultKHR(int64_t int64_)
```

Границы Ctags · строки 93323–93323

```
93323 Пустое тело функции.
```

<a id="sym-1966942"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::PerformanceCounterResultKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93325 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::PerformanceCounterResultKHR(uint32_t uint32_)
```

Границы Ctags · строки 93325–93325

```
93325 Пустое тело функции.
```

<a id="sym-1966943"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::PerformanceCounterResultKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93327 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::PerformanceCounterResultKHR(uint64_t uint64_)
```

Границы Ctags · строки 93327–93327

```
93327 Пустое тело функции.
```

<a id="sym-1966944"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::PerformanceCounterResultKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93329 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::PerformanceCounterResultKHR(float float32_)
```

Границы Ctags · строки 93329–93329

```
93329 Пустое тело функции.
```

<a id="sym-1966945"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::PerformanceCounterResultKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93331 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::PerformanceCounterResultKHR(double float64_)
```

Границы Ctags · строки 93331–93331

```
93331 Пустое тело функции.
```

<a id="sym-1966946"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setInt32

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93335 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceCounterResultKHR & VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setInt32(int32_t int32_)
```

Границы Ctags · строки 93335–93339

```
93337 Записывает в int32 значение int32_
93338 Возвращает *this
```

<a id="sym-1966947"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setInt32

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93341 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceCounterResultKHR && VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setInt32(int32_t int32_)
```

Границы Ctags · строки 93341–93345

```
93343 Записывает в int32 значение int32_
93344 Возвращает std::move( *this )
```

<a id="sym-1966948"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setInt64

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93347 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceCounterResultKHR & VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setInt64(int64_t int64_)
```

Границы Ctags · строки 93347–93351

```
93349 Записывает в int64 значение int64_
93350 Возвращает *this
```

<a id="sym-1966949"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setInt64

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93353 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceCounterResultKHR && VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setInt64(int64_t int64_)
```

Границы Ctags · строки 93353–93357

```
93355 Записывает в int64 значение int64_
93356 Возвращает std::move( *this )
```

<a id="sym-1966950"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setUint32

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93359 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceCounterResultKHR & VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setUint32(uint32_t uint32_)
```

Границы Ctags · строки 93359–93363

```
93361 Записывает в uint32 значение uint32_
93362 Возвращает *this
```

<a id="sym-1966951"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setUint32

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93365 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceCounterResultKHR && VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setUint32(uint32_t uint32_)
```

Границы Ctags · строки 93365–93369

```
93367 Записывает в uint32 значение uint32_
93368 Возвращает std::move( *this )
```

<a id="sym-1966952"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setUint64

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93371 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceCounterResultKHR & VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setUint64(uint64_t uint64_)
```

Границы Ctags · строки 93371–93375

```
93373 Записывает в uint64 значение uint64_
93374 Возвращает *this
```

<a id="sym-1966953"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setUint64

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93377 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceCounterResultKHR && VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setUint64(uint64_t uint64_)
```

Границы Ctags · строки 93377–93381

```
93379 Записывает в uint64 значение uint64_
93380 Возвращает std::move( *this )
```

<a id="sym-1966954"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setFloat32

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93383 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceCounterResultKHR & VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setFloat32(float float32_)
```

Границы Ctags · строки 93383–93387

```
93385 Записывает в float32 значение float32_
93386 Возвращает *this
```

<a id="sym-1966955"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setFloat32

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93389 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceCounterResultKHR && VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setFloat32(float float32_)
```

Границы Ctags · строки 93389–93393

```
93391 Записывает в float32 значение float32_
93392 Возвращает std::move( *this )
```

<a id="sym-1966956"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setFloat64

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93395 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceCounterResultKHR & VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setFloat64(double float64_)
```

Границы Ctags · строки 93395–93399

```
93397 Записывает в float64 значение float64_
93398 Возвращает *this
```

<a id="sym-1966957"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setFloat64

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93401 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceCounterResultKHR && VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::setFloat64(double float64_)
```

Границы Ctags · строки 93401–93405

```
93403 Записывает в float64 значение float64_
93404 Возвращает std::move( *this )
```

<a id="sym-1966958"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::operator VkPerformanceCounterResultKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93408 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::operator VkPerformanceCounterResultKHR const&() const
```

Границы Ctags · строки 93408–93411

```
93410 Возвращает *reinterpret_cast<const VkPerformanceCounterResultKHR *>( this )
```

<a id="sym-1966959"></a>

## VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::operator VkPerformanceCounterResultKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93413 · function

```
VULKAN_HPP_NAMESPACE::PerformanceCounterResultKHR::operator VkPerformanceCounterResultKHR&()
```

Границы Ctags · строки 93413–93416

```
93415 Возвращает *reinterpret_cast<VkPerformanceCounterResultKHR *>( this )
```

<a id="sym-1966960"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::PerformanceMarkerInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93443 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::PerformanceMarkerInfoINTEL(uint64_t marker_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 93443–93447

```
93446 Пустое тело функции.
```

<a id="sym-1966961"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::PerformanceMarkerInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93449 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::PerformanceMarkerInfoINTEL(PerformanceMarkerInfoINTEL const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966962"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::PerformanceMarkerInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93451 · function

```
VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::PerformanceMarkerInfoINTEL(VkPerformanceMarkerInfoINTEL const & rhs)
```

AST · строки 93451–93454

```
93452 Инициализирует — : PerformanceMarkerInfoINTEL( *reinterpret_cast<PerformanceMarkerInfoINTEL const *>( &rhs ) )
93453 Пустое тело функции.
```

<a id="sym-1966963"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93456 · prototype

```
PerformanceMarkerInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator =(PerformanceMarkerInfoINTEL const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966964"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93459 · function

```
PerformanceMarkerInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator =(VkPerformanceMarkerInfoINTEL const & rhs)
```

Границы Ctags · строки 93459–93463

```
93461 Записывает в *this значение *reinterpret_cast<PerformanceMarkerInfoINTEL const *>( &rhs )
93462 Возвращает *this
```

<a id="sym-1966965"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93466 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceMarkerInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::setPNext(const void * pNext_)
```

Границы Ctags · строки 93466–93470

```
93468 Записывает в pNext значение pNext_
93469 Возвращает *this
```

<a id="sym-1966966"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93472 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceMarkerInfoINTEL && VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::setPNext(const void * pNext_)
```

Границы Ctags · строки 93472–93476

```
93474 Записывает в pNext значение pNext_
93475 Возвращает std::move( *this )
```

<a id="sym-1966967"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::setMarker

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93478 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceMarkerInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::setMarker(uint64_t marker_)
```

Границы Ctags · строки 93478–93482

```
93480 Записывает в marker значение marker_
93481 Возвращает *this
```

<a id="sym-1966968"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::setMarker

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93484 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceMarkerInfoINTEL && VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::setMarker(uint64_t marker_)
```

Границы Ctags · строки 93484–93488

```
93486 Записывает в marker значение marker_
93487 Возвращает std::move( *this )
```

<a id="sym-1966969"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator VkPerformanceMarkerInfoINTEL const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93491 · function

```
VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator VkPerformanceMarkerInfoINTEL const&() const
```

Границы Ctags · строки 93491–93494

```
93493 Возвращает *reinterpret_cast<const VkPerformanceMarkerInfoINTEL *>( this )
```

<a id="sym-1966970"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator VkPerformanceMarkerInfoINTEL&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93496 · function

```
VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator VkPerformanceMarkerInfoINTEL&()
```

Границы Ctags · строки 93496–93499

```
93498 Возвращает *reinterpret_cast<VkPerformanceMarkerInfoINTEL *>( this )
```

<a id="sym-1966971"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator VkPerformanceMarkerInfoINTEL const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93501 · function

```
VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator VkPerformanceMarkerInfoINTEL const*() const
```

Границы Ctags · строки 93501–93504

```
93503 Возвращает reinterpret_cast<const VkPerformanceMarkerInfoINTEL *>( this )
```

<a id="sym-1966972"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator VkPerformanceMarkerInfoINTEL*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93506 · function

```
VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator VkPerformanceMarkerInfoINTEL*()
```

Границы Ctags · строки 93506–93509

```
93508 Возвращает reinterpret_cast<VkPerformanceMarkerInfoINTEL *>( this )
```

<a id="sym-1966973"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93512 · function

```
std::tuple<StructureType const &,const void * const &,uint64_t const &> VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, marker . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93512–93515

```
93514 Возвращает std::tie( sType, pNext, marker )
```

<a id="sym-1966974"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93519 · prototype

```
auto VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator <=>(PerformanceMarkerInfoINTEL const &) const
```

Явное объявление · строки 93519–93519

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966975"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93521 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator ==(PerformanceMarkerInfoINTEL const & rhs) const
```

AST · строки 93521–93528

```
93523 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
93524   Возвращает this->reflect() == rhs.reflect()
93525   Ветка препроцессора — # else
93526     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( marker == rhs.marker )
```

<a id="sym-1966976"></a>

## VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93530 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL::operator !=(PerformanceMarkerInfoINTEL const & rhs) const
```

AST · строки 93530–93533

```
93532 Возвращает !operator==( rhs )
```

<a id="sym-1966977"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::PerformanceOverrideInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93565 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::PerformanceOverrideInfoINTEL(PerformanceOverrideTypeINTEL type_=PerformanceOverrideTypeINTEL::eNullHardware,Bool32 enable_={},uint64_t parameter_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 93565–93574

```
93573 Пустое тело функции.
```

<a id="sym-1966978"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::PerformanceOverrideInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93576 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::PerformanceOverrideInfoINTEL(PerformanceOverrideInfoINTEL const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966979"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::PerformanceOverrideInfoINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93578 · function

```
VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::PerformanceOverrideInfoINTEL(VkPerformanceOverrideInfoINTEL const & rhs)
```

AST · строки 93578–93581

```
93579 Инициализирует — : PerformanceOverrideInfoINTEL( *reinterpret_cast<PerformanceOverrideInfoINTEL const *>( &rhs ) )
93580 Пустое тело функции.
```

<a id="sym-1966980"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93583 · prototype

```
PerformanceOverrideInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator =(PerformanceOverrideInfoINTEL const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1966981"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93586 · function

```
PerformanceOverrideInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator =(VkPerformanceOverrideInfoINTEL const & rhs)
```

Границы Ctags · строки 93586–93590

```
93588 Записывает в *this значение *reinterpret_cast<PerformanceOverrideInfoINTEL const *>( &rhs )
93589 Возвращает *this
```

<a id="sym-1966982"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93593 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceOverrideInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::setPNext(const void * pNext_)
```

Границы Ctags · строки 93593–93597

```
93595 Записывает в pNext значение pNext_
93596 Возвращает *this
```

<a id="sym-1966983"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93599 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceOverrideInfoINTEL && VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::setPNext(const void * pNext_)
```

Границы Ctags · строки 93599–93603

```
93601 Записывает в pNext значение pNext_
93602 Возвращает std::move( *this )
```

<a id="sym-1966984"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93605 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceOverrideInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::setType(PerformanceOverrideTypeINTEL type_)
```

Границы Ctags · строки 93605–93609

```
93607 Записывает в type значение type_
93608 Возвращает *this
```

<a id="sym-1966985"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::setType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93611 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceOverrideInfoINTEL && VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::setType(PerformanceOverrideTypeINTEL type_)
```

Границы Ctags · строки 93611–93615

```
93613 Записывает в type значение type_
93614 Возвращает std::move( *this )
```

<a id="sym-1966986"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::setEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93617 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceOverrideInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::setEnable(Bool32 enable_)
```

Границы Ctags · строки 93617–93621

```
93619 Записывает в enable значение enable_
93620 Возвращает *this
```

<a id="sym-1966987"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::setEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93623 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceOverrideInfoINTEL && VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::setEnable(Bool32 enable_)
```

Границы Ctags · строки 93623–93627

```
93625 Записывает в enable значение enable_
93626 Возвращает std::move( *this )
```

<a id="sym-1966988"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::setParameter

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93629 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceOverrideInfoINTEL & VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::setParameter(uint64_t parameter_)
```

Границы Ctags · строки 93629–93633

```
93631 Записывает в parameter значение parameter_
93632 Возвращает *this
```

<a id="sym-1966989"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::setParameter

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93635 · function

```
VULKAN_HPP_CONSTEXPR_14 PerformanceOverrideInfoINTEL && VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::setParameter(uint64_t parameter_)
```

Границы Ctags · строки 93635–93639

```
93637 Записывает в parameter значение parameter_
93638 Возвращает std::move( *this )
```

<a id="sym-1966990"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator VkPerformanceOverrideInfoINTEL const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93642 · function

```
VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator VkPerformanceOverrideInfoINTEL const&() const
```

Границы Ctags · строки 93642–93645

```
93644 Возвращает *reinterpret_cast<const VkPerformanceOverrideInfoINTEL *>( this )
```

<a id="sym-1966991"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator VkPerformanceOverrideInfoINTEL&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93647 · function

```
VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator VkPerformanceOverrideInfoINTEL&()
```

Границы Ctags · строки 93647–93650

```
93649 Возвращает *reinterpret_cast<VkPerformanceOverrideInfoINTEL *>( this )
```

<a id="sym-1966992"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator VkPerformanceOverrideInfoINTEL const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93652 · function

```
VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator VkPerformanceOverrideInfoINTEL const*() const
```

Границы Ctags · строки 93652–93655

```
93654 Возвращает reinterpret_cast<const VkPerformanceOverrideInfoINTEL *>( this )
```

<a id="sym-1966993"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator VkPerformanceOverrideInfoINTEL*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93657 · function

```
VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator VkPerformanceOverrideInfoINTEL*()
```

Границы Ctags · строки 93657–93660

```
93659 Возвращает reinterpret_cast<VkPerformanceOverrideInfoINTEL *>( this )
```

<a id="sym-1966994"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93664 · function

```
std::tuple<StructureType const &,const void * const &,PerformanceOverrideTypeINTEL const &,Bool32 const &,uint64_t const &> VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, type, enable, parameter . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93664–93667

```
93666 Возвращает std::tie( sType, pNext, type, enable, parameter )
```

<a id="sym-1966995"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93671 · prototype

```
auto VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator <=>(PerformanceOverrideInfoINTEL const &) const
```

Явное объявление · строки 93671–93671

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1966996"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93673 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator ==(PerformanceOverrideInfoINTEL const & rhs) const
```

AST · строки 93673–93680

```
93675 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
93676   Возвращает this->reflect() == rhs.reflect()
93677   Ветка препроцессора — # else
93678     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( type == rhs.type ) && ( enable == rhs.enable ) && ( parameter == rhs.parameter )
```

<a id="sym-1966997"></a>

## VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93682 · function

```
bool VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL::operator !=(PerformanceOverrideInfoINTEL const & rhs) const
```

AST · строки 93682–93685

```
93684 Возвращает !operator==( rhs )
```

<a id="sym-1966998"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::PerformanceQuerySubmitInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93720 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::PerformanceQuerySubmitInfoKHR(uint32_t counterPassIndex_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 93720–93724

```
93723 Пустое тело функции.
```

<a id="sym-1966999"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::PerformanceQuerySubmitInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93726 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::PerformanceQuerySubmitInfoKHR(PerformanceQuerySubmitInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1967000"></a>

## VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::PerformanceQuerySubmitInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 93728 · function

```
VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR::PerformanceQuerySubmitInfoKHR(VkPerformanceQuerySubmitInfoKHR const & rhs)
```

AST · строки 93728–93731

```
93729 Инициализирует — : PerformanceQuerySubmitInfoKHR( *reinterpret_cast<PerformanceQuerySubmitInfoKHR const *>( &rhs ) )
93730 Пустое тело функции.
```

