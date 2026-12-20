# Записи 1956001–1957000

[По модулям](README.md) · [Предыдущий том](symbols-1956.md) · [Следующий том](symbols-1958.md)

<a id="sym-1956001"></a>

## VULKAN_HPP_NAMESPACE::BaseInStructure::BaseInStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10417 · prototype

```
VULKAN_HPP_NAMESPACE::BaseInStructure::BaseInStructure(BaseInStructure const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956002"></a>

## VULKAN_HPP_NAMESPACE::BaseInStructure::BaseInStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10419 · function

```
VULKAN_HPP_NAMESPACE::BaseInStructure::BaseInStructure(VkBaseInStructure const & rhs)
```

AST · строки 10419–10419

```
10419 Инициализирует — : BaseInStructure( *reinterpret_cast<BaseInStructure const *>( &rhs ) )
10419 Пустое тело функции.
```

<a id="sym-1956003"></a>

## VULKAN_HPP_NAMESPACE::BaseInStructure::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10421 · prototype

```
BaseInStructure & VULKAN_HPP_NAMESPACE::BaseInStructure::operator =(BaseInStructure const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956004"></a>

## VULKAN_HPP_NAMESPACE::BaseInStructure::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10424 · function

```
BaseInStructure & VULKAN_HPP_NAMESPACE::BaseInStructure::operator =(VkBaseInStructure const & rhs)
```

Границы Ctags · строки 10424–10428

```
10426 Записывает в *this значение *reinterpret_cast<BaseInStructure const *>( &rhs )
10427 Возвращает *this
```

<a id="sym-1956005"></a>

## VULKAN_HPP_NAMESPACE::BaseInStructure::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10431 · function

```
VULKAN_HPP_CONSTEXPR_14 BaseInStructure & VULKAN_HPP_NAMESPACE::BaseInStructure::setPNext(const struct BaseInStructure * pNext_)
```

Границы Ctags · строки 10431–10435

```
10433 Записывает в pNext значение pNext_
10434 Возвращает *this
```

<a id="sym-1956006"></a>

## VULKAN_HPP_NAMESPACE::BaseInStructure::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10437 · function

```
VULKAN_HPP_CONSTEXPR_14 BaseInStructure && VULKAN_HPP_NAMESPACE::BaseInStructure::setPNext(const struct BaseInStructure * pNext_)
```

Границы Ctags · строки 10437–10441

```
10439 Записывает в pNext значение pNext_
10440 Возвращает std::move( *this )
```

<a id="sym-1956007"></a>

## VULKAN_HPP_NAMESPACE::BaseInStructure::operator VkBaseInStructure const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10444 · function

```
VULKAN_HPP_NAMESPACE::BaseInStructure::operator VkBaseInStructure const&() const
```

Границы Ctags · строки 10444–10447

```
10446 Возвращает *reinterpret_cast<const VkBaseInStructure *>( this )
```

<a id="sym-1956008"></a>

## VULKAN_HPP_NAMESPACE::BaseInStructure::operator VkBaseInStructure&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10449 · function

```
VULKAN_HPP_NAMESPACE::BaseInStructure::operator VkBaseInStructure&()
```

Границы Ctags · строки 10449–10452

```
10451 Возвращает *reinterpret_cast<VkBaseInStructure *>( this )
```

<a id="sym-1956009"></a>

## VULKAN_HPP_NAMESPACE::BaseInStructure::operator VkBaseInStructure const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10454 · function

```
VULKAN_HPP_NAMESPACE::BaseInStructure::operator VkBaseInStructure const*() const
```

Границы Ctags · строки 10454–10457

```
10456 Возвращает reinterpret_cast<const VkBaseInStructure *>( this )
```

<a id="sym-1956010"></a>

## VULKAN_HPP_NAMESPACE::BaseInStructure::operator VkBaseInStructure*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10459 · function

```
VULKAN_HPP_NAMESPACE::BaseInStructure::operator VkBaseInStructure*()
```

Границы Ctags · строки 10459–10462

```
10461 Возвращает reinterpret_cast<VkBaseInStructure *>( this )
```

<a id="sym-1956011"></a>

## VULKAN_HPP_NAMESPACE::BaseInStructure::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10465 · function

```
std::tuple<StructureType const &,const struct BaseInStructure * const &> VULKAN_HPP_NAMESPACE::BaseInStructure::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10465–10468

```
10467 Возвращает std::tie( sType, pNext )
```

<a id="sym-1956012"></a>

## VULKAN_HPP_NAMESPACE::BaseInStructure::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10472 · prototype

```
auto VULKAN_HPP_NAMESPACE::BaseInStructure::operator <=>(BaseInStructure const &) const
```

Явное объявление · строки 10472–10472

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956013"></a>

## VULKAN_HPP_NAMESPACE::BaseInStructure::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10474 · function

```
bool VULKAN_HPP_NAMESPACE::BaseInStructure::operator ==(BaseInStructure const & rhs) const
```

AST · строки 10474–10481

```
10476 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
10477   Возвращает this->reflect() == rhs.reflect()
10478   Ветка препроцессора — # else
10479     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext )
```

<a id="sym-1956014"></a>

## VULKAN_HPP_NAMESPACE::BaseInStructure::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10483 · function

```
bool VULKAN_HPP_NAMESPACE::BaseInStructure::operator !=(BaseInStructure const & rhs) const
```

AST · строки 10483–10486

```
10485 Возвращает !operator==( rhs )
```

<a id="sym-1956015"></a>

## VULKAN_HPP_NAMESPACE::BaseOutStructure::BaseOutStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10508 · function

```
VULKAN_HPP_NAMESPACE::BaseOutStructure::BaseOutStructure(StructureType sType_=StructureType::eApplicationInfo,struct BaseOutStructure * pNext_=nullptr)
```

AST · строки 10508–10512

```
10509 Инициализирует — : sType{ sType_ } , pNext{ pNext_ }
10511 Пустое тело функции.
```

<a id="sym-1956016"></a>

## VULKAN_HPP_NAMESPACE::BaseOutStructure::BaseOutStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10514 · prototype

```
VULKAN_HPP_NAMESPACE::BaseOutStructure::BaseOutStructure(BaseOutStructure const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956017"></a>

## VULKAN_HPP_NAMESPACE::BaseOutStructure::BaseOutStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10516 · function

```
VULKAN_HPP_NAMESPACE::BaseOutStructure::BaseOutStructure(VkBaseOutStructure const & rhs)
```

AST · строки 10516–10516

```
10516 Инициализирует — : BaseOutStructure( *reinterpret_cast<BaseOutStructure const *>( &rhs ) )
10516 Пустое тело функции.
```

<a id="sym-1956018"></a>

## VULKAN_HPP_NAMESPACE::BaseOutStructure::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10518 · prototype

```
BaseOutStructure & VULKAN_HPP_NAMESPACE::BaseOutStructure::operator =(BaseOutStructure const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956019"></a>

## VULKAN_HPP_NAMESPACE::BaseOutStructure::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10521 · function

```
BaseOutStructure & VULKAN_HPP_NAMESPACE::BaseOutStructure::operator =(VkBaseOutStructure const & rhs)
```

Границы Ctags · строки 10521–10525

```
10523 Записывает в *this значение *reinterpret_cast<BaseOutStructure const *>( &rhs )
10524 Возвращает *this
```

<a id="sym-1956020"></a>

## VULKAN_HPP_NAMESPACE::BaseOutStructure::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10528 · function

```
VULKAN_HPP_CONSTEXPR_14 BaseOutStructure & VULKAN_HPP_NAMESPACE::BaseOutStructure::setPNext(struct BaseOutStructure * pNext_)
```

Границы Ctags · строки 10528–10532

```
10530 Записывает в pNext значение pNext_
10531 Возвращает *this
```

<a id="sym-1956021"></a>

## VULKAN_HPP_NAMESPACE::BaseOutStructure::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10534 · function

```
VULKAN_HPP_CONSTEXPR_14 BaseOutStructure && VULKAN_HPP_NAMESPACE::BaseOutStructure::setPNext(struct BaseOutStructure * pNext_)
```

Границы Ctags · строки 10534–10538

```
10536 Записывает в pNext значение pNext_
10537 Возвращает std::move( *this )
```

<a id="sym-1956022"></a>

## VULKAN_HPP_NAMESPACE::BaseOutStructure::operator VkBaseOutStructure const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10541 · function

```
VULKAN_HPP_NAMESPACE::BaseOutStructure::operator VkBaseOutStructure const&() const
```

Границы Ctags · строки 10541–10544

```
10543 Возвращает *reinterpret_cast<const VkBaseOutStructure *>( this )
```

<a id="sym-1956023"></a>

## VULKAN_HPP_NAMESPACE::BaseOutStructure::operator VkBaseOutStructure&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10546 · function

```
VULKAN_HPP_NAMESPACE::BaseOutStructure::operator VkBaseOutStructure&()
```

Границы Ctags · строки 10546–10549

```
10548 Возвращает *reinterpret_cast<VkBaseOutStructure *>( this )
```

<a id="sym-1956024"></a>

## VULKAN_HPP_NAMESPACE::BaseOutStructure::operator VkBaseOutStructure const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10551 · function

```
VULKAN_HPP_NAMESPACE::BaseOutStructure::operator VkBaseOutStructure const*() const
```

Границы Ctags · строки 10551–10554

```
10553 Возвращает reinterpret_cast<const VkBaseOutStructure *>( this )
```

<a id="sym-1956025"></a>

## VULKAN_HPP_NAMESPACE::BaseOutStructure::operator VkBaseOutStructure*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10556 · function

```
VULKAN_HPP_NAMESPACE::BaseOutStructure::operator VkBaseOutStructure*()
```

Границы Ctags · строки 10556–10559

```
10558 Возвращает reinterpret_cast<VkBaseOutStructure *>( this )
```

<a id="sym-1956026"></a>

## VULKAN_HPP_NAMESPACE::BaseOutStructure::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10562 · function

```
std::tuple<StructureType const &,struct BaseOutStructure * const &> VULKAN_HPP_NAMESPACE::BaseOutStructure::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10562–10565

```
10564 Возвращает std::tie( sType, pNext )
```

<a id="sym-1956027"></a>

## VULKAN_HPP_NAMESPACE::BaseOutStructure::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10569 · prototype

```
auto VULKAN_HPP_NAMESPACE::BaseOutStructure::operator <=>(BaseOutStructure const &) const
```

Явное объявление · строки 10569–10569

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956028"></a>

## VULKAN_HPP_NAMESPACE::BaseOutStructure::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10571 · function

```
bool VULKAN_HPP_NAMESPACE::BaseOutStructure::operator ==(BaseOutStructure const & rhs) const
```

AST · строки 10571–10578

```
10573 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
10574   Возвращает this->reflect() == rhs.reflect()
10575   Ветка препроцессора — # else
10576     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext )
```

<a id="sym-1956029"></a>

## VULKAN_HPP_NAMESPACE::BaseOutStructure::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10580 · function

```
bool VULKAN_HPP_NAMESPACE::BaseOutStructure::operator !=(BaseOutStructure const & rhs) const
```

AST · строки 10580–10583

```
10582 Возвращает !operator==( rhs )
```

<a id="sym-1956030"></a>

## VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::BeginCustomResolveInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10608 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::BeginCustomResolveInfoEXT(void * pNext_=nullptr)
```

Границы Ctags · строки 10608–10608

```
10608 Пустое тело функции.
```

<a id="sym-1956031"></a>

## VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::BeginCustomResolveInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10610 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::BeginCustomResolveInfoEXT(BeginCustomResolveInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956032"></a>

## VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::BeginCustomResolveInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10612 · function

```
VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::BeginCustomResolveInfoEXT(VkBeginCustomResolveInfoEXT const & rhs)
```

AST · строки 10612–10615

```
10613 Инициализирует — : BeginCustomResolveInfoEXT( *reinterpret_cast<BeginCustomResolveInfoEXT const *>( &rhs ) )
10614 Пустое тело функции.
```

<a id="sym-1956033"></a>

## VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10617 · prototype

```
BeginCustomResolveInfoEXT & VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator =(BeginCustomResolveInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956034"></a>

## VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10620 · function

```
BeginCustomResolveInfoEXT & VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator =(VkBeginCustomResolveInfoEXT const & rhs)
```

Границы Ctags · строки 10620–10624

```
10622 Записывает в *this значение *reinterpret_cast<BeginCustomResolveInfoEXT const *>( &rhs )
10623 Возвращает *this
```

<a id="sym-1956035"></a>

## VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10627 · function

```
VULKAN_HPP_CONSTEXPR_14 BeginCustomResolveInfoEXT & VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 10627–10631

```
10629 Записывает в pNext значение pNext_
10630 Возвращает *this
```

<a id="sym-1956036"></a>

## VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10633 · function

```
VULKAN_HPP_CONSTEXPR_14 BeginCustomResolveInfoEXT && VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 10633–10637

```
10635 Записывает в pNext значение pNext_
10636 Возвращает std::move( *this )
```

<a id="sym-1956037"></a>

## VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator VkBeginCustomResolveInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10640 · function

```
VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator VkBeginCustomResolveInfoEXT const&() const
```

Границы Ctags · строки 10640–10643

```
10642 Возвращает *reinterpret_cast<const VkBeginCustomResolveInfoEXT *>( this )
```

<a id="sym-1956038"></a>

## VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator VkBeginCustomResolveInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10645 · function

```
VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator VkBeginCustomResolveInfoEXT&()
```

Границы Ctags · строки 10645–10648

```
10647 Возвращает *reinterpret_cast<VkBeginCustomResolveInfoEXT *>( this )
```

<a id="sym-1956039"></a>

## VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator VkBeginCustomResolveInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10650 · function

```
VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator VkBeginCustomResolveInfoEXT const*() const
```

Границы Ctags · строки 10650–10653

```
10652 Возвращает reinterpret_cast<const VkBeginCustomResolveInfoEXT *>( this )
```

<a id="sym-1956040"></a>

## VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator VkBeginCustomResolveInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10655 · function

```
VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator VkBeginCustomResolveInfoEXT*()
```

Границы Ctags · строки 10655–10658

```
10657 Возвращает reinterpret_cast<VkBeginCustomResolveInfoEXT *>( this )
```

<a id="sym-1956041"></a>

## VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10661 · function

```
std::tuple<StructureType const &,void * const &> VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 10661–10664

```
10663 Возвращает std::tie( sType, pNext )
```

<a id="sym-1956042"></a>

## VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10668 · prototype

```
auto VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator <=>(BeginCustomResolveInfoEXT const &) const
```

Явное объявление · строки 10668–10668

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956043"></a>

## VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10670 · function

```
bool VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator ==(BeginCustomResolveInfoEXT const & rhs) const
```

AST · строки 10670–10677

```
10672 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
10673   Возвращает this->reflect() == rhs.reflect()
10674   Ветка препроцессора — # else
10675     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext )
```

<a id="sym-1956044"></a>

## VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10679 · function

```
bool VULKAN_HPP_NAMESPACE::BeginCustomResolveInfoEXT::operator !=(BeginCustomResolveInfoEXT const & rhs) const
```

AST · строки 10679–10682

```
10681 Возвращает !operator==( rhs )
```

<a id="sym-1956045"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::BindAccelerationStructureMemoryInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10714 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::BindAccelerationStructureMemoryInfoNV(AccelerationStructureNV accelerationStructure_={},DeviceMemory memory_={},DeviceSize memoryOffset_={},uint32_t deviceIndexCount_={},const uint32_t * pDeviceIndices_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 10714–10727

```
10726 Пустое тело функции.
```

<a id="sym-1956046"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::BindAccelerationStructureMemoryInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10729 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::BindAccelerationStructureMemoryInfoNV(BindAccelerationStructureMemoryInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956047"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::BindAccelerationStructureMemoryInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10731 · function

```
VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::BindAccelerationStructureMemoryInfoNV(VkBindAccelerationStructureMemoryInfoNV const & rhs)
```

AST · строки 10731–10734

```
10732 Инициализирует — : BindAccelerationStructureMemoryInfoNV( *reinterpret_cast<BindAccelerationStructureMemoryInfoNV const *>( &rhs ) )
10733 Пустое тело функции.
```

<a id="sym-1956048"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::BindAccelerationStructureMemoryInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10737 · function

```
VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::BindAccelerationStructureMemoryInfoNV(AccelerationStructureNV accelerationStructure_,DeviceMemory memory_,DeviceSize memoryOffset_,ArrayProxyNoTemporaries<const uint32_t> const & deviceIndices_,const void * pNext_=nullptr)
```

AST · строки 10737–10749

```
10742 Инициализирует — : pNext( pNext_ ) , accelerationStructure( accelerationStructure_ ) , memory( memory_ ) , memoryOffset( memoryOffset_ ) , deviceIndexCount( static_cast<uint32_t>( deviceIndices_.size() ) ) , pDeviceIndices( deviceIndices_.data() )
10748 Пустое тело функции.
```

<a id="sym-1956049"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10752 · prototype

```
BindAccelerationStructureMemoryInfoNV & VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator =(BindAccelerationStructureMemoryInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956050"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10755 · function

```
BindAccelerationStructureMemoryInfoNV & VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator =(VkBindAccelerationStructureMemoryInfoNV const & rhs)
```

Границы Ctags · строки 10755–10759

```
10757 Записывает в *this значение *reinterpret_cast<BindAccelerationStructureMemoryInfoNV const *>( &rhs )
10758 Возвращает *this
```

<a id="sym-1956051"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10762 · function

```
VULKAN_HPP_CONSTEXPR_14 BindAccelerationStructureMemoryInfoNV & VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 10762–10766

```
10764 Записывает в pNext значение pNext_
10765 Возвращает *this
```

<a id="sym-1956052"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10768 · function

```
VULKAN_HPP_CONSTEXPR_14 BindAccelerationStructureMemoryInfoNV && VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 10768–10772

```
10770 Записывает в pNext значение pNext_
10771 Возвращает std::move( *this )
```

<a id="sym-1956053"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10774 · function

```
VULKAN_HPP_CONSTEXPR_14 BindAccelerationStructureMemoryInfoNV & VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setAccelerationStructure(AccelerationStructureNV accelerationStructure_)
```

Границы Ctags · строки 10774–10779

```
10777 Записывает в accelerationStructure значение accelerationStructure_
10778 Возвращает *this
```

<a id="sym-1956054"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setAccelerationStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10781 · function

```
VULKAN_HPP_CONSTEXPR_14 BindAccelerationStructureMemoryInfoNV && VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setAccelerationStructure(AccelerationStructureNV accelerationStructure_)
```

Границы Ctags · строки 10781–10786

```
10784 Записывает в accelerationStructure значение accelerationStructure_
10785 Возвращает std::move( *this )
```

<a id="sym-1956055"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10788 · function

```
VULKAN_HPP_CONSTEXPR_14 BindAccelerationStructureMemoryInfoNV & VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 10788–10792

```
10790 Записывает в memory значение memory_
10791 Возвращает *this
```

<a id="sym-1956056"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10794 · function

```
VULKAN_HPP_CONSTEXPR_14 BindAccelerationStructureMemoryInfoNV && VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 10794–10798

```
10796 Записывает в memory значение memory_
10797 Возвращает std::move( *this )
```

<a id="sym-1956057"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setMemoryOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10800 · function

```
VULKAN_HPP_CONSTEXPR_14 BindAccelerationStructureMemoryInfoNV & VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setMemoryOffset(DeviceSize memoryOffset_)
```

Границы Ctags · строки 10800–10804

```
10802 Записывает в memoryOffset значение memoryOffset_
10803 Возвращает *this
```

<a id="sym-1956058"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setMemoryOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10806 · function

```
VULKAN_HPP_CONSTEXPR_14 BindAccelerationStructureMemoryInfoNV && VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setMemoryOffset(DeviceSize memoryOffset_)
```

Границы Ctags · строки 10806–10810

```
10808 Записывает в memoryOffset значение memoryOffset_
10809 Возвращает std::move( *this )
```

<a id="sym-1956059"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setDeviceIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10812 · function

```
VULKAN_HPP_CONSTEXPR_14 BindAccelerationStructureMemoryInfoNV & VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setDeviceIndexCount(uint32_t deviceIndexCount_)
```

Границы Ctags · строки 10812–10816

```
10814 Записывает в deviceIndexCount значение deviceIndexCount_
10815 Возвращает *this
```

<a id="sym-1956060"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setDeviceIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10818 · function

```
VULKAN_HPP_CONSTEXPR_14 BindAccelerationStructureMemoryInfoNV && VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setDeviceIndexCount(uint32_t deviceIndexCount_)
```

Границы Ctags · строки 10818–10822

```
10820 Записывает в deviceIndexCount значение deviceIndexCount_
10821 Возвращает std::move( *this )
```

<a id="sym-1956061"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setPDeviceIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10824 · function

```
VULKAN_HPP_CONSTEXPR_14 BindAccelerationStructureMemoryInfoNV & VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setPDeviceIndices(const uint32_t * pDeviceIndices_)
```

Границы Ctags · строки 10824–10828

```
10826 Записывает в pDeviceIndices значение pDeviceIndices_
10827 Возвращает *this
```

<a id="sym-1956062"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setPDeviceIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10830 · function

```
VULKAN_HPP_CONSTEXPR_14 BindAccelerationStructureMemoryInfoNV && VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setPDeviceIndices(const uint32_t * pDeviceIndices_)
```

Границы Ctags · строки 10830–10834

```
10832 Записывает в pDeviceIndices значение pDeviceIndices_
10833 Возвращает std::move( *this )
```

<a id="sym-1956063"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setDeviceIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10837 · function

```
BindAccelerationStructureMemoryInfoNV & VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::setDeviceIndices(ArrayProxyNoTemporaries<const uint32_t> const & deviceIndices_)
```

Границы Ctags · строки 10837–10842

```
10839 Записывает в deviceIndexCount значение static_cast<uint32_t>( deviceIndices_.size() )
10840 Записывает в pDeviceIndices значение deviceIndices_.data()
10841 Возвращает *this
```

<a id="sym-1956064"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator VkBindAccelerationStructureMemoryInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10846 · function

```
VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator VkBindAccelerationStructureMemoryInfoNV const&() const
```

Границы Ctags · строки 10846–10849

```
10848 Возвращает *reinterpret_cast<const VkBindAccelerationStructureMemoryInfoNV *>( this )
```

<a id="sym-1956065"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator VkBindAccelerationStructureMemoryInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10851 · function

```
VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator VkBindAccelerationStructureMemoryInfoNV&()
```

Границы Ctags · строки 10851–10854

```
10853 Возвращает *reinterpret_cast<VkBindAccelerationStructureMemoryInfoNV *>( this )
```

<a id="sym-1956066"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator VkBindAccelerationStructureMemoryInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10856 · function

```
VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator VkBindAccelerationStructureMemoryInfoNV const*() const
```

Границы Ctags · строки 10856–10859

```
10858 Возвращает reinterpret_cast<const VkBindAccelerationStructureMemoryInfoNV *>( this )
```

<a id="sym-1956067"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator VkBindAccelerationStructureMemoryInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10861 · function

```
VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator VkBindAccelerationStructureMemoryInfoNV*()
```

Границы Ctags · строки 10861–10864

```
10863 Возвращает reinterpret_cast<VkBindAccelerationStructureMemoryInfoNV *>( this )
```

<a id="sym-1956068"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10874 · function

```
VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, accelerationStructure, memory, memoryOffset, deviceIndexCount, pDeviceIndices . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10874–10877

```
10876 Возвращает std::tie( sType, pNext, accelerationStructure, memory, memoryOffset, deviceIndexCount, pDeviceIndices )
```

<a id="sym-1956069"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10881 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator <=>(BindAccelerationStructureMemoryInfoNV const &) const
```

Явное объявление · строки 10881–10881

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956070"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10883 · function

```
bool VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator ==(BindAccelerationStructureMemoryInfoNV const & rhs) const
```

AST · строки 10883–10891

```
10885 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
10886   Возвращает this->reflect() == rhs.reflect()
10887   Ветка препроцессора — # else
10888     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( accelerationStructure == rhs.accelerationStructure ) && ( memory == rhs.memory ) && ( memoryOffset == rhs.memoryOffset ) && ( deviceIndexCount == rhs.deviceIndexCount ) && ( pDeviceIndices == rhs.pDeviceIndices )
```

<a id="sym-1956071"></a>

## VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10893 · function

```
bool VULKAN_HPP_NAMESPACE::BindAccelerationStructureMemoryInfoNV::operator !=(BindAccelerationStructureMemoryInfoNV const & rhs) const
```

AST · строки 10893–10896

```
10895 Возвращает !operator==( rhs )
```

<a id="sym-1956072"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::BindBufferMemoryDeviceGroupInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10933 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::BindBufferMemoryDeviceGroupInfo(uint32_t deviceIndexCount_={},const uint32_t * pDeviceIndices_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 10933–10940

```
10939 Пустое тело функции.
```

<a id="sym-1956073"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::BindBufferMemoryDeviceGroupInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10942 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::BindBufferMemoryDeviceGroupInfo(BindBufferMemoryDeviceGroupInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956074"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::BindBufferMemoryDeviceGroupInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10944 · function

```
VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::BindBufferMemoryDeviceGroupInfo(VkBindBufferMemoryDeviceGroupInfo const & rhs)
```

AST · строки 10944–10947

```
10945 Инициализирует — : BindBufferMemoryDeviceGroupInfo( *reinterpret_cast<BindBufferMemoryDeviceGroupInfo const *>( &rhs ) )
10946 Пустое тело функции.
```

<a id="sym-1956075"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::BindBufferMemoryDeviceGroupInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10950 · function

```
VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::BindBufferMemoryDeviceGroupInfo(ArrayProxyNoTemporaries<const uint32_t> const & deviceIndices_,const void * pNext_=nullptr)
```

AST · строки 10950–10953

```
10951 Инициализирует — : pNext( pNext_ ), deviceIndexCount( static_cast<uint32_t>( deviceIndices_.size() ) ), pDeviceIndices( deviceIndices_.data() )
10952 Пустое тело функции.
```

<a id="sym-1956076"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10956 · prototype

```
BindBufferMemoryDeviceGroupInfo & VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator =(BindBufferMemoryDeviceGroupInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956077"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10959 · function

```
BindBufferMemoryDeviceGroupInfo & VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator =(VkBindBufferMemoryDeviceGroupInfo const & rhs)
```

Границы Ctags · строки 10959–10963

```
10961 Записывает в *this значение *reinterpret_cast<BindBufferMemoryDeviceGroupInfo const *>( &rhs )
10962 Возвращает *this
```

<a id="sym-1956078"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10966 · function

```
VULKAN_HPP_CONSTEXPR_14 BindBufferMemoryDeviceGroupInfo & VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 10966–10970

```
10968 Записывает в pNext значение pNext_
10969 Возвращает *this
```

<a id="sym-1956079"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10972 · function

```
VULKAN_HPP_CONSTEXPR_14 BindBufferMemoryDeviceGroupInfo && VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 10972–10976

```
10974 Записывает в pNext значение pNext_
10975 Возвращает std::move( *this )
```

<a id="sym-1956080"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::setDeviceIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10978 · function

```
VULKAN_HPP_CONSTEXPR_14 BindBufferMemoryDeviceGroupInfo & VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::setDeviceIndexCount(uint32_t deviceIndexCount_)
```

Границы Ctags · строки 10978–10982

```
10980 Записывает в deviceIndexCount значение deviceIndexCount_
10981 Возвращает *this
```

<a id="sym-1956081"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::setDeviceIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10984 · function

```
VULKAN_HPP_CONSTEXPR_14 BindBufferMemoryDeviceGroupInfo && VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::setDeviceIndexCount(uint32_t deviceIndexCount_)
```

Границы Ctags · строки 10984–10988

```
10986 Записывает в deviceIndexCount значение deviceIndexCount_
10987 Возвращает std::move( *this )
```

<a id="sym-1956082"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::setPDeviceIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10990 · function

```
VULKAN_HPP_CONSTEXPR_14 BindBufferMemoryDeviceGroupInfo & VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::setPDeviceIndices(const uint32_t * pDeviceIndices_)
```

Границы Ctags · строки 10990–10994

```
10992 Записывает в pDeviceIndices значение pDeviceIndices_
10993 Возвращает *this
```

<a id="sym-1956083"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::setPDeviceIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 10996 · function

```
VULKAN_HPP_CONSTEXPR_14 BindBufferMemoryDeviceGroupInfo && VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::setPDeviceIndices(const uint32_t * pDeviceIndices_)
```

Границы Ctags · строки 10996–11000

```
10998 Записывает в pDeviceIndices значение pDeviceIndices_
10999 Возвращает std::move( *this )
```

<a id="sym-1956084"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::setDeviceIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11003 · function

```
BindBufferMemoryDeviceGroupInfo & VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::setDeviceIndices(ArrayProxyNoTemporaries<const uint32_t> const & deviceIndices_)
```

Границы Ctags · строки 11003–11008

```
11005 Записывает в deviceIndexCount значение static_cast<uint32_t>( deviceIndices_.size() )
11006 Записывает в pDeviceIndices значение deviceIndices_.data()
11007 Возвращает *this
```

<a id="sym-1956085"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator VkBindBufferMemoryDeviceGroupInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11012 · function

```
VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator VkBindBufferMemoryDeviceGroupInfo const&() const
```

Границы Ctags · строки 11012–11015

```
11014 Возвращает *reinterpret_cast<const VkBindBufferMemoryDeviceGroupInfo *>( this )
```

<a id="sym-1956086"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator VkBindBufferMemoryDeviceGroupInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11017 · function

```
VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator VkBindBufferMemoryDeviceGroupInfo&()
```

Границы Ctags · строки 11017–11020

```
11019 Возвращает *reinterpret_cast<VkBindBufferMemoryDeviceGroupInfo *>( this )
```

<a id="sym-1956087"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator VkBindBufferMemoryDeviceGroupInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11022 · function

```
VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator VkBindBufferMemoryDeviceGroupInfo const*() const
```

Границы Ctags · строки 11022–11025

```
11024 Возвращает reinterpret_cast<const VkBindBufferMemoryDeviceGroupInfo *>( this )
```

<a id="sym-1956088"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator VkBindBufferMemoryDeviceGroupInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11027 · function

```
VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator VkBindBufferMemoryDeviceGroupInfo*()
```

Границы Ctags · строки 11027–11030

```
11029 Возвращает reinterpret_cast<VkBindBufferMemoryDeviceGroupInfo *>( this )
```

<a id="sym-1956089"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11033 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const uint32_t * const &> VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, deviceIndexCount, pDeviceIndices . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11033–11036

```
11035 Возвращает std::tie( sType, pNext, deviceIndexCount, pDeviceIndices )
```

<a id="sym-1956090"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11040 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator <=>(BindBufferMemoryDeviceGroupInfo const &) const
```

Явное объявление · строки 11040–11040

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956091"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11042 · function

```
bool VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator ==(BindBufferMemoryDeviceGroupInfo const & rhs) const
```

AST · строки 11042–11049

```
11044 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
11045   Возвращает this->reflect() == rhs.reflect()
11046   Ветка препроцессора — # else
11047     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( deviceIndexCount == rhs.deviceIndexCount ) && ( pDeviceIndices == rhs.pDeviceIndices )
```

<a id="sym-1956092"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11051 · function

```
bool VULKAN_HPP_NAMESPACE::BindBufferMemoryDeviceGroupInfo::operator !=(BindBufferMemoryDeviceGroupInfo const & rhs) const
```

AST · строки 11051–11054

```
11053 Возвращает !operator==( rhs )
```

<a id="sym-1956093"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::BindBufferMemoryInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11090 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::BindBufferMemoryInfo(Buffer buffer_={},DeviceMemory memory_={},DeviceSize memoryOffset_={},const void * pNext_=nullptr)
```

AST · строки 11090–11096

```
11091 Инициализирует — : pNext{ pNext_ } , buffer{ buffer_ } , memory{ memory_ } , memoryOffset{ memoryOffset_ }
11095 Пустое тело функции.
```

<a id="sym-1956094"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::BindBufferMemoryInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11098 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::BindBufferMemoryInfo(BindBufferMemoryInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956095"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::BindBufferMemoryInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11100 · function

```
VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::BindBufferMemoryInfo(VkBindBufferMemoryInfo const & rhs)
```

AST · строки 11100–11103

```
11101 Инициализирует — : BindBufferMemoryInfo( *reinterpret_cast<BindBufferMemoryInfo const *>( &rhs ) )
11102 Пустое тело функции.
```

<a id="sym-1956096"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11105 · prototype

```
BindBufferMemoryInfo & VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator =(BindBufferMemoryInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956097"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11108 · function

```
BindBufferMemoryInfo & VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator =(VkBindBufferMemoryInfo const & rhs)
```

Границы Ctags · строки 11108–11112

```
11110 Записывает в *this значение *reinterpret_cast<BindBufferMemoryInfo const *>( &rhs )
11111 Возвращает *this
```

<a id="sym-1956098"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11115 · function

```
VULKAN_HPP_CONSTEXPR_14 BindBufferMemoryInfo & VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 11115–11119

```
11117 Записывает в pNext значение pNext_
11118 Возвращает *this
```

<a id="sym-1956099"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11121 · function

```
VULKAN_HPP_CONSTEXPR_14 BindBufferMemoryInfo && VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 11121–11125

```
11123 Записывает в pNext значение pNext_
11124 Возвращает std::move( *this )
```

<a id="sym-1956100"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11127 · function

```
VULKAN_HPP_CONSTEXPR_14 BindBufferMemoryInfo & VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 11127–11131

```
11129 Записывает в buffer значение buffer_
11130 Возвращает *this
```

<a id="sym-1956101"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11133 · function

```
VULKAN_HPP_CONSTEXPR_14 BindBufferMemoryInfo && VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 11133–11137

```
11135 Записывает в buffer значение buffer_
11136 Возвращает std::move( *this )
```

<a id="sym-1956102"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11139 · function

```
VULKAN_HPP_CONSTEXPR_14 BindBufferMemoryInfo & VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 11139–11143

```
11141 Записывает в memory значение memory_
11142 Возвращает *this
```

<a id="sym-1956103"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11145 · function

```
VULKAN_HPP_CONSTEXPR_14 BindBufferMemoryInfo && VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 11145–11149

```
11147 Записывает в memory значение memory_
11148 Возвращает std::move( *this )
```

<a id="sym-1956104"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::setMemoryOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11151 · function

```
VULKAN_HPP_CONSTEXPR_14 BindBufferMemoryInfo & VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::setMemoryOffset(DeviceSize memoryOffset_)
```

Границы Ctags · строки 11151–11155

```
11153 Записывает в memoryOffset значение memoryOffset_
11154 Возвращает *this
```

<a id="sym-1956105"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::setMemoryOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11157 · function

```
VULKAN_HPP_CONSTEXPR_14 BindBufferMemoryInfo && VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::setMemoryOffset(DeviceSize memoryOffset_)
```

Границы Ctags · строки 11157–11161

```
11159 Записывает в memoryOffset значение memoryOffset_
11160 Возвращает std::move( *this )
```

<a id="sym-1956106"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator VkBindBufferMemoryInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11164 · function

```
VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator VkBindBufferMemoryInfo const&() const
```

Границы Ctags · строки 11164–11167

```
11166 Возвращает *reinterpret_cast<const VkBindBufferMemoryInfo *>( this )
```

<a id="sym-1956107"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator VkBindBufferMemoryInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11169 · function

```
VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator VkBindBufferMemoryInfo&()
```

Границы Ctags · строки 11169–11172

```
11171 Возвращает *reinterpret_cast<VkBindBufferMemoryInfo *>( this )
```

<a id="sym-1956108"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator VkBindBufferMemoryInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11174 · function

```
VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator VkBindBufferMemoryInfo const*() const
```

Границы Ctags · строки 11174–11177

```
11176 Возвращает reinterpret_cast<const VkBindBufferMemoryInfo *>( this )
```

<a id="sym-1956109"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator VkBindBufferMemoryInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11179 · function

```
VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator VkBindBufferMemoryInfo*()
```

Границы Ctags · строки 11179–11182

```
11181 Возвращает reinterpret_cast<VkBindBufferMemoryInfo *>( this )
```

<a id="sym-1956110"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11185 · function

```
std::tuple<StructureType const &,const void * const &,Buffer const &,DeviceMemory const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, buffer, memory, memoryOffset . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11185–11188

```
11187 Возвращает std::tie( sType, pNext, buffer, memory, memoryOffset )
```

<a id="sym-1956111"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11192 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator <=>(BindBufferMemoryInfo const &) const
```

Явное объявление · строки 11192–11192

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956112"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11194 · function

```
bool VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator ==(BindBufferMemoryInfo const & rhs) const
```

AST · строки 11194–11201

```
11196 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
11197   Возвращает this->reflect() == rhs.reflect()
11198   Ветка препроцессора — # else
11199     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( buffer == rhs.buffer ) && ( memory == rhs.memory ) && ( memoryOffset == rhs.memoryOffset )
```

<a id="sym-1956113"></a>

## VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11203 · function

```
bool VULKAN_HPP_NAMESPACE::BindBufferMemoryInfo::operator !=(BindBufferMemoryInfo const & rhs) const
```

AST · строки 11203–11206

```
11205 Возвращает !operator==( rhs )
```

<a id="sym-1956114"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::BindDataGraphPipelineSessionMemoryInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11244 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::BindDataGraphPipelineSessionMemoryInfoARM(DataGraphPipelineSessionARM session_={},DataGraphPipelineSessionBindPointARM bindPoint_=DataGraphPipelineSessionBindPointARM::eTransient,uint32_t objectIndex_={},DeviceMemory memory_={},DeviceSize memoryOffset_={},const void * pNext_=nullptr)
```

AST · строки 11244–11257

```
11250 Инициализирует — : pNext{ pNext_ } , session{ session_ } , bindPoint{ bindPoint_ } , objectIndex{ objectIndex_ } , memory{ memory_ } , memoryOffset{ memoryOffset_ }
11256 Пустое тело функции.
```

<a id="sym-1956115"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::BindDataGraphPipelineSessionMemoryInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11259 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::BindDataGraphPipelineSessionMemoryInfoARM(BindDataGraphPipelineSessionMemoryInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956116"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::BindDataGraphPipelineSessionMemoryInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11261 · function

```
VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::BindDataGraphPipelineSessionMemoryInfoARM(VkBindDataGraphPipelineSessionMemoryInfoARM const & rhs)
```

AST · строки 11261–11264

```
11262 Инициализирует — : BindDataGraphPipelineSessionMemoryInfoARM( *reinterpret_cast<BindDataGraphPipelineSessionMemoryInfoARM const *>( &rhs ) )
11263 Пустое тело функции.
```

<a id="sym-1956117"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11266 · prototype

```
BindDataGraphPipelineSessionMemoryInfoARM & VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator =(BindDataGraphPipelineSessionMemoryInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956118"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11269 · function

```
BindDataGraphPipelineSessionMemoryInfoARM & VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator =(VkBindDataGraphPipelineSessionMemoryInfoARM const & rhs)
```

Границы Ctags · строки 11269–11273

```
11271 Записывает в *this значение *reinterpret_cast<BindDataGraphPipelineSessionMemoryInfoARM const *>( &rhs )
11272 Возвращает *this
```

<a id="sym-1956119"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11276 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDataGraphPipelineSessionMemoryInfoARM & VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 11276–11280

```
11278 Записывает в pNext значение pNext_
11279 Возвращает *this
```

<a id="sym-1956120"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11282 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDataGraphPipelineSessionMemoryInfoARM && VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 11282–11286

```
11284 Записывает в pNext значение pNext_
11285 Возвращает std::move( *this )
```

<a id="sym-1956121"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setSession

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11288 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDataGraphPipelineSessionMemoryInfoARM & VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setSession(DataGraphPipelineSessionARM session_)
```

Границы Ctags · строки 11288–11292

```
11290 Записывает в session значение session_
11291 Возвращает *this
```

<a id="sym-1956122"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setSession

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11294 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDataGraphPipelineSessionMemoryInfoARM && VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setSession(DataGraphPipelineSessionARM session_)
```

Границы Ctags · строки 11294–11298

```
11296 Записывает в session значение session_
11297 Возвращает std::move( *this )
```

<a id="sym-1956123"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setBindPoint

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11300 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDataGraphPipelineSessionMemoryInfoARM & VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setBindPoint(DataGraphPipelineSessionBindPointARM bindPoint_)
```

Границы Ctags · строки 11300–11304

```
11302 Записывает в bindPoint значение bindPoint_
11303 Возвращает *this
```

<a id="sym-1956124"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setBindPoint

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11306 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDataGraphPipelineSessionMemoryInfoARM && VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setBindPoint(DataGraphPipelineSessionBindPointARM bindPoint_)
```

Границы Ctags · строки 11306–11310

```
11308 Записывает в bindPoint значение bindPoint_
11309 Возвращает std::move( *this )
```

<a id="sym-1956125"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setObjectIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11312 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDataGraphPipelineSessionMemoryInfoARM & VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setObjectIndex(uint32_t objectIndex_)
```

Границы Ctags · строки 11312–11316

```
11314 Записывает в objectIndex значение objectIndex_
11315 Возвращает *this
```

<a id="sym-1956126"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setObjectIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11318 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDataGraphPipelineSessionMemoryInfoARM && VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setObjectIndex(uint32_t objectIndex_)
```

Границы Ctags · строки 11318–11322

```
11320 Записывает в objectIndex значение objectIndex_
11321 Возвращает std::move( *this )
```

<a id="sym-1956127"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11324 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDataGraphPipelineSessionMemoryInfoARM & VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 11324–11328

```
11326 Записывает в memory значение memory_
11327 Возвращает *this
```

<a id="sym-1956128"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11330 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDataGraphPipelineSessionMemoryInfoARM && VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 11330–11334

```
11332 Записывает в memory значение memory_
11333 Возвращает std::move( *this )
```

<a id="sym-1956129"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setMemoryOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11336 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDataGraphPipelineSessionMemoryInfoARM & VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setMemoryOffset(DeviceSize memoryOffset_)
```

Границы Ctags · строки 11336–11340

```
11338 Записывает в memoryOffset значение memoryOffset_
11339 Возвращает *this
```

<a id="sym-1956130"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setMemoryOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11342 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDataGraphPipelineSessionMemoryInfoARM && VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::setMemoryOffset(DeviceSize memoryOffset_)
```

Границы Ctags · строки 11342–11346

```
11344 Записывает в memoryOffset значение memoryOffset_
11345 Возвращает std::move( *this )
```

<a id="sym-1956131"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator VkBindDataGraphPipelineSessionMemoryInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11349 · function

```
VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator VkBindDataGraphPipelineSessionMemoryInfoARM const&() const
```

Границы Ctags · строки 11349–11352

```
11351 Возвращает *reinterpret_cast<const VkBindDataGraphPipelineSessionMemoryInfoARM *>( this )
```

<a id="sym-1956132"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator VkBindDataGraphPipelineSessionMemoryInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11354 · function

```
VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator VkBindDataGraphPipelineSessionMemoryInfoARM&()
```

Границы Ctags · строки 11354–11357

```
11356 Возвращает *reinterpret_cast<VkBindDataGraphPipelineSessionMemoryInfoARM *>( this )
```

<a id="sym-1956133"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator VkBindDataGraphPipelineSessionMemoryInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11359 · function

```
VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator VkBindDataGraphPipelineSessionMemoryInfoARM const*() const
```

Границы Ctags · строки 11359–11362

```
11361 Возвращает reinterpret_cast<const VkBindDataGraphPipelineSessionMemoryInfoARM *>( this )
```

<a id="sym-1956134"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator VkBindDataGraphPipelineSessionMemoryInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11364 · function

```
VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator VkBindDataGraphPipelineSessionMemoryInfoARM*()
```

Границы Ctags · строки 11364–11367

```
11366 Возвращает reinterpret_cast<VkBindDataGraphPipelineSessionMemoryInfoARM *>( this )
```

<a id="sym-1956135"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11377 · function

```
VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, session, bindPoint, objectIndex, memory, memoryOffset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11377–11380

```
11379 Возвращает std::tie( sType, pNext, session, bindPoint, objectIndex, memory, memoryOffset )
```

<a id="sym-1956136"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11384 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator <=>(BindDataGraphPipelineSessionMemoryInfoARM const &) const
```

Явное объявление · строки 11384–11384

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956137"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11386 · function

```
bool VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator ==(BindDataGraphPipelineSessionMemoryInfoARM const & rhs) const
```

AST · строки 11386–11394

```
11388 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
11389   Возвращает this->reflect() == rhs.reflect()
11390   Ветка препроцессора — # else
11391     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( session == rhs.session ) && ( bindPoint == rhs.bindPoint ) && ( objectIndex == rhs.objectIndex ) && ( memory == rhs.memory ) && ( memoryOffset == rhs.memoryOffset )
```

<a id="sym-1956138"></a>

## VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11396 · function

```
bool VULKAN_HPP_NAMESPACE::BindDataGraphPipelineSessionMemoryInfoARM::operator !=(BindDataGraphPipelineSessionMemoryInfoARM const & rhs) const
```

AST · строки 11396–11399

```
11398 Возвращает !operator==( rhs )
```

<a id="sym-1956139"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::BindDescriptorBufferEmbeddedSamplersInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11436 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::BindDescriptorBufferEmbeddedSamplersInfoEXT(ShaderStageFlags stageFlags_={},PipelineLayout layout_={},uint32_t set_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 11436–11445

```
11444 Пустое тело функции.
```

<a id="sym-1956140"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::BindDescriptorBufferEmbeddedSamplersInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11447 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::BindDescriptorBufferEmbeddedSamplersInfoEXT(BindDescriptorBufferEmbeddedSamplersInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956141"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::BindDescriptorBufferEmbeddedSamplersInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11449 · function

```
VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::BindDescriptorBufferEmbeddedSamplersInfoEXT(VkBindDescriptorBufferEmbeddedSamplersInfoEXT const & rhs)
```

AST · строки 11449–11452

```
11450 Инициализирует — : BindDescriptorBufferEmbeddedSamplersInfoEXT( *reinterpret_cast<BindDescriptorBufferEmbeddedSamplersInfoEXT const *>( &rhs ) )
11451 Пустое тело функции.
```

<a id="sym-1956142"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11454 · prototype

```
BindDescriptorBufferEmbeddedSamplersInfoEXT & VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator =(BindDescriptorBufferEmbeddedSamplersInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956143"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11457 · function

```
BindDescriptorBufferEmbeddedSamplersInfoEXT & VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator =(VkBindDescriptorBufferEmbeddedSamplersInfoEXT const & rhs)
```

Границы Ctags · строки 11457–11461

```
11459 Записывает в *this значение *reinterpret_cast<BindDescriptorBufferEmbeddedSamplersInfoEXT const *>( &rhs )
11460 Возвращает *this
```

<a id="sym-1956144"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11464 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorBufferEmbeddedSamplersInfoEXT & VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 11464–11468

```
11466 Записывает в pNext значение pNext_
11467 Возвращает *this
```

<a id="sym-1956145"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11470 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorBufferEmbeddedSamplersInfoEXT && VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 11470–11474

```
11472 Записывает в pNext значение pNext_
11473 Возвращает std::move( *this )
```

<a id="sym-1956146"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::setStageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11476 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorBufferEmbeddedSamplersInfoEXT & VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::setStageFlags(ShaderStageFlags stageFlags_)
```

Границы Ctags · строки 11476–11480

```
11478 Записывает в stageFlags значение stageFlags_
11479 Возвращает *this
```

<a id="sym-1956147"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::setStageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11482 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorBufferEmbeddedSamplersInfoEXT && VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::setStageFlags(ShaderStageFlags stageFlags_)
```

Границы Ctags · строки 11482–11486

```
11484 Записывает в stageFlags значение stageFlags_
11485 Возвращает std::move( *this )
```

<a id="sym-1956148"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11488 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorBufferEmbeddedSamplersInfoEXT & VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 11488–11492

```
11490 Записывает в layout значение layout_
11491 Возвращает *this
```

<a id="sym-1956149"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11494 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorBufferEmbeddedSamplersInfoEXT && VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 11494–11498

```
11496 Записывает в layout значение layout_
11497 Возвращает std::move( *this )
```

<a id="sym-1956150"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::setSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11500 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorBufferEmbeddedSamplersInfoEXT & VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::setSet(uint32_t set_)
```

Границы Ctags · строки 11500–11504

```
11502 Записывает в set значение set_
11503 Возвращает *this
```

<a id="sym-1956151"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::setSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11506 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorBufferEmbeddedSamplersInfoEXT && VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::setSet(uint32_t set_)
```

Границы Ctags · строки 11506–11510

```
11508 Записывает в set значение set_
11509 Возвращает std::move( *this )
```

<a id="sym-1956152"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator VkBindDescriptorBufferEmbeddedSamplersInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11513 · function

```
VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator VkBindDescriptorBufferEmbeddedSamplersInfoEXT const&() const
```

Границы Ctags · строки 11513–11516

```
11515 Возвращает *reinterpret_cast<const VkBindDescriptorBufferEmbeddedSamplersInfoEXT *>( this )
```

<a id="sym-1956153"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator VkBindDescriptorBufferEmbeddedSamplersInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11518 · function

```
VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator VkBindDescriptorBufferEmbeddedSamplersInfoEXT&()
```

Границы Ctags · строки 11518–11521

```
11520 Возвращает *reinterpret_cast<VkBindDescriptorBufferEmbeddedSamplersInfoEXT *>( this )
```

<a id="sym-1956154"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator VkBindDescriptorBufferEmbeddedSamplersInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11523 · function

```
VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator VkBindDescriptorBufferEmbeddedSamplersInfoEXT const*() const
```

Границы Ctags · строки 11523–11526

```
11525 Возвращает reinterpret_cast<const VkBindDescriptorBufferEmbeddedSamplersInfoEXT *>( this )
```

<a id="sym-1956155"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator VkBindDescriptorBufferEmbeddedSamplersInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11528 · function

```
VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator VkBindDescriptorBufferEmbeddedSamplersInfoEXT*()
```

Границы Ctags · строки 11528–11531

```
11530 Возвращает reinterpret_cast<VkBindDescriptorBufferEmbeddedSamplersInfoEXT *>( this )
```

<a id="sym-1956156"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11535 · function

```
std::tuple<StructureType const &,const void * const &,ShaderStageFlags const &,PipelineLayout const &,uint32_t const &> VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stageFlags, layout, set . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11535–11538

```
11537 Возвращает std::tie( sType, pNext, stageFlags, layout, set )
```

<a id="sym-1956157"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11542 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator <=>(BindDescriptorBufferEmbeddedSamplersInfoEXT const &) const
```

Явное объявление · строки 11542–11542

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956158"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11544 · function

```
bool VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator ==(BindDescriptorBufferEmbeddedSamplersInfoEXT const & rhs) const
```

AST · строки 11544–11551

```
11546 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
11547   Возвращает this->reflect() == rhs.reflect()
11548   Ветка препроцессора — # else
11549     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( stageFlags == rhs.stageFlags ) && ( layout == rhs.layout ) && ( set == rhs.set )
```

<a id="sym-1956159"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11553 · function

```
bool VULKAN_HPP_NAMESPACE::BindDescriptorBufferEmbeddedSamplersInfoEXT::operator !=(BindDescriptorBufferEmbeddedSamplersInfoEXT const & rhs) const
```

AST · строки 11553–11556

```
11555 Возвращает !operator==( rhs )
```

<a id="sym-1956160"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::BindDescriptorSetsInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11590 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::BindDescriptorSetsInfo(ShaderStageFlags stageFlags_={},PipelineLayout layout_={},uint32_t firstSet_={},uint32_t descriptorSetCount_={},const DescriptorSet * pDescriptorSets_={},uint32_t dynamicOffsetCount_={},const uint32_t * pDynamicOffsets_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 11590–11607

```
11606 Пустое тело функции.
```

<a id="sym-1956161"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::BindDescriptorSetsInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11609 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::BindDescriptorSetsInfo(BindDescriptorSetsInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956162"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::BindDescriptorSetsInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11611 · function

```
VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::BindDescriptorSetsInfo(VkBindDescriptorSetsInfo const & rhs)
```

AST · строки 11611–11614

```
11612 Инициализирует — : BindDescriptorSetsInfo( *reinterpret_cast<BindDescriptorSetsInfo const *>( &rhs ) )
11613 Пустое тело функции.
```

<a id="sym-1956163"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::BindDescriptorSetsInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11617 · function

```
VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::BindDescriptorSetsInfo(ShaderStageFlags stageFlags_,PipelineLayout layout_,uint32_t firstSet_,ArrayProxyNoTemporaries<const DescriptorSet> const & descriptorSets_,ArrayProxyNoTemporaries<const uint32_t> const & dynamicOffsets_={},const void * pNext_=nullptr)
```

AST · строки 11617–11632

```
11623 Инициализирует — : pNext( pNext_ ) , stageFlags( stageFlags_ ) , layout( layout_ ) , firstSet( firstSet_ ) , descriptorSetCount( static_cast<uint32_t>( descriptorSets_.size() ) ) , pDescriptorSets( descriptorSets_.data() ) , dynamicOffsetCount( static_cast<uint32_t>( dynamicOffsets_.size() ) ) , pDynamicOffsets( dynamicOffsets_.data() )
11631 Пустое тело функции.
```

<a id="sym-1956164"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11635 · prototype

```
BindDescriptorSetsInfo & VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator =(BindDescriptorSetsInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956165"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11638 · function

```
BindDescriptorSetsInfo & VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator =(VkBindDescriptorSetsInfo const & rhs)
```

Границы Ctags · строки 11638–11642

```
11640 Записывает в *this значение *reinterpret_cast<BindDescriptorSetsInfo const *>( &rhs )
11641 Возвращает *this
```

<a id="sym-1956166"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11645 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorSetsInfo & VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 11645–11649

```
11647 Записывает в pNext значение pNext_
11648 Возвращает *this
```

<a id="sym-1956167"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11651 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorSetsInfo && VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 11651–11655

```
11653 Записывает в pNext значение pNext_
11654 Возвращает std::move( *this )
```

<a id="sym-1956168"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setStageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11657 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorSetsInfo & VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setStageFlags(ShaderStageFlags stageFlags_)
```

Границы Ctags · строки 11657–11661

```
11659 Записывает в stageFlags значение stageFlags_
11660 Возвращает *this
```

<a id="sym-1956169"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setStageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11663 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorSetsInfo && VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setStageFlags(ShaderStageFlags stageFlags_)
```

Границы Ctags · строки 11663–11667

```
11665 Записывает в stageFlags значение stageFlags_
11666 Возвращает std::move( *this )
```

<a id="sym-1956170"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11669 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorSetsInfo & VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 11669–11673

```
11671 Записывает в layout значение layout_
11672 Возвращает *this
```

<a id="sym-1956171"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11675 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorSetsInfo && VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 11675–11679

```
11677 Записывает в layout значение layout_
11678 Возвращает std::move( *this )
```

<a id="sym-1956172"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setFirstSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11681 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorSetsInfo & VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setFirstSet(uint32_t firstSet_)
```

Границы Ctags · строки 11681–11685

```
11683 Записывает в firstSet значение firstSet_
11684 Возвращает *this
```

<a id="sym-1956173"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setFirstSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11687 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorSetsInfo && VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setFirstSet(uint32_t firstSet_)
```

Границы Ctags · строки 11687–11691

```
11689 Записывает в firstSet значение firstSet_
11690 Возвращает std::move( *this )
```

<a id="sym-1956174"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setDescriptorSetCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11693 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorSetsInfo & VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setDescriptorSetCount(uint32_t descriptorSetCount_)
```

Границы Ctags · строки 11693–11697

```
11695 Записывает в descriptorSetCount значение descriptorSetCount_
11696 Возвращает *this
```

<a id="sym-1956175"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setDescriptorSetCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11699 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorSetsInfo && VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setDescriptorSetCount(uint32_t descriptorSetCount_)
```

Границы Ctags · строки 11699–11703

```
11701 Записывает в descriptorSetCount значение descriptorSetCount_
11702 Возвращает std::move( *this )
```

<a id="sym-1956176"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setPDescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11705 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorSetsInfo & VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setPDescriptorSets(const DescriptorSet * pDescriptorSets_)
```

Границы Ctags · строки 11705–11709

```
11707 Записывает в pDescriptorSets значение pDescriptorSets_
11708 Возвращает *this
```

<a id="sym-1956177"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setPDescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11711 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorSetsInfo && VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setPDescriptorSets(const DescriptorSet * pDescriptorSets_)
```

Границы Ctags · строки 11711–11715

```
11713 Записывает в pDescriptorSets значение pDescriptorSets_
11714 Возвращает std::move( *this )
```

<a id="sym-1956178"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setDescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11718 · function

```
BindDescriptorSetsInfo & VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setDescriptorSets(ArrayProxyNoTemporaries<const DescriptorSet> const & descriptorSets_)
```

Границы Ctags · строки 11718–11723

```
11720 Записывает в descriptorSetCount значение static_cast<uint32_t>( descriptorSets_.size() )
11721 Записывает в pDescriptorSets значение descriptorSets_.data()
11722 Возвращает *this
```

<a id="sym-1956179"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setDynamicOffsetCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11726 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorSetsInfo & VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setDynamicOffsetCount(uint32_t dynamicOffsetCount_)
```

Границы Ctags · строки 11726–11730

```
11728 Записывает в dynamicOffsetCount значение dynamicOffsetCount_
11729 Возвращает *this
```

<a id="sym-1956180"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setDynamicOffsetCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11732 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorSetsInfo && VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setDynamicOffsetCount(uint32_t dynamicOffsetCount_)
```

Границы Ctags · строки 11732–11736

```
11734 Записывает в dynamicOffsetCount значение dynamicOffsetCount_
11735 Возвращает std::move( *this )
```

<a id="sym-1956181"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setPDynamicOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11738 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorSetsInfo & VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setPDynamicOffsets(const uint32_t * pDynamicOffsets_)
```

Границы Ctags · строки 11738–11742

```
11740 Записывает в pDynamicOffsets значение pDynamicOffsets_
11741 Возвращает *this
```

<a id="sym-1956182"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setPDynamicOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11744 · function

```
VULKAN_HPP_CONSTEXPR_14 BindDescriptorSetsInfo && VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setPDynamicOffsets(const uint32_t * pDynamicOffsets_)
```

Границы Ctags · строки 11744–11748

```
11746 Записывает в pDynamicOffsets значение pDynamicOffsets_
11747 Возвращает std::move( *this )
```

<a id="sym-1956183"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setDynamicOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11751 · function

```
BindDescriptorSetsInfo & VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::setDynamicOffsets(ArrayProxyNoTemporaries<const uint32_t> const & dynamicOffsets_)
```

Границы Ctags · строки 11751–11756

```
11753 Записывает в dynamicOffsetCount значение static_cast<uint32_t>( dynamicOffsets_.size() )
11754 Записывает в pDynamicOffsets значение dynamicOffsets_.data()
11755 Возвращает *this
```

<a id="sym-1956184"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator VkBindDescriptorSetsInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11760 · function

```
VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator VkBindDescriptorSetsInfo const&() const
```

Границы Ctags · строки 11760–11763

```
11762 Возвращает *reinterpret_cast<const VkBindDescriptorSetsInfo *>( this )
```

<a id="sym-1956185"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator VkBindDescriptorSetsInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11765 · function

```
VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator VkBindDescriptorSetsInfo&()
```

Границы Ctags · строки 11765–11768

```
11767 Возвращает *reinterpret_cast<VkBindDescriptorSetsInfo *>( this )
```

<a id="sym-1956186"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator VkBindDescriptorSetsInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11770 · function

```
VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator VkBindDescriptorSetsInfo const*() const
```

Границы Ctags · строки 11770–11773

```
11772 Возвращает reinterpret_cast<const VkBindDescriptorSetsInfo *>( this )
```

<a id="sym-1956187"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator VkBindDescriptorSetsInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11775 · function

```
VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator VkBindDescriptorSetsInfo*()
```

Границы Ctags · строки 11775–11778

```
11777 Возвращает reinterpret_cast<VkBindDescriptorSetsInfo *>( this )
```

<a id="sym-1956188"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11790 · function

```
VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stageFlags, layout, firstSet, descriptorSetCount, pDescriptorSets, dynamicOffsetCount, pDynamicOffsets . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11790–11793

```
11792 Возвращает std::tie( sType, pNext, stageFlags, layout, firstSet, descriptorSetCount, pDescriptorSets, dynamicOffsetCount, pDynamicOffsets )
```

<a id="sym-1956189"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11797 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator <=>(BindDescriptorSetsInfo const &) const
```

Явное объявление · строки 11797–11797

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956190"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11799 · function

```
bool VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator ==(BindDescriptorSetsInfo const & rhs) const
```

AST · строки 11799–11808

```
11801 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
11802   Возвращает this->reflect() == rhs.reflect()
11803   Ветка препроцессора — # else
11804     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( stageFlags == rhs.stageFlags ) && ( layout == rhs.layout ) && ( firstSet == rhs.firstSet ) && ( descriptorSetCount == rhs.descriptorSetCount ) && ( pDescriptorSets == rhs.pDescriptorSets ) && ( dynamicOffsetCount == rhs.dynamicOffsetCount ) && ( pDynamicOffsets == rhs.pDynamicOffsets )
```

<a id="sym-1956191"></a>

## VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11810 · function

```
bool VULKAN_HPP_NAMESPACE::BindDescriptorSetsInfo::operator !=(BindDescriptorSetsInfo const & rhs) const
```

AST · строки 11810–11813

```
11812 Возвращает !operator==( rhs )
```

<a id="sym-1956192"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::DeviceAddressRangeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11850 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::DeviceAddressRangeEXT(DeviceAddress address_={},DeviceSize size_={} )
```

Границы Ctags · строки 11850–11854

```
11853 Пустое тело функции.
```

<a id="sym-1956193"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::DeviceAddressRangeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11856 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::DeviceAddressRangeEXT(DeviceAddressRangeEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956194"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::DeviceAddressRangeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11858 · function

```
VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::DeviceAddressRangeEXT(VkDeviceAddressRangeEXT const & rhs)
```

AST · строки 11858–11861

```
11859 Инициализирует — : DeviceAddressRangeEXT( *reinterpret_cast<DeviceAddressRangeEXT const *>( &rhs ) )
11860 Пустое тело функции.
```

<a id="sym-1956195"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11863 · prototype

```
DeviceAddressRangeEXT & VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator =(DeviceAddressRangeEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956196"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11866 · function

```
DeviceAddressRangeEXT & VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator =(VkDeviceAddressRangeEXT const & rhs)
```

Границы Ctags · строки 11866–11870

```
11868 Записывает в *this значение *reinterpret_cast<DeviceAddressRangeEXT const *>( &rhs )
11869 Возвращает *this
```

<a id="sym-1956197"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::setAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11873 · function

```
VULKAN_HPP_CONSTEXPR_14 DeviceAddressRangeEXT & VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::setAddress(DeviceAddress address_)
```

Границы Ctags · строки 11873–11877

```
11875 Записывает в address значение address_
11876 Возвращает *this
```

<a id="sym-1956198"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::setAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11879 · function

```
VULKAN_HPP_CONSTEXPR_14 DeviceAddressRangeEXT && VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::setAddress(DeviceAddress address_)
```

Границы Ctags · строки 11879–11883

```
11881 Записывает в address значение address_
11882 Возвращает std::move( *this )
```

<a id="sym-1956199"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11885 · function

```
VULKAN_HPP_CONSTEXPR_14 DeviceAddressRangeEXT & VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::setSize(DeviceSize size_)
```

Границы Ctags · строки 11885–11889

```
11887 Записывает в size значение size_
11888 Возвращает *this
```

<a id="sym-1956200"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11891 · function

```
VULKAN_HPP_CONSTEXPR_14 DeviceAddressRangeEXT && VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::setSize(DeviceSize size_)
```

Границы Ctags · строки 11891–11895

```
11893 Записывает в size значение size_
11894 Возвращает std::move( *this )
```

<a id="sym-1956201"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator VkDeviceAddressRangeEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11898 · function

```
VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator VkDeviceAddressRangeEXT const&() const
```

Границы Ctags · строки 11898–11901

```
11900 Возвращает *reinterpret_cast<const VkDeviceAddressRangeEXT *>( this )
```

<a id="sym-1956202"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator VkDeviceAddressRangeEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11903 · function

```
VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator VkDeviceAddressRangeEXT&()
```

Границы Ctags · строки 11903–11906

```
11905 Возвращает *reinterpret_cast<VkDeviceAddressRangeEXT *>( this )
```

<a id="sym-1956203"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator VkDeviceAddressRangeEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11908 · function

```
VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator VkDeviceAddressRangeEXT const*() const
```

Границы Ctags · строки 11908–11911

```
11910 Возвращает reinterpret_cast<const VkDeviceAddressRangeEXT *>( this )
```

<a id="sym-1956204"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator VkDeviceAddressRangeEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11913 · function

```
VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator VkDeviceAddressRangeEXT*()
```

Границы Ctags · строки 11913–11916

```
11915 Возвращает reinterpret_cast<VkDeviceAddressRangeEXT *>( this )
```

<a id="sym-1956205"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11919 · function

```
std::tuple<DeviceAddress const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::reflect() const
```

Возвращает результат std::tie с аргументами  address, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11919–11922

```
11921 Возвращает std::tie( address, size )
```

<a id="sym-1956206"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11926 · prototype

```
auto VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator <=>(DeviceAddressRangeEXT const &) const
```

Явное объявление · строки 11926–11926

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956207"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11928 · function

```
bool VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator ==(DeviceAddressRangeEXT const & rhs) const
```

AST · строки 11928–11935

```
11930 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
11931   Возвращает this->reflect() == rhs.reflect()
11932   Ветка препроцессора — # else
11933     Возвращает ( address == rhs.address ) && ( size == rhs.size )
```

<a id="sym-1956208"></a>

## VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11937 · function

```
bool VULKAN_HPP_NAMESPACE::DeviceAddressRangeEXT::operator !=(DeviceAddressRangeEXT const & rhs) const
```

AST · строки 11937–11940

```
11939 Возвращает !operator==( rhs )
```

<a id="sym-1956209"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::BindHeapInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11965 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::BindHeapInfoEXT(DeviceAddressRangeEXT heapRange_={},DeviceSize reservedRangeOffset_={},DeviceSize reservedRangeSize_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 11965–11974

```
11973 Пустое тело функции.
```

<a id="sym-1956210"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::BindHeapInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11976 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::BindHeapInfoEXT(BindHeapInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956211"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::BindHeapInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11978 · function

```
VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::BindHeapInfoEXT(VkBindHeapInfoEXT const & rhs)
```

AST · строки 11978–11978

```
11978 Инициализирует — : BindHeapInfoEXT( *reinterpret_cast<BindHeapInfoEXT const *>( &rhs ) )
11978 Пустое тело функции.
```

<a id="sym-1956212"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11980 · prototype

```
BindHeapInfoEXT & VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator =(BindHeapInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956213"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11983 · function

```
BindHeapInfoEXT & VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator =(VkBindHeapInfoEXT const & rhs)
```

Границы Ctags · строки 11983–11987

```
11985 Записывает в *this значение *reinterpret_cast<BindHeapInfoEXT const *>( &rhs )
11986 Возвращает *this
```

<a id="sym-1956214"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11990 · function

```
VULKAN_HPP_CONSTEXPR_14 BindHeapInfoEXT & VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 11990–11994

```
11992 Записывает в pNext значение pNext_
11993 Возвращает *this
```

<a id="sym-1956215"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 11996 · function

```
VULKAN_HPP_CONSTEXPR_14 BindHeapInfoEXT && VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 11996–12000

```
11998 Записывает в pNext значение pNext_
11999 Возвращает std::move( *this )
```

<a id="sym-1956216"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::setHeapRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12002 · function

```
VULKAN_HPP_CONSTEXPR_14 BindHeapInfoEXT & VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::setHeapRange(DeviceAddressRangeEXT const & heapRange_)
```

Границы Ctags · строки 12002–12006

```
12004 Записывает в heapRange значение heapRange_
12005 Возвращает *this
```

<a id="sym-1956217"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::setHeapRange

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12008 · function

```
VULKAN_HPP_CONSTEXPR_14 BindHeapInfoEXT && VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::setHeapRange(DeviceAddressRangeEXT const & heapRange_)
```

Границы Ctags · строки 12008–12012

```
12010 Записывает в heapRange значение heapRange_
12011 Возвращает std::move( *this )
```

<a id="sym-1956218"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::setReservedRangeOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12014 · function

```
VULKAN_HPP_CONSTEXPR_14 BindHeapInfoEXT & VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::setReservedRangeOffset(DeviceSize reservedRangeOffset_)
```

Границы Ctags · строки 12014–12018

```
12016 Записывает в reservedRangeOffset значение reservedRangeOffset_
12017 Возвращает *this
```

<a id="sym-1956219"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::setReservedRangeOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12020 · function

```
VULKAN_HPP_CONSTEXPR_14 BindHeapInfoEXT && VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::setReservedRangeOffset(DeviceSize reservedRangeOffset_)
```

Границы Ctags · строки 12020–12024

```
12022 Записывает в reservedRangeOffset значение reservedRangeOffset_
12023 Возвращает std::move( *this )
```

<a id="sym-1956220"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::setReservedRangeSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12026 · function

```
VULKAN_HPP_CONSTEXPR_14 BindHeapInfoEXT & VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::setReservedRangeSize(DeviceSize reservedRangeSize_)
```

Границы Ctags · строки 12026–12030

```
12028 Записывает в reservedRangeSize значение reservedRangeSize_
12029 Возвращает *this
```

<a id="sym-1956221"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::setReservedRangeSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12032 · function

```
VULKAN_HPP_CONSTEXPR_14 BindHeapInfoEXT && VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::setReservedRangeSize(DeviceSize reservedRangeSize_)
```

Границы Ctags · строки 12032–12036

```
12034 Записывает в reservedRangeSize значение reservedRangeSize_
12035 Возвращает std::move( *this )
```

<a id="sym-1956222"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator VkBindHeapInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12039 · function

```
VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator VkBindHeapInfoEXT const&() const
```

Границы Ctags · строки 12039–12042

```
12041 Возвращает *reinterpret_cast<const VkBindHeapInfoEXT *>( this )
```

<a id="sym-1956223"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator VkBindHeapInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12044 · function

```
VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator VkBindHeapInfoEXT&()
```

Границы Ctags · строки 12044–12047

```
12046 Возвращает *reinterpret_cast<VkBindHeapInfoEXT *>( this )
```

<a id="sym-1956224"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator VkBindHeapInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12049 · function

```
VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator VkBindHeapInfoEXT const*() const
```

Границы Ctags · строки 12049–12052

```
12051 Возвращает reinterpret_cast<const VkBindHeapInfoEXT *>( this )
```

<a id="sym-1956225"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator VkBindHeapInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12054 · function

```
VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator VkBindHeapInfoEXT*()
```

Границы Ctags · строки 12054–12057

```
12056 Возвращает reinterpret_cast<VkBindHeapInfoEXT *>( this )
```

<a id="sym-1956226"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12061 · function

```
std::tuple<StructureType const &,const void * const &,DeviceAddressRangeEXT const &,DeviceSize const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, heapRange, reservedRangeOffset, reservedRangeSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12061–12064

```
12063 Возвращает std::tie( sType, pNext, heapRange, reservedRangeOffset, reservedRangeSize )
```

<a id="sym-1956227"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12068 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator <=>(BindHeapInfoEXT const &) const
```

Явное объявление · строки 12068–12068

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956228"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12070 · function

```
bool VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator ==(BindHeapInfoEXT const & rhs) const
```

AST · строки 12070–12078

```
12072 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
12073   Возвращает this->reflect() == rhs.reflect()
12074   Ветка препроцессора — # else
12075     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( heapRange == rhs.heapRange ) && ( reservedRangeOffset == rhs.reservedRangeOffset ) && ( reservedRangeSize == rhs.reservedRangeSize )
```

<a id="sym-1956229"></a>

## VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12080 · function

```
bool VULKAN_HPP_NAMESPACE::BindHeapInfoEXT::operator !=(BindHeapInfoEXT const & rhs) const
```

AST · строки 12080–12083

```
12082 Возвращает !operator==( rhs )
```

<a id="sym-1956230"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::Offset2D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12114 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Offset2D::Offset2D(int32_t x_={},int32_t y_={} )
```

Границы Ctags · строки 12114–12118

```
12117 Пустое тело функции.
```

<a id="sym-1956231"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::Offset2D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12120 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Offset2D::Offset2D(Offset2D const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956232"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::Offset2D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12122 · function

```
VULKAN_HPP_NAMESPACE::Offset2D::Offset2D(VkOffset2D const & rhs)
```

AST · строки 12122–12122

```
12122 Инициализирует — : Offset2D( *reinterpret_cast<Offset2D const *>( &rhs ) )
12122 Пустое тело функции.
```

<a id="sym-1956233"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12124 · prototype

```
Offset2D & VULKAN_HPP_NAMESPACE::Offset2D::operator =(Offset2D const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956234"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12127 · function

```
Offset2D & VULKAN_HPP_NAMESPACE::Offset2D::operator =(VkOffset2D const & rhs)
```

Границы Ctags · строки 12127–12131

```
12129 Записывает в *this значение *reinterpret_cast<Offset2D const *>( &rhs )
12130 Возвращает *this
```

<a id="sym-1956235"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::setX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12134 · function

```
VULKAN_HPP_CONSTEXPR_14 Offset2D & VULKAN_HPP_NAMESPACE::Offset2D::setX(int32_t x_)
```

Границы Ctags · строки 12134–12138

```
12136 Записывает в x значение x_
12137 Возвращает *this
```

<a id="sym-1956236"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::setX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12140 · function

```
VULKAN_HPP_CONSTEXPR_14 Offset2D && VULKAN_HPP_NAMESPACE::Offset2D::setX(int32_t x_)
```

Границы Ctags · строки 12140–12144

```
12142 Записывает в x значение x_
12143 Возвращает std::move( *this )
```

<a id="sym-1956237"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::setY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12146 · function

```
VULKAN_HPP_CONSTEXPR_14 Offset2D & VULKAN_HPP_NAMESPACE::Offset2D::setY(int32_t y_)
```

Границы Ctags · строки 12146–12150

```
12148 Записывает в y значение y_
12149 Возвращает *this
```

<a id="sym-1956238"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::setY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12152 · function

```
VULKAN_HPP_CONSTEXPR_14 Offset2D && VULKAN_HPP_NAMESPACE::Offset2D::setY(int32_t y_)
```

Границы Ctags · строки 12152–12156

```
12154 Записывает в y значение y_
12155 Возвращает std::move( *this )
```

<a id="sym-1956239"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::operator VkOffset2D const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12159 · function

```
VULKAN_HPP_NAMESPACE::Offset2D::operator VkOffset2D const&() const
```

Границы Ctags · строки 12159–12162

```
12161 Возвращает *reinterpret_cast<const VkOffset2D *>( this )
```

<a id="sym-1956240"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::operator VkOffset2D&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12164 · function

```
VULKAN_HPP_NAMESPACE::Offset2D::operator VkOffset2D&()
```

Границы Ctags · строки 12164–12167

```
12166 Возвращает *reinterpret_cast<VkOffset2D *>( this )
```

<a id="sym-1956241"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::operator VkOffset2D const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12169 · function

```
VULKAN_HPP_NAMESPACE::Offset2D::operator VkOffset2D const*() const
```

Границы Ctags · строки 12169–12172

```
12171 Возвращает reinterpret_cast<const VkOffset2D *>( this )
```

<a id="sym-1956242"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::operator VkOffset2D*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12174 · function

```
VULKAN_HPP_NAMESPACE::Offset2D::operator VkOffset2D*()
```

Границы Ctags · строки 12174–12177

```
12176 Возвращает reinterpret_cast<VkOffset2D *>( this )
```

<a id="sym-1956243"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12180 · function

```
std::tuple<int32_t const &,int32_t const &> VULKAN_HPP_NAMESPACE::Offset2D::reflect() const
```

Возвращает результат std::tie с аргументами  x, y . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12180–12183

```
12182 Возвращает std::tie( x, y )
```

<a id="sym-1956244"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12187 · prototype

```
auto VULKAN_HPP_NAMESPACE::Offset2D::operator <=>(Offset2D const &) const
```

Явное объявление · строки 12187–12187

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956245"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12189 · function

```
bool VULKAN_HPP_NAMESPACE::Offset2D::operator ==(Offset2D const & rhs) const
```

AST · строки 12189–12196

```
12191 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
12192   Возвращает this->reflect() == rhs.reflect()
12193   Ветка препроцессора — # else
12194     Возвращает ( x == rhs.x ) && ( y == rhs.y )
```

<a id="sym-1956246"></a>

## VULKAN_HPP_NAMESPACE::Offset2D::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12198 · function

```
bool VULKAN_HPP_NAMESPACE::Offset2D::operator !=(Offset2D const & rhs) const
```

AST · строки 12198–12201

```
12200 Возвращает !operator==( rhs )
```

<a id="sym-1956247"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::Rect2D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12223 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Rect2D::Rect2D(Offset2D offset_={},Extent2D extent_={} )
```

Границы Ctags · строки 12223–12227

```
12226 Пустое тело функции.
```

<a id="sym-1956248"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::Rect2D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12229 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Rect2D::Rect2D(Rect2D const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956249"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::Rect2D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12231 · function

```
VULKAN_HPP_NAMESPACE::Rect2D::Rect2D(VkRect2D const & rhs)
```

AST · строки 12231–12231

```
12231 Инициализирует — : Rect2D( *reinterpret_cast<Rect2D const *>( &rhs ) )
12231 Пустое тело функции.
```

<a id="sym-1956250"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12233 · prototype

```
Rect2D & VULKAN_HPP_NAMESPACE::Rect2D::operator =(Rect2D const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956251"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12236 · function

```
Rect2D & VULKAN_HPP_NAMESPACE::Rect2D::operator =(VkRect2D const & rhs)
```

Границы Ctags · строки 12236–12240

```
12238 Записывает в *this значение *reinterpret_cast<Rect2D const *>( &rhs )
12239 Возвращает *this
```

<a id="sym-1956252"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12243 · function

```
VULKAN_HPP_CONSTEXPR_14 Rect2D & VULKAN_HPP_NAMESPACE::Rect2D::setOffset(Offset2D const & offset_)
```

Границы Ctags · строки 12243–12247

```
12245 Записывает в offset значение offset_
12246 Возвращает *this
```

<a id="sym-1956253"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12249 · function

```
VULKAN_HPP_CONSTEXPR_14 Rect2D && VULKAN_HPP_NAMESPACE::Rect2D::setOffset(Offset2D const & offset_)
```

Границы Ctags · строки 12249–12253

```
12251 Записывает в offset значение offset_
12252 Возвращает std::move( *this )
```

<a id="sym-1956254"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::setExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12255 · function

```
VULKAN_HPP_CONSTEXPR_14 Rect2D & VULKAN_HPP_NAMESPACE::Rect2D::setExtent(Extent2D const & extent_)
```

Границы Ctags · строки 12255–12259

```
12257 Записывает в extent значение extent_
12258 Возвращает *this
```

<a id="sym-1956255"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::setExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12261 · function

```
VULKAN_HPP_CONSTEXPR_14 Rect2D && VULKAN_HPP_NAMESPACE::Rect2D::setExtent(Extent2D const & extent_)
```

Границы Ctags · строки 12261–12265

```
12263 Записывает в extent значение extent_
12264 Возвращает std::move( *this )
```

<a id="sym-1956256"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::operator VkRect2D const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12268 · function

```
VULKAN_HPP_NAMESPACE::Rect2D::operator VkRect2D const&() const
```

Границы Ctags · строки 12268–12271

```
12270 Возвращает *reinterpret_cast<const VkRect2D *>( this )
```

<a id="sym-1956257"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::operator VkRect2D&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12273 · function

```
VULKAN_HPP_NAMESPACE::Rect2D::operator VkRect2D&()
```

Границы Ctags · строки 12273–12276

```
12275 Возвращает *reinterpret_cast<VkRect2D *>( this )
```

<a id="sym-1956258"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::operator VkRect2D const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12278 · function

```
VULKAN_HPP_NAMESPACE::Rect2D::operator VkRect2D const*() const
```

Границы Ctags · строки 12278–12281

```
12280 Возвращает reinterpret_cast<const VkRect2D *>( this )
```

<a id="sym-1956259"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::operator VkRect2D*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12283 · function

```
VULKAN_HPP_NAMESPACE::Rect2D::operator VkRect2D*()
```

Границы Ctags · строки 12283–12286

```
12285 Возвращает reinterpret_cast<VkRect2D *>( this )
```

<a id="sym-1956260"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12289 · function

```
std::tuple<Offset2D const &,Extent2D const &> VULKAN_HPP_NAMESPACE::Rect2D::reflect() const
```

Возвращает результат std::tie с аргументами  offset, extent . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12289–12292

```
12291 Возвращает std::tie( offset, extent )
```

<a id="sym-1956261"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12296 · prototype

```
auto VULKAN_HPP_NAMESPACE::Rect2D::operator <=>(Rect2D const &) const
```

Явное объявление · строки 12296–12296

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956262"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12298 · function

```
bool VULKAN_HPP_NAMESPACE::Rect2D::operator ==(Rect2D const & rhs) const
```

AST · строки 12298–12305

```
12300 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
12301   Возвращает this->reflect() == rhs.reflect()
12302   Ветка препроцессора — # else
12303     Возвращает ( offset == rhs.offset ) && ( extent == rhs.extent )
```

<a id="sym-1956263"></a>

## VULKAN_HPP_NAMESPACE::Rect2D::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12307 · function

```
bool VULKAN_HPP_NAMESPACE::Rect2D::operator !=(Rect2D const & rhs) const
```

AST · строки 12307–12310

```
12309 Возвращает !operator==( rhs )
```

<a id="sym-1956264"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::BindImageMemoryDeviceGroupInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12336 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::BindImageMemoryDeviceGroupInfo(uint32_t deviceIndexCount_={},const uint32_t * pDeviceIndices_={},uint32_t splitInstanceBindRegionCount_={},const Rect2D * pSplitInstanceBindRegions_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 12336–12347

```
12346 Пустое тело функции.
```

<a id="sym-1956265"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::BindImageMemoryDeviceGroupInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12349 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::BindImageMemoryDeviceGroupInfo(BindImageMemoryDeviceGroupInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956266"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::BindImageMemoryDeviceGroupInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12351 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::BindImageMemoryDeviceGroupInfo(VkBindImageMemoryDeviceGroupInfo const & rhs)
```

AST · строки 12351–12354

```
12352 Инициализирует — : BindImageMemoryDeviceGroupInfo( *reinterpret_cast<BindImageMemoryDeviceGroupInfo const *>( &rhs ) )
12353 Пустое тело функции.
```

<a id="sym-1956267"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::BindImageMemoryDeviceGroupInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12357 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::BindImageMemoryDeviceGroupInfo(ArrayProxyNoTemporaries<const uint32_t> const & deviceIndices_,ArrayProxyNoTemporaries<const Rect2D> const & splitInstanceBindRegions_={},const void * pNext_=nullptr)
```

AST · строки 12357–12366

```
12360 Инициализирует — : pNext( pNext_ ) , deviceIndexCount( static_cast<uint32_t>( deviceIndices_.size() ) ) , pDeviceIndices( deviceIndices_.data() ) , splitInstanceBindRegionCount( static_cast<uint32_t>( splitInstanceBindRegions_.size() ) ) , pSplitInstanceBindRegions( splitInstanceBindRegions_.data() )
12365 Пустое тело функции.
```

<a id="sym-1956268"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12369 · prototype

```
BindImageMemoryDeviceGroupInfo & VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator =(BindImageMemoryDeviceGroupInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956269"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12372 · function

```
BindImageMemoryDeviceGroupInfo & VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator =(VkBindImageMemoryDeviceGroupInfo const & rhs)
```

Границы Ctags · строки 12372–12376

```
12374 Записывает в *this значение *reinterpret_cast<BindImageMemoryDeviceGroupInfo const *>( &rhs )
12375 Возвращает *this
```

<a id="sym-1956270"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12379 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryDeviceGroupInfo & VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 12379–12383

```
12381 Записывает в pNext значение pNext_
12382 Возвращает *this
```

<a id="sym-1956271"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12385 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryDeviceGroupInfo && VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 12385–12389

```
12387 Записывает в pNext значение pNext_
12388 Возвращает std::move( *this )
```

<a id="sym-1956272"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setDeviceIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12391 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryDeviceGroupInfo & VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setDeviceIndexCount(uint32_t deviceIndexCount_)
```

Границы Ctags · строки 12391–12395

```
12393 Записывает в deviceIndexCount значение deviceIndexCount_
12394 Возвращает *this
```

<a id="sym-1956273"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setDeviceIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12397 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryDeviceGroupInfo && VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setDeviceIndexCount(uint32_t deviceIndexCount_)
```

Границы Ctags · строки 12397–12401

```
12399 Записывает в deviceIndexCount значение deviceIndexCount_
12400 Возвращает std::move( *this )
```

<a id="sym-1956274"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setPDeviceIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12403 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryDeviceGroupInfo & VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setPDeviceIndices(const uint32_t * pDeviceIndices_)
```

Границы Ctags · строки 12403–12407

```
12405 Записывает в pDeviceIndices значение pDeviceIndices_
12406 Возвращает *this
```

<a id="sym-1956275"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setPDeviceIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12409 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryDeviceGroupInfo && VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setPDeviceIndices(const uint32_t * pDeviceIndices_)
```

Границы Ctags · строки 12409–12413

```
12411 Записывает в pDeviceIndices значение pDeviceIndices_
12412 Возвращает std::move( *this )
```

<a id="sym-1956276"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setDeviceIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12416 · function

```
BindImageMemoryDeviceGroupInfo & VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setDeviceIndices(ArrayProxyNoTemporaries<const uint32_t> const & deviceIndices_)
```

Границы Ctags · строки 12416–12421

```
12418 Записывает в deviceIndexCount значение static_cast<uint32_t>( deviceIndices_.size() )
12419 Записывает в pDeviceIndices значение deviceIndices_.data()
12420 Возвращает *this
```

<a id="sym-1956277"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setSplitInstanceBindRegionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12424 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryDeviceGroupInfo & VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setSplitInstanceBindRegionCount(uint32_t splitInstanceBindRegionCount_)
```

Границы Ctags · строки 12424–12428

```
12426 Записывает в splitInstanceBindRegionCount значение splitInstanceBindRegionCount_
12427 Возвращает *this
```

<a id="sym-1956278"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setSplitInstanceBindRegionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12430 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryDeviceGroupInfo && VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setSplitInstanceBindRegionCount(uint32_t splitInstanceBindRegionCount_)
```

Границы Ctags · строки 12430–12434

```
12432 Записывает в splitInstanceBindRegionCount значение splitInstanceBindRegionCount_
12433 Возвращает std::move( *this )
```

<a id="sym-1956279"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setPSplitInstanceBindRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12436 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryDeviceGroupInfo & VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setPSplitInstanceBindRegions(const Rect2D * pSplitInstanceBindRegions_)
```

Границы Ctags · строки 12436–12440

```
12438 Записывает в pSplitInstanceBindRegions значение pSplitInstanceBindRegions_
12439 Возвращает *this
```

<a id="sym-1956280"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setPSplitInstanceBindRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12442 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryDeviceGroupInfo && VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setPSplitInstanceBindRegions(const Rect2D * pSplitInstanceBindRegions_)
```

Границы Ctags · строки 12442–12446

```
12444 Записывает в pSplitInstanceBindRegions значение pSplitInstanceBindRegions_
12445 Возвращает std::move( *this )
```

<a id="sym-1956281"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setSplitInstanceBindRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12449 · function

```
BindImageMemoryDeviceGroupInfo & VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::setSplitInstanceBindRegions(ArrayProxyNoTemporaries<const Rect2D> const & splitInstanceBindRegions_)
```

Границы Ctags · строки 12449–12454

```
12451 Записывает в splitInstanceBindRegionCount значение static_cast<uint32_t>( splitInstanceBindRegions_.size() )
12452 Записывает в pSplitInstanceBindRegions значение splitInstanceBindRegions_.data()
12453 Возвращает *this
```

<a id="sym-1956282"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator VkBindImageMemoryDeviceGroupInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12458 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator VkBindImageMemoryDeviceGroupInfo const&() const
```

Границы Ctags · строки 12458–12461

```
12460 Возвращает *reinterpret_cast<const VkBindImageMemoryDeviceGroupInfo *>( this )
```

<a id="sym-1956283"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator VkBindImageMemoryDeviceGroupInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12463 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator VkBindImageMemoryDeviceGroupInfo&()
```

Границы Ctags · строки 12463–12466

```
12465 Возвращает *reinterpret_cast<VkBindImageMemoryDeviceGroupInfo *>( this )
```

<a id="sym-1956284"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator VkBindImageMemoryDeviceGroupInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12468 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator VkBindImageMemoryDeviceGroupInfo const*() const
```

Границы Ctags · строки 12468–12471

```
12470 Возвращает reinterpret_cast<const VkBindImageMemoryDeviceGroupInfo *>( this )
```

<a id="sym-1956285"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator VkBindImageMemoryDeviceGroupInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12473 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator VkBindImageMemoryDeviceGroupInfo*()
```

Границы Ctags · строки 12473–12476

```
12475 Возвращает reinterpret_cast<VkBindImageMemoryDeviceGroupInfo *>( this )
```

<a id="sym-1956286"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12480 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, deviceIndexCount, pDeviceIndices, splitInstanceBindRegionCount, pSplitInstanceBindRegions . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12480–12483

```
12482 Возвращает std::tie( sType, pNext, deviceIndexCount, pDeviceIndices, splitInstanceBindRegionCount, pSplitInstanceBindRegions )
```

<a id="sym-1956287"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12487 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator <=>(BindImageMemoryDeviceGroupInfo const &) const
```

Явное объявление · строки 12487–12487

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956288"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12489 · function

```
bool VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator ==(BindImageMemoryDeviceGroupInfo const & rhs) const
```

AST · строки 12489–12497

```
12491 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
12492   Возвращает this->reflect() == rhs.reflect()
12493   Ветка препроцессора — # else
12494     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( deviceIndexCount == rhs.deviceIndexCount ) && ( pDeviceIndices == rhs.pDeviceIndices ) && ( splitInstanceBindRegionCount == rhs.splitInstanceBindRegionCount ) && ( pSplitInstanceBindRegions == rhs.pSplitInstanceBindRegions )
```

<a id="sym-1956289"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12499 · function

```
bool VULKAN_HPP_NAMESPACE::BindImageMemoryDeviceGroupInfo::operator !=(BindImageMemoryDeviceGroupInfo const & rhs) const
```

AST · строки 12499–12502

```
12501 Возвращает !operator==( rhs )
```

<a id="sym-1956290"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::BindImageMemoryInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12540 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::BindImageMemoryInfo(Image image_={},DeviceMemory memory_={},DeviceSize memoryOffset_={},const void * pNext_=nullptr)
```

AST · строки 12540–12546

```
12541 Инициализирует — : pNext{ pNext_ } , image{ image_ } , memory{ memory_ } , memoryOffset{ memoryOffset_ }
12545 Пустое тело функции.
```

<a id="sym-1956291"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::BindImageMemoryInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12548 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::BindImageMemoryInfo(BindImageMemoryInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956292"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::BindImageMemoryInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12550 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::BindImageMemoryInfo(VkBindImageMemoryInfo const & rhs)
```

AST · строки 12550–12552

```
12550 Инициализирует — : BindImageMemoryInfo( *reinterpret_cast<BindImageMemoryInfo const *>( &rhs ) )
12551 Пустое тело функции.
```

<a id="sym-1956293"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12554 · prototype

```
BindImageMemoryInfo & VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator =(BindImageMemoryInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956294"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12557 · function

```
BindImageMemoryInfo & VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator =(VkBindImageMemoryInfo const & rhs)
```

Границы Ctags · строки 12557–12561

```
12559 Записывает в *this значение *reinterpret_cast<BindImageMemoryInfo const *>( &rhs )
12560 Возвращает *this
```

<a id="sym-1956295"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12564 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryInfo & VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 12564–12568

```
12566 Записывает в pNext значение pNext_
12567 Возвращает *this
```

<a id="sym-1956296"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12570 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryInfo && VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 12570–12574

```
12572 Записывает в pNext значение pNext_
12573 Возвращает std::move( *this )
```

<a id="sym-1956297"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::setImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12576 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryInfo & VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::setImage(Image image_)
```

Границы Ctags · строки 12576–12580

```
12578 Записывает в image значение image_
12579 Возвращает *this
```

<a id="sym-1956298"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::setImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12582 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryInfo && VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::setImage(Image image_)
```

Границы Ctags · строки 12582–12586

```
12584 Записывает в image значение image_
12585 Возвращает std::move( *this )
```

<a id="sym-1956299"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12588 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryInfo & VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 12588–12592

```
12590 Записывает в memory значение memory_
12591 Возвращает *this
```

<a id="sym-1956300"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12594 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryInfo && VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 12594–12598

```
12596 Записывает в memory значение memory_
12597 Возвращает std::move( *this )
```

<a id="sym-1956301"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::setMemoryOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12600 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryInfo & VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::setMemoryOffset(DeviceSize memoryOffset_)
```

Границы Ctags · строки 12600–12604

```
12602 Записывает в memoryOffset значение memoryOffset_
12603 Возвращает *this
```

<a id="sym-1956302"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::setMemoryOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12606 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemoryInfo && VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::setMemoryOffset(DeviceSize memoryOffset_)
```

Границы Ctags · строки 12606–12610

```
12608 Записывает в memoryOffset значение memoryOffset_
12609 Возвращает std::move( *this )
```

<a id="sym-1956303"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator VkBindImageMemoryInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12613 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator VkBindImageMemoryInfo const&() const
```

Границы Ctags · строки 12613–12616

```
12615 Возвращает *reinterpret_cast<const VkBindImageMemoryInfo *>( this )
```

<a id="sym-1956304"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator VkBindImageMemoryInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12618 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator VkBindImageMemoryInfo&()
```

Границы Ctags · строки 12618–12621

```
12620 Возвращает *reinterpret_cast<VkBindImageMemoryInfo *>( this )
```

<a id="sym-1956305"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator VkBindImageMemoryInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12623 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator VkBindImageMemoryInfo const*() const
```

Границы Ctags · строки 12623–12626

```
12625 Возвращает reinterpret_cast<const VkBindImageMemoryInfo *>( this )
```

<a id="sym-1956306"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator VkBindImageMemoryInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12628 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator VkBindImageMemoryInfo*()
```

Границы Ctags · строки 12628–12631

```
12630 Возвращает reinterpret_cast<VkBindImageMemoryInfo *>( this )
```

<a id="sym-1956307"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12634 · function

```
std::tuple<StructureType const &,const void * const &,Image const &,DeviceMemory const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, image, memory, memoryOffset . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12634–12637

```
12636 Возвращает std::tie( sType, pNext, image, memory, memoryOffset )
```

<a id="sym-1956308"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12641 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator <=>(BindImageMemoryInfo const &) const
```

Явное объявление · строки 12641–12641

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956309"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12643 · function

```
bool VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator ==(BindImageMemoryInfo const & rhs) const
```

AST · строки 12643–12650

```
12645 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
12646   Возвращает this->reflect() == rhs.reflect()
12647   Ветка препроцессора — # else
12648     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( image == rhs.image ) && ( memory == rhs.memory ) && ( memoryOffset == rhs.memoryOffset )
```

<a id="sym-1956310"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12652 · function

```
bool VULKAN_HPP_NAMESPACE::BindImageMemoryInfo::operator !=(BindImageMemoryInfo const & rhs) const
```

AST · строки 12652–12655

```
12654 Возвращает !operator==( rhs )
```

<a id="sym-1956311"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::BindImageMemorySwapchainInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12693 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::BindImageMemorySwapchainInfoKHR(SwapchainKHR swapchain_={},uint32_t imageIndex_={},const void * pNext_=nullptr)
```

AST · строки 12693–12698

```
12694 Инициализирует — : pNext{ pNext_ } , swapchain{ swapchain_ } , imageIndex{ imageIndex_ }
12697 Пустое тело функции.
```

<a id="sym-1956312"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::BindImageMemorySwapchainInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12700 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::BindImageMemorySwapchainInfoKHR(BindImageMemorySwapchainInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956313"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::BindImageMemorySwapchainInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12702 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::BindImageMemorySwapchainInfoKHR(VkBindImageMemorySwapchainInfoKHR const & rhs)
```

AST · строки 12702–12705

```
12703 Инициализирует — : BindImageMemorySwapchainInfoKHR( *reinterpret_cast<BindImageMemorySwapchainInfoKHR const *>( &rhs ) )
12704 Пустое тело функции.
```

<a id="sym-1956314"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12707 · prototype

```
BindImageMemorySwapchainInfoKHR & VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator =(BindImageMemorySwapchainInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956315"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12710 · function

```
BindImageMemorySwapchainInfoKHR & VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator =(VkBindImageMemorySwapchainInfoKHR const & rhs)
```

Границы Ctags · строки 12710–12714

```
12712 Записывает в *this значение *reinterpret_cast<BindImageMemorySwapchainInfoKHR const *>( &rhs )
12713 Возвращает *this
```

<a id="sym-1956316"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12717 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemorySwapchainInfoKHR & VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 12717–12721

```
12719 Записывает в pNext значение pNext_
12720 Возвращает *this
```

<a id="sym-1956317"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12723 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemorySwapchainInfoKHR && VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 12723–12727

```
12725 Записывает в pNext значение pNext_
12726 Возвращает std::move( *this )
```

<a id="sym-1956318"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::setSwapchain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12729 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemorySwapchainInfoKHR & VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::setSwapchain(SwapchainKHR swapchain_)
```

Границы Ctags · строки 12729–12733

```
12731 Записывает в swapchain значение swapchain_
12732 Возвращает *this
```

<a id="sym-1956319"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::setSwapchain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12735 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemorySwapchainInfoKHR && VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::setSwapchain(SwapchainKHR swapchain_)
```

Границы Ctags · строки 12735–12739

```
12737 Записывает в swapchain значение swapchain_
12738 Возвращает std::move( *this )
```

<a id="sym-1956320"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::setImageIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12741 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemorySwapchainInfoKHR & VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::setImageIndex(uint32_t imageIndex_)
```

Границы Ctags · строки 12741–12745

```
12743 Записывает в imageIndex значение imageIndex_
12744 Возвращает *this
```

<a id="sym-1956321"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::setImageIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12747 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImageMemorySwapchainInfoKHR && VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::setImageIndex(uint32_t imageIndex_)
```

Границы Ctags · строки 12747–12751

```
12749 Записывает в imageIndex значение imageIndex_
12750 Возвращает std::move( *this )
```

<a id="sym-1956322"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator VkBindImageMemorySwapchainInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12754 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator VkBindImageMemorySwapchainInfoKHR const&() const
```

Границы Ctags · строки 12754–12757

```
12756 Возвращает *reinterpret_cast<const VkBindImageMemorySwapchainInfoKHR *>( this )
```

<a id="sym-1956323"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator VkBindImageMemorySwapchainInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12759 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator VkBindImageMemorySwapchainInfoKHR&()
```

Границы Ctags · строки 12759–12762

```
12761 Возвращает *reinterpret_cast<VkBindImageMemorySwapchainInfoKHR *>( this )
```

<a id="sym-1956324"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator VkBindImageMemorySwapchainInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12764 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator VkBindImageMemorySwapchainInfoKHR const*() const
```

Границы Ctags · строки 12764–12767

```
12766 Возвращает reinterpret_cast<const VkBindImageMemorySwapchainInfoKHR *>( this )
```

<a id="sym-1956325"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator VkBindImageMemorySwapchainInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12769 · function

```
VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator VkBindImageMemorySwapchainInfoKHR*()
```

Границы Ctags · строки 12769–12772

```
12771 Возвращает reinterpret_cast<VkBindImageMemorySwapchainInfoKHR *>( this )
```

<a id="sym-1956326"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12775 · function

```
std::tuple<StructureType const &,const void * const &,SwapchainKHR const &,uint32_t const &> VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, swapchain, imageIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12775–12778

```
12777 Возвращает std::tie( sType, pNext, swapchain, imageIndex )
```

<a id="sym-1956327"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12782 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator <=>(BindImageMemorySwapchainInfoKHR const &) const
```

Явное объявление · строки 12782–12782

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956328"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12784 · function

```
bool VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator ==(BindImageMemorySwapchainInfoKHR const & rhs) const
```

AST · строки 12784–12791

```
12786 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
12787   Возвращает this->reflect() == rhs.reflect()
12788   Ветка препроцессора — # else
12789     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( swapchain == rhs.swapchain ) && ( imageIndex == rhs.imageIndex )
```

<a id="sym-1956329"></a>

## VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12793 · function

```
bool VULKAN_HPP_NAMESPACE::BindImageMemorySwapchainInfoKHR::operator !=(BindImageMemorySwapchainInfoKHR const & rhs) const
```

AST · строки 12793–12796

```
12795 Возвращает !operator==( rhs )
```

<a id="sym-1956330"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::BindImagePlaneMemoryInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12829 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::BindImagePlaneMemoryInfo(ImageAspectFlagBits planeAspect_=ImageAspectFlagBits::eColor,const void * pNext_=nullptr)
```

Границы Ctags · строки 12829–12834

```
12833 Пустое тело функции.
```

<a id="sym-1956331"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::BindImagePlaneMemoryInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12836 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::BindImagePlaneMemoryInfo(BindImagePlaneMemoryInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956332"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::BindImagePlaneMemoryInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12838 · function

```
VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::BindImagePlaneMemoryInfo(VkBindImagePlaneMemoryInfo const & rhs)
```

AST · строки 12838–12841

```
12839 Инициализирует — : BindImagePlaneMemoryInfo( *reinterpret_cast<BindImagePlaneMemoryInfo const *>( &rhs ) )
12840 Пустое тело функции.
```

<a id="sym-1956333"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12843 · prototype

```
BindImagePlaneMemoryInfo & VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator =(BindImagePlaneMemoryInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956334"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12846 · function

```
BindImagePlaneMemoryInfo & VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator =(VkBindImagePlaneMemoryInfo const & rhs)
```

Границы Ctags · строки 12846–12850

```
12848 Записывает в *this значение *reinterpret_cast<BindImagePlaneMemoryInfo const *>( &rhs )
12849 Возвращает *this
```

<a id="sym-1956335"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12853 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImagePlaneMemoryInfo & VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 12853–12857

```
12855 Записывает в pNext значение pNext_
12856 Возвращает *this
```

<a id="sym-1956336"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12859 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImagePlaneMemoryInfo && VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 12859–12863

```
12861 Записывает в pNext значение pNext_
12862 Возвращает std::move( *this )
```

<a id="sym-1956337"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::setPlaneAspect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12865 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImagePlaneMemoryInfo & VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::setPlaneAspect(ImageAspectFlagBits planeAspect_)
```

Границы Ctags · строки 12865–12869

```
12867 Записывает в planeAspect значение planeAspect_
12868 Возвращает *this
```

<a id="sym-1956338"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::setPlaneAspect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12871 · function

```
VULKAN_HPP_CONSTEXPR_14 BindImagePlaneMemoryInfo && VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::setPlaneAspect(ImageAspectFlagBits planeAspect_)
```

Границы Ctags · строки 12871–12875

```
12873 Записывает в planeAspect значение planeAspect_
12874 Возвращает std::move( *this )
```

<a id="sym-1956339"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator VkBindImagePlaneMemoryInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12878 · function

```
VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator VkBindImagePlaneMemoryInfo const&() const
```

Границы Ctags · строки 12878–12881

```
12880 Возвращает *reinterpret_cast<const VkBindImagePlaneMemoryInfo *>( this )
```

<a id="sym-1956340"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator VkBindImagePlaneMemoryInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12883 · function

```
VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator VkBindImagePlaneMemoryInfo&()
```

Границы Ctags · строки 12883–12886

```
12885 Возвращает *reinterpret_cast<VkBindImagePlaneMemoryInfo *>( this )
```

<a id="sym-1956341"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator VkBindImagePlaneMemoryInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12888 · function

```
VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator VkBindImagePlaneMemoryInfo const*() const
```

Границы Ctags · строки 12888–12891

```
12890 Возвращает reinterpret_cast<const VkBindImagePlaneMemoryInfo *>( this )
```

<a id="sym-1956342"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator VkBindImagePlaneMemoryInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12893 · function

```
VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator VkBindImagePlaneMemoryInfo*()
```

Границы Ctags · строки 12893–12896

```
12895 Возвращает reinterpret_cast<VkBindImagePlaneMemoryInfo *>( this )
```

<a id="sym-1956343"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12899 · function

```
std::tuple<StructureType const &,const void * const &,ImageAspectFlagBits const &> VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, planeAspect . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 12899–12902

```
12901 Возвращает std::tie( sType, pNext, planeAspect )
```

<a id="sym-1956344"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12906 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator <=>(BindImagePlaneMemoryInfo const &) const
```

Явное объявление · строки 12906–12906

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956345"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12908 · function

```
bool VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator ==(BindImagePlaneMemoryInfo const & rhs) const
```

AST · строки 12908–12915

```
12910 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
12911   Возвращает this->reflect() == rhs.reflect()
12912   Ветка препроцессора — # else
12913     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( planeAspect == rhs.planeAspect )
```

<a id="sym-1956346"></a>

## VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12917 · function

```
bool VULKAN_HPP_NAMESPACE::BindImagePlaneMemoryInfo::operator !=(BindImagePlaneMemoryInfo const & rhs) const
```

AST · строки 12917–12920

```
12919 Возвращает !operator==( rhs )
```

<a id="sym-1956347"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::BindIndexBufferIndirectCommandEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12953 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::BindIndexBufferIndirectCommandEXT(DeviceAddress bufferAddress_={},uint32_t size_={},IndexType indexType_=IndexType::eUint16)
```

AST · строки 12953–12958

```
12954 Инициализирует — : bufferAddress{ bufferAddress_ } , size{ size_ } , indexType{ indexType_ }
12957 Пустое тело функции.
```

<a id="sym-1956348"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::BindIndexBufferIndirectCommandEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12960 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::BindIndexBufferIndirectCommandEXT(BindIndexBufferIndirectCommandEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956349"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::BindIndexBufferIndirectCommandEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12962 · function

```
VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::BindIndexBufferIndirectCommandEXT(VkBindIndexBufferIndirectCommandEXT const & rhs)
```

AST · строки 12962–12965

```
12963 Инициализирует — : BindIndexBufferIndirectCommandEXT( *reinterpret_cast<BindIndexBufferIndirectCommandEXT const *>( &rhs ) )
12964 Пустое тело функции.
```

<a id="sym-1956350"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12967 · prototype

```
BindIndexBufferIndirectCommandEXT & VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator =(BindIndexBufferIndirectCommandEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956351"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12970 · function

```
BindIndexBufferIndirectCommandEXT & VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator =(VkBindIndexBufferIndirectCommandEXT const & rhs)
```

Границы Ctags · строки 12970–12974

```
12972 Записывает в *this значение *reinterpret_cast<BindIndexBufferIndirectCommandEXT const *>( &rhs )
12973 Возвращает *this
```

<a id="sym-1956352"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::setBufferAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12977 · function

```
VULKAN_HPP_CONSTEXPR_14 BindIndexBufferIndirectCommandEXT & VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::setBufferAddress(DeviceAddress bufferAddress_)
```

Границы Ctags · строки 12977–12981

```
12979 Записывает в bufferAddress значение bufferAddress_
12980 Возвращает *this
```

<a id="sym-1956353"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::setBufferAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12983 · function

```
VULKAN_HPP_CONSTEXPR_14 BindIndexBufferIndirectCommandEXT && VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::setBufferAddress(DeviceAddress bufferAddress_)
```

Границы Ctags · строки 12983–12987

```
12985 Записывает в bufferAddress значение bufferAddress_
12986 Возвращает std::move( *this )
```

<a id="sym-1956354"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12989 · function

```
VULKAN_HPP_CONSTEXPR_14 BindIndexBufferIndirectCommandEXT & VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::setSize(uint32_t size_)
```

Границы Ctags · строки 12989–12993

```
12991 Записывает в size значение size_
12992 Возвращает *this
```

<a id="sym-1956355"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 12995 · function

```
VULKAN_HPP_CONSTEXPR_14 BindIndexBufferIndirectCommandEXT && VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::setSize(uint32_t size_)
```

Границы Ctags · строки 12995–12999

```
12997 Записывает в size значение size_
12998 Возвращает std::move( *this )
```

<a id="sym-1956356"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13001 · function

```
VULKAN_HPP_CONSTEXPR_14 BindIndexBufferIndirectCommandEXT & VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::setIndexType(IndexType indexType_)
```

Границы Ctags · строки 13001–13005

```
13003 Записывает в indexType значение indexType_
13004 Возвращает *this
```

<a id="sym-1956357"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13007 · function

```
VULKAN_HPP_CONSTEXPR_14 BindIndexBufferIndirectCommandEXT && VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::setIndexType(IndexType indexType_)
```

Границы Ctags · строки 13007–13011

```
13009 Записывает в indexType значение indexType_
13010 Возвращает std::move( *this )
```

<a id="sym-1956358"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator VkBindIndexBufferIndirectCommandEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13014 · function

```
VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator VkBindIndexBufferIndirectCommandEXT const&() const
```

Границы Ctags · строки 13014–13017

```
13016 Возвращает *reinterpret_cast<const VkBindIndexBufferIndirectCommandEXT *>( this )
```

<a id="sym-1956359"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator VkBindIndexBufferIndirectCommandEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13019 · function

```
VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator VkBindIndexBufferIndirectCommandEXT&()
```

Границы Ctags · строки 13019–13022

```
13021 Возвращает *reinterpret_cast<VkBindIndexBufferIndirectCommandEXT *>( this )
```

<a id="sym-1956360"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator VkBindIndexBufferIndirectCommandEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13024 · function

```
VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator VkBindIndexBufferIndirectCommandEXT const*() const
```

Границы Ctags · строки 13024–13027

```
13026 Возвращает reinterpret_cast<const VkBindIndexBufferIndirectCommandEXT *>( this )
```

<a id="sym-1956361"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator VkBindIndexBufferIndirectCommandEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13029 · function

```
VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator VkBindIndexBufferIndirectCommandEXT*()
```

Границы Ctags · строки 13029–13032

```
13031 Возвращает reinterpret_cast<VkBindIndexBufferIndirectCommandEXT *>( this )
```

<a id="sym-1956362"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13035 · function

```
std::tuple<DeviceAddress const &,uint32_t const &,IndexType const &> VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::reflect() const
```

Возвращает результат std::tie с аргументами  bufferAddress, size, indexType . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13035–13038

```
13037 Возвращает std::tie( bufferAddress, size, indexType )
```

<a id="sym-1956363"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13042 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator <=>(BindIndexBufferIndirectCommandEXT const &) const
```

Явное объявление · строки 13042–13042

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956364"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13044 · function

```
bool VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator ==(BindIndexBufferIndirectCommandEXT const & rhs) const
```

AST · строки 13044–13051

```
13046 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
13047   Возвращает this->reflect() == rhs.reflect()
13048   Ветка препроцессора — # else
13049     Возвращает ( bufferAddress == rhs.bufferAddress ) && ( size == rhs.size ) && ( indexType == rhs.indexType )
```

<a id="sym-1956365"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13053 · function

```
bool VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandEXT::operator !=(BindIndexBufferIndirectCommandEXT const & rhs) const
```

AST · строки 13053–13056

```
13055 Возвращает !operator==( rhs )
```

<a id="sym-1956366"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::BindIndexBufferIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13081 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::BindIndexBufferIndirectCommandNV(DeviceAddress bufferAddress_={},uint32_t size_={},IndexType indexType_=IndexType::eUint16)
```

AST · строки 13081–13086

```
13082 Инициализирует — : bufferAddress{ bufferAddress_ } , size{ size_ } , indexType{ indexType_ }
13085 Пустое тело функции.
```

<a id="sym-1956367"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::BindIndexBufferIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13088 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::BindIndexBufferIndirectCommandNV(BindIndexBufferIndirectCommandNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956368"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::BindIndexBufferIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13090 · function

```
VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::BindIndexBufferIndirectCommandNV(VkBindIndexBufferIndirectCommandNV const & rhs)
```

AST · строки 13090–13093

```
13091 Инициализирует — : BindIndexBufferIndirectCommandNV( *reinterpret_cast<BindIndexBufferIndirectCommandNV const *>( &rhs ) )
13092 Пустое тело функции.
```

<a id="sym-1956369"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13095 · prototype

```
BindIndexBufferIndirectCommandNV & VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator =(BindIndexBufferIndirectCommandNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956370"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13098 · function

```
BindIndexBufferIndirectCommandNV & VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator =(VkBindIndexBufferIndirectCommandNV const & rhs)
```

Границы Ctags · строки 13098–13102

```
13100 Записывает в *this значение *reinterpret_cast<BindIndexBufferIndirectCommandNV const *>( &rhs )
13101 Возвращает *this
```

<a id="sym-1956371"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::setBufferAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13105 · function

```
VULKAN_HPP_CONSTEXPR_14 BindIndexBufferIndirectCommandNV & VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::setBufferAddress(DeviceAddress bufferAddress_)
```

Границы Ctags · строки 13105–13109

```
13107 Записывает в bufferAddress значение bufferAddress_
13108 Возвращает *this
```

<a id="sym-1956372"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::setBufferAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13111 · function

```
VULKAN_HPP_CONSTEXPR_14 BindIndexBufferIndirectCommandNV && VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::setBufferAddress(DeviceAddress bufferAddress_)
```

Границы Ctags · строки 13111–13115

```
13113 Записывает в bufferAddress значение bufferAddress_
13114 Возвращает std::move( *this )
```

<a id="sym-1956373"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13117 · function

```
VULKAN_HPP_CONSTEXPR_14 BindIndexBufferIndirectCommandNV & VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::setSize(uint32_t size_)
```

Границы Ctags · строки 13117–13121

```
13119 Записывает в size значение size_
13120 Возвращает *this
```

<a id="sym-1956374"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13123 · function

```
VULKAN_HPP_CONSTEXPR_14 BindIndexBufferIndirectCommandNV && VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::setSize(uint32_t size_)
```

Границы Ctags · строки 13123–13127

```
13125 Записывает в size значение size_
13126 Возвращает std::move( *this )
```

<a id="sym-1956375"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13129 · function

```
VULKAN_HPP_CONSTEXPR_14 BindIndexBufferIndirectCommandNV & VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::setIndexType(IndexType indexType_)
```

Границы Ctags · строки 13129–13133

```
13131 Записывает в indexType значение indexType_
13132 Возвращает *this
```

<a id="sym-1956376"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::setIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13135 · function

```
VULKAN_HPP_CONSTEXPR_14 BindIndexBufferIndirectCommandNV && VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::setIndexType(IndexType indexType_)
```

Границы Ctags · строки 13135–13139

```
13137 Записывает в indexType значение indexType_
13138 Возвращает std::move( *this )
```

<a id="sym-1956377"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator VkBindIndexBufferIndirectCommandNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13142 · function

```
VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator VkBindIndexBufferIndirectCommandNV const&() const
```

Границы Ctags · строки 13142–13145

```
13144 Возвращает *reinterpret_cast<const VkBindIndexBufferIndirectCommandNV *>( this )
```

<a id="sym-1956378"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator VkBindIndexBufferIndirectCommandNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13147 · function

```
VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator VkBindIndexBufferIndirectCommandNV&()
```

Границы Ctags · строки 13147–13150

```
13149 Возвращает *reinterpret_cast<VkBindIndexBufferIndirectCommandNV *>( this )
```

<a id="sym-1956379"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator VkBindIndexBufferIndirectCommandNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13152 · function

```
VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator VkBindIndexBufferIndirectCommandNV const*() const
```

Границы Ctags · строки 13152–13155

```
13154 Возвращает reinterpret_cast<const VkBindIndexBufferIndirectCommandNV *>( this )
```

<a id="sym-1956380"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator VkBindIndexBufferIndirectCommandNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13157 · function

```
VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator VkBindIndexBufferIndirectCommandNV*()
```

Границы Ctags · строки 13157–13160

```
13159 Возвращает reinterpret_cast<VkBindIndexBufferIndirectCommandNV *>( this )
```

<a id="sym-1956381"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13163 · function

```
std::tuple<DeviceAddress const &,uint32_t const &,IndexType const &> VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::reflect() const
```

Возвращает результат std::tie с аргументами  bufferAddress, size, indexType . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13163–13166

```
13165 Возвращает std::tie( bufferAddress, size, indexType )
```

<a id="sym-1956382"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13170 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator <=>(BindIndexBufferIndirectCommandNV const &) const
```

Явное объявление · строки 13170–13170

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956383"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13172 · function

```
bool VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator ==(BindIndexBufferIndirectCommandNV const & rhs) const
```

AST · строки 13172–13179

```
13174 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
13175   Возвращает this->reflect() == rhs.reflect()
13176   Ветка препроцессора — # else
13177     Возвращает ( bufferAddress == rhs.bufferAddress ) && ( size == rhs.size ) && ( indexType == rhs.indexType )
```

<a id="sym-1956384"></a>

## VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13181 · function

```
bool VULKAN_HPP_NAMESPACE::BindIndexBufferIndirectCommandNV::operator !=(BindIndexBufferIndirectCommandNV const & rhs) const
```

AST · строки 13181–13184

```
13183 Возвращает !operator==( rhs )
```

<a id="sym-1956385"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::BindMemoryStatus

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13210 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindMemoryStatus::BindMemoryStatus(Result * pResult_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 13210–13214

```
13213 Пустое тело функции.
```

<a id="sym-1956386"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::BindMemoryStatus

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13216 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindMemoryStatus::BindMemoryStatus(BindMemoryStatus const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956387"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::BindMemoryStatus

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13218 · function

```
VULKAN_HPP_NAMESPACE::BindMemoryStatus::BindMemoryStatus(VkBindMemoryStatus const & rhs)
```

AST · строки 13218–13218

```
13218 Инициализирует — : BindMemoryStatus( *reinterpret_cast<BindMemoryStatus const *>( &rhs ) )
13218 Пустое тело функции.
```

<a id="sym-1956388"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13220 · prototype

```
BindMemoryStatus & VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator =(BindMemoryStatus const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956389"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13223 · function

```
BindMemoryStatus & VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator =(VkBindMemoryStatus const & rhs)
```

Границы Ctags · строки 13223–13227

```
13225 Записывает в *this значение *reinterpret_cast<BindMemoryStatus const *>( &rhs )
13226 Возвращает *this
```

<a id="sym-1956390"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13230 · function

```
VULKAN_HPP_CONSTEXPR_14 BindMemoryStatus & VULKAN_HPP_NAMESPACE::BindMemoryStatus::setPNext(const void * pNext_)
```

Границы Ctags · строки 13230–13234

```
13232 Записывает в pNext значение pNext_
13233 Возвращает *this
```

<a id="sym-1956391"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13236 · function

```
VULKAN_HPP_CONSTEXPR_14 BindMemoryStatus && VULKAN_HPP_NAMESPACE::BindMemoryStatus::setPNext(const void * pNext_)
```

Границы Ctags · строки 13236–13240

```
13238 Записывает в pNext значение pNext_
13239 Возвращает std::move( *this )
```

<a id="sym-1956392"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::setPResult

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13242 · function

```
VULKAN_HPP_CONSTEXPR_14 BindMemoryStatus & VULKAN_HPP_NAMESPACE::BindMemoryStatus::setPResult(Result * pResult_)
```

Границы Ctags · строки 13242–13246

```
13244 Записывает в pResult значение pResult_
13245 Возвращает *this
```

<a id="sym-1956393"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::setPResult

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13248 · function

```
VULKAN_HPP_CONSTEXPR_14 BindMemoryStatus && VULKAN_HPP_NAMESPACE::BindMemoryStatus::setPResult(Result * pResult_)
```

Границы Ctags · строки 13248–13252

```
13250 Записывает в pResult значение pResult_
13251 Возвращает std::move( *this )
```

<a id="sym-1956394"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator VkBindMemoryStatus const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13255 · function

```
VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator VkBindMemoryStatus const&() const
```

Границы Ctags · строки 13255–13258

```
13257 Возвращает *reinterpret_cast<const VkBindMemoryStatus *>( this )
```

<a id="sym-1956395"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator VkBindMemoryStatus&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13260 · function

```
VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator VkBindMemoryStatus&()
```

Границы Ctags · строки 13260–13263

```
13262 Возвращает *reinterpret_cast<VkBindMemoryStatus *>( this )
```

<a id="sym-1956396"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator VkBindMemoryStatus const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13265 · function

```
VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator VkBindMemoryStatus const*() const
```

Границы Ctags · строки 13265–13268

```
13267 Возвращает reinterpret_cast<const VkBindMemoryStatus *>( this )
```

<a id="sym-1956397"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator VkBindMemoryStatus*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13270 · function

```
VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator VkBindMemoryStatus*()
```

Границы Ctags · строки 13270–13273

```
13272 Возвращает reinterpret_cast<VkBindMemoryStatus *>( this )
```

<a id="sym-1956398"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13276 · function

```
std::tuple<StructureType const &,const void * const &,Result * const &> VULKAN_HPP_NAMESPACE::BindMemoryStatus::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pResult . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13276–13279

```
13278 Возвращает std::tie( sType, pNext, pResult )
```

<a id="sym-1956399"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13283 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator <=>(BindMemoryStatus const &) const
```

Явное объявление · строки 13283–13283

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956400"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13285 · function

```
bool VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator ==(BindMemoryStatus const & rhs) const
```

AST · строки 13285–13292

```
13287 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
13288   Возвращает this->reflect() == rhs.reflect()
13289   Ветка препроцессора — # else
13290     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pResult == rhs.pResult )
```

<a id="sym-1956401"></a>

## VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13294 · function

```
bool VULKAN_HPP_NAMESPACE::BindMemoryStatus::operator !=(BindMemoryStatus const & rhs) const
```

AST · строки 13294–13297

```
13296 Возвращает !operator==( rhs )
```

<a id="sym-1956402"></a>

## VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::BindPipelineIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13329 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::BindPipelineIndirectCommandNV(DeviceAddress pipelineAddress_={} )
```

Границы Ctags · строки 13329–13329

```
13329 Пустое тело функции.
```

<a id="sym-1956403"></a>

## VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::BindPipelineIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13331 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::BindPipelineIndirectCommandNV(BindPipelineIndirectCommandNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956404"></a>

## VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::BindPipelineIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13333 · function

```
VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::BindPipelineIndirectCommandNV(VkBindPipelineIndirectCommandNV const & rhs)
```

AST · строки 13333–13336

```
13334 Инициализирует — : BindPipelineIndirectCommandNV( *reinterpret_cast<BindPipelineIndirectCommandNV const *>( &rhs ) )
13335 Пустое тело функции.
```

<a id="sym-1956405"></a>

## VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13338 · prototype

```
BindPipelineIndirectCommandNV & VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator =(BindPipelineIndirectCommandNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956406"></a>

## VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13341 · function

```
BindPipelineIndirectCommandNV & VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator =(VkBindPipelineIndirectCommandNV const & rhs)
```

Границы Ctags · строки 13341–13345

```
13343 Записывает в *this значение *reinterpret_cast<BindPipelineIndirectCommandNV const *>( &rhs )
13344 Возвращает *this
```

<a id="sym-1956407"></a>

## VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::setPipelineAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13348 · function

```
VULKAN_HPP_CONSTEXPR_14 BindPipelineIndirectCommandNV & VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::setPipelineAddress(DeviceAddress pipelineAddress_)
```

Границы Ctags · строки 13348–13352

```
13350 Записывает в pipelineAddress значение pipelineAddress_
13351 Возвращает *this
```

<a id="sym-1956408"></a>

## VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::setPipelineAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13354 · function

```
VULKAN_HPP_CONSTEXPR_14 BindPipelineIndirectCommandNV && VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::setPipelineAddress(DeviceAddress pipelineAddress_)
```

Границы Ctags · строки 13354–13358

```
13356 Записывает в pipelineAddress значение pipelineAddress_
13357 Возвращает std::move( *this )
```

<a id="sym-1956409"></a>

## VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator VkBindPipelineIndirectCommandNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13361 · function

```
VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator VkBindPipelineIndirectCommandNV const&() const
```

Границы Ctags · строки 13361–13364

```
13363 Возвращает *reinterpret_cast<const VkBindPipelineIndirectCommandNV *>( this )
```

<a id="sym-1956410"></a>

## VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator VkBindPipelineIndirectCommandNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13366 · function

```
VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator VkBindPipelineIndirectCommandNV&()
```

Границы Ctags · строки 13366–13369

```
13368 Возвращает *reinterpret_cast<VkBindPipelineIndirectCommandNV *>( this )
```

<a id="sym-1956411"></a>

## VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator VkBindPipelineIndirectCommandNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13371 · function

```
VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator VkBindPipelineIndirectCommandNV const*() const
```

Границы Ctags · строки 13371–13374

```
13373 Возвращает reinterpret_cast<const VkBindPipelineIndirectCommandNV *>( this )
```

<a id="sym-1956412"></a>

## VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator VkBindPipelineIndirectCommandNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13376 · function

```
VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator VkBindPipelineIndirectCommandNV*()
```

Границы Ctags · строки 13376–13379

```
13378 Возвращает reinterpret_cast<VkBindPipelineIndirectCommandNV *>( this )
```

<a id="sym-1956413"></a>

## VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13382 · function

```
std::tuple<DeviceAddress const &> VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::reflect() const
```

Возвращает результат std::tie с аргументами  pipelineAddress . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13382–13385

```
13384 Возвращает std::tie( pipelineAddress )
```

<a id="sym-1956414"></a>

## VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13389 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator <=>(BindPipelineIndirectCommandNV const &) const
```

Явное объявление · строки 13389–13389

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956415"></a>

## VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13391 · function

```
bool VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator ==(BindPipelineIndirectCommandNV const & rhs) const
```

AST · строки 13391–13398

```
13393 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
13394   Возвращает this->reflect() == rhs.reflect()
13395   Ветка препроцессора — # else
13396     Возвращает ( pipelineAddress == rhs.pipelineAddress )
```

<a id="sym-1956416"></a>

## VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13400 · function

```
bool VULKAN_HPP_NAMESPACE::BindPipelineIndirectCommandNV::operator !=(BindPipelineIndirectCommandNV const & rhs) const
```

AST · строки 13400–13403

```
13402 Возвращает !operator==( rhs )
```

<a id="sym-1956417"></a>

## VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::BindShaderGroupIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13425 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::BindShaderGroupIndirectCommandNV(uint32_t groupIndex_={} )
```

Границы Ctags · строки 13425–13425

```
13425 Пустое тело функции.
```

<a id="sym-1956418"></a>

## VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::BindShaderGroupIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13427 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::BindShaderGroupIndirectCommandNV(BindShaderGroupIndirectCommandNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956419"></a>

## VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::BindShaderGroupIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13429 · function

```
VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::BindShaderGroupIndirectCommandNV(VkBindShaderGroupIndirectCommandNV const & rhs)
```

AST · строки 13429–13432

```
13430 Инициализирует — : BindShaderGroupIndirectCommandNV( *reinterpret_cast<BindShaderGroupIndirectCommandNV const *>( &rhs ) )
13431 Пустое тело функции.
```

<a id="sym-1956420"></a>

## VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13434 · prototype

```
BindShaderGroupIndirectCommandNV & VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator =(BindShaderGroupIndirectCommandNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956421"></a>

## VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13437 · function

```
BindShaderGroupIndirectCommandNV & VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator =(VkBindShaderGroupIndirectCommandNV const & rhs)
```

Границы Ctags · строки 13437–13441

```
13439 Записывает в *this значение *reinterpret_cast<BindShaderGroupIndirectCommandNV const *>( &rhs )
13440 Возвращает *this
```

<a id="sym-1956422"></a>

## VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::setGroupIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13444 · function

```
VULKAN_HPP_CONSTEXPR_14 BindShaderGroupIndirectCommandNV & VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::setGroupIndex(uint32_t groupIndex_)
```

Границы Ctags · строки 13444–13448

```
13446 Записывает в groupIndex значение groupIndex_
13447 Возвращает *this
```

<a id="sym-1956423"></a>

## VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::setGroupIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13450 · function

```
VULKAN_HPP_CONSTEXPR_14 BindShaderGroupIndirectCommandNV && VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::setGroupIndex(uint32_t groupIndex_)
```

Границы Ctags · строки 13450–13454

```
13452 Записывает в groupIndex значение groupIndex_
13453 Возвращает std::move( *this )
```

<a id="sym-1956424"></a>

## VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator VkBindShaderGroupIndirectCommandNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13457 · function

```
VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator VkBindShaderGroupIndirectCommandNV const&() const
```

Границы Ctags · строки 13457–13460

```
13459 Возвращает *reinterpret_cast<const VkBindShaderGroupIndirectCommandNV *>( this )
```

<a id="sym-1956425"></a>

## VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator VkBindShaderGroupIndirectCommandNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13462 · function

```
VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator VkBindShaderGroupIndirectCommandNV&()
```

Границы Ctags · строки 13462–13465

```
13464 Возвращает *reinterpret_cast<VkBindShaderGroupIndirectCommandNV *>( this )
```

<a id="sym-1956426"></a>

## VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator VkBindShaderGroupIndirectCommandNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13467 · function

```
VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator VkBindShaderGroupIndirectCommandNV const*() const
```

Границы Ctags · строки 13467–13470

```
13469 Возвращает reinterpret_cast<const VkBindShaderGroupIndirectCommandNV *>( this )
```

<a id="sym-1956427"></a>

## VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator VkBindShaderGroupIndirectCommandNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13472 · function

```
VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator VkBindShaderGroupIndirectCommandNV*()
```

Границы Ctags · строки 13472–13475

```
13474 Возвращает reinterpret_cast<VkBindShaderGroupIndirectCommandNV *>( this )
```

<a id="sym-1956428"></a>

## VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13478 · function

```
std::tuple<uint32_t const &> VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::reflect() const
```

Возвращает результат std::tie с аргументами  groupIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13478–13481

```
13480 Возвращает std::tie( groupIndex )
```

<a id="sym-1956429"></a>

## VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13485 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator <=>(BindShaderGroupIndirectCommandNV const &) const
```

Явное объявление · строки 13485–13485

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956430"></a>

## VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13487 · function

```
bool VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator ==(BindShaderGroupIndirectCommandNV const & rhs) const
```

AST · строки 13487–13494

```
13489 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
13490   Возвращает this->reflect() == rhs.reflect()
13491   Ветка препроцессора — # else
13492     Возвращает ( groupIndex == rhs.groupIndex )
```

<a id="sym-1956431"></a>

## VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13496 · function

```
bool VULKAN_HPP_NAMESPACE::BindShaderGroupIndirectCommandNV::operator !=(BindShaderGroupIndirectCommandNV const & rhs) const
```

AST · строки 13496–13499

```
13498 Возвращает !operator==( rhs )
```

<a id="sym-1956432"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::SparseMemoryBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13520 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseMemoryBind::SparseMemoryBind(DeviceSize resourceOffset_={},DeviceSize size_={},DeviceMemory memory_={},DeviceSize memoryOffset_={},SparseMemoryBindFlags flags_={} )
```

Границы Ctags · строки 13520–13531

```
13530 Пустое тело функции.
```

<a id="sym-1956433"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::SparseMemoryBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13533 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseMemoryBind::SparseMemoryBind(SparseMemoryBind const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956434"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::SparseMemoryBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13535 · function

```
VULKAN_HPP_NAMESPACE::SparseMemoryBind::SparseMemoryBind(VkSparseMemoryBind const & rhs)
```

AST · строки 13535–13535

```
13535 Инициализирует — : SparseMemoryBind( *reinterpret_cast<SparseMemoryBind const *>( &rhs ) )
13535 Пустое тело функции.
```

<a id="sym-1956435"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13537 · prototype

```
SparseMemoryBind & VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator =(SparseMemoryBind const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956436"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13540 · function

```
SparseMemoryBind & VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator =(VkSparseMemoryBind const & rhs)
```

Границы Ctags · строки 13540–13544

```
13542 Записывает в *this значение *reinterpret_cast<SparseMemoryBind const *>( &rhs )
13543 Возвращает *this
```

<a id="sym-1956437"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::setResourceOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13547 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseMemoryBind & VULKAN_HPP_NAMESPACE::SparseMemoryBind::setResourceOffset(DeviceSize resourceOffset_)
```

Границы Ctags · строки 13547–13551

```
13549 Записывает в resourceOffset значение resourceOffset_
13550 Возвращает *this
```

<a id="sym-1956438"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::setResourceOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13553 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseMemoryBind && VULKAN_HPP_NAMESPACE::SparseMemoryBind::setResourceOffset(DeviceSize resourceOffset_)
```

Границы Ctags · строки 13553–13557

```
13555 Записывает в resourceOffset значение resourceOffset_
13556 Возвращает std::move( *this )
```

<a id="sym-1956439"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13559 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseMemoryBind & VULKAN_HPP_NAMESPACE::SparseMemoryBind::setSize(DeviceSize size_)
```

Границы Ctags · строки 13559–13563

```
13561 Записывает в size значение size_
13562 Возвращает *this
```

<a id="sym-1956440"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13565 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseMemoryBind && VULKAN_HPP_NAMESPACE::SparseMemoryBind::setSize(DeviceSize size_)
```

Границы Ctags · строки 13565–13569

```
13567 Записывает в size значение size_
13568 Возвращает std::move( *this )
```

<a id="sym-1956441"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13571 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseMemoryBind & VULKAN_HPP_NAMESPACE::SparseMemoryBind::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 13571–13575

```
13573 Записывает в memory значение memory_
13574 Возвращает *this
```

<a id="sym-1956442"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13577 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseMemoryBind && VULKAN_HPP_NAMESPACE::SparseMemoryBind::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 13577–13581

```
13579 Записывает в memory значение memory_
13580 Возвращает std::move( *this )
```

<a id="sym-1956443"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::setMemoryOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13583 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseMemoryBind & VULKAN_HPP_NAMESPACE::SparseMemoryBind::setMemoryOffset(DeviceSize memoryOffset_)
```

Границы Ctags · строки 13583–13587

```
13585 Записывает в memoryOffset значение memoryOffset_
13586 Возвращает *this
```

<a id="sym-1956444"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::setMemoryOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13589 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseMemoryBind && VULKAN_HPP_NAMESPACE::SparseMemoryBind::setMemoryOffset(DeviceSize memoryOffset_)
```

Границы Ctags · строки 13589–13593

```
13591 Записывает в memoryOffset значение memoryOffset_
13592 Возвращает std::move( *this )
```

<a id="sym-1956445"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13595 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseMemoryBind & VULKAN_HPP_NAMESPACE::SparseMemoryBind::setFlags(SparseMemoryBindFlags flags_)
```

Границы Ctags · строки 13595–13599

```
13597 Записывает в flags значение flags_
13598 Возвращает *this
```

<a id="sym-1956446"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13601 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseMemoryBind && VULKAN_HPP_NAMESPACE::SparseMemoryBind::setFlags(SparseMemoryBindFlags flags_)
```

Границы Ctags · строки 13601–13605

```
13603 Записывает в flags значение flags_
13604 Возвращает std::move( *this )
```

<a id="sym-1956447"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator VkSparseMemoryBind const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13608 · function

```
VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator VkSparseMemoryBind const&() const
```

Границы Ctags · строки 13608–13611

```
13610 Возвращает *reinterpret_cast<const VkSparseMemoryBind *>( this )
```

<a id="sym-1956448"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator VkSparseMemoryBind&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13613 · function

```
VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator VkSparseMemoryBind&()
```

Границы Ctags · строки 13613–13616

```
13615 Возвращает *reinterpret_cast<VkSparseMemoryBind *>( this )
```

<a id="sym-1956449"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator VkSparseMemoryBind const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13618 · function

```
VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator VkSparseMemoryBind const*() const
```

Границы Ctags · строки 13618–13621

```
13620 Возвращает reinterpret_cast<const VkSparseMemoryBind *>( this )
```

<a id="sym-1956450"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator VkSparseMemoryBind*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13623 · function

```
VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator VkSparseMemoryBind*()
```

Границы Ctags · строки 13623–13626

```
13625 Возвращает reinterpret_cast<VkSparseMemoryBind *>( this )
```

<a id="sym-1956451"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13630 · function

```
std::tuple<DeviceSize const &,DeviceSize const &,DeviceMemory const &,DeviceSize const &,SparseMemoryBindFlags const &> VULKAN_HPP_NAMESPACE::SparseMemoryBind::reflect() const
```

Возвращает результат std::tie с аргументами  resourceOffset, size, memory, memoryOffset, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13630–13633

```
13632 Возвращает std::tie( resourceOffset, size, memory, memoryOffset, flags )
```

<a id="sym-1956452"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13637 · prototype

```
auto VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator <=>(SparseMemoryBind const &) const
```

Явное объявление · строки 13637–13637

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956453"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13639 · function

```
bool VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator ==(SparseMemoryBind const & rhs) const
```

AST · строки 13639–13647

```
13641 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
13642   Возвращает this->reflect() == rhs.reflect()
13643   Ветка препроцессора — # else
13644     Возвращает ( resourceOffset == rhs.resourceOffset ) && ( size == rhs.size ) && ( memory == rhs.memory ) && ( memoryOffset == rhs.memoryOffset ) && ( flags == rhs.flags )
```

<a id="sym-1956454"></a>

## VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13649 · function

```
bool VULKAN_HPP_NAMESPACE::SparseMemoryBind::operator !=(SparseMemoryBind const & rhs) const
```

AST · строки 13649–13652

```
13651 Возвращает !operator==( rhs )
```

<a id="sym-1956455"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::SparseBufferMemoryBindInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13677 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::SparseBufferMemoryBindInfo(Buffer buffer_={},uint32_t bindCount_={},const SparseMemoryBind * pBinds_={} )
```

Границы Ctags · строки 13677–13682

```
13681 Пустое тело функции.
```

<a id="sym-1956456"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::SparseBufferMemoryBindInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13684 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::SparseBufferMemoryBindInfo(SparseBufferMemoryBindInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956457"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::SparseBufferMemoryBindInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13686 · function

```
VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::SparseBufferMemoryBindInfo(VkSparseBufferMemoryBindInfo const & rhs)
```

AST · строки 13686–13689

```
13687 Инициализирует — : SparseBufferMemoryBindInfo( *reinterpret_cast<SparseBufferMemoryBindInfo const *>( &rhs ) )
13688 Пустое тело функции.
```

<a id="sym-1956458"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::SparseBufferMemoryBindInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13692 · function

```
VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::SparseBufferMemoryBindInfo(Buffer buffer_,ArrayProxyNoTemporaries<const SparseMemoryBind> const & binds_)
```

AST · строки 13692–13695

```
13693 Инициализирует — : buffer( buffer_ ), bindCount( static_cast<uint32_t>( binds_.size() ) ), pBinds( binds_.data() )
13694 Пустое тело функции.
```

<a id="sym-1956459"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13698 · prototype

```
SparseBufferMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator =(SparseBufferMemoryBindInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956460"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13701 · function

```
SparseBufferMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator =(VkSparseBufferMemoryBindInfo const & rhs)
```

Границы Ctags · строки 13701–13705

```
13703 Записывает в *this значение *reinterpret_cast<SparseBufferMemoryBindInfo const *>( &rhs )
13704 Возвращает *this
```

<a id="sym-1956461"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13708 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseBufferMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 13708–13712

```
13710 Записывает в buffer значение buffer_
13711 Возвращает *this
```

<a id="sym-1956462"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13714 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseBufferMemoryBindInfo && VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 13714–13718

```
13716 Записывает в buffer значение buffer_
13717 Возвращает std::move( *this )
```

<a id="sym-1956463"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::setBindCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13720 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseBufferMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::setBindCount(uint32_t bindCount_)
```

Границы Ctags · строки 13720–13724

```
13722 Записывает в bindCount значение bindCount_
13723 Возвращает *this
```

<a id="sym-1956464"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::setBindCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13726 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseBufferMemoryBindInfo && VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::setBindCount(uint32_t bindCount_)
```

Границы Ctags · строки 13726–13730

```
13728 Записывает в bindCount значение bindCount_
13729 Возвращает std::move( *this )
```

<a id="sym-1956465"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::setPBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13732 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseBufferMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::setPBinds(const SparseMemoryBind * pBinds_)
```

Границы Ctags · строки 13732–13736

```
13734 Записывает в pBinds значение pBinds_
13735 Возвращает *this
```

<a id="sym-1956466"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::setPBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13738 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseBufferMemoryBindInfo && VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::setPBinds(const SparseMemoryBind * pBinds_)
```

Границы Ctags · строки 13738–13742

```
13740 Записывает в pBinds значение pBinds_
13741 Возвращает std::move( *this )
```

<a id="sym-1956467"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::setBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13745 · function

```
SparseBufferMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::setBinds(ArrayProxyNoTemporaries<const SparseMemoryBind> const & binds_)
```

Границы Ctags · строки 13745–13750

```
13747 Записывает в bindCount значение static_cast<uint32_t>( binds_.size() )
13748 Записывает в pBinds значение binds_.data()
13749 Возвращает *this
```

<a id="sym-1956468"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator VkSparseBufferMemoryBindInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13754 · function

```
VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator VkSparseBufferMemoryBindInfo const&() const
```

Границы Ctags · строки 13754–13757

```
13756 Возвращает *reinterpret_cast<const VkSparseBufferMemoryBindInfo *>( this )
```

<a id="sym-1956469"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator VkSparseBufferMemoryBindInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13759 · function

```
VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator VkSparseBufferMemoryBindInfo&()
```

Границы Ctags · строки 13759–13762

```
13761 Возвращает *reinterpret_cast<VkSparseBufferMemoryBindInfo *>( this )
```

<a id="sym-1956470"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator VkSparseBufferMemoryBindInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13764 · function

```
VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator VkSparseBufferMemoryBindInfo const*() const
```

Границы Ctags · строки 13764–13767

```
13766 Возвращает reinterpret_cast<const VkSparseBufferMemoryBindInfo *>( this )
```

<a id="sym-1956471"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator VkSparseBufferMemoryBindInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13769 · function

```
VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator VkSparseBufferMemoryBindInfo*()
```

Границы Ctags · строки 13769–13772

```
13771 Возвращает reinterpret_cast<VkSparseBufferMemoryBindInfo *>( this )
```

<a id="sym-1956472"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13775 · function

```
std::tuple<Buffer const &,uint32_t const &,const SparseMemoryBind * const &> VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::reflect() const
```

Возвращает результат std::tie с аргументами  buffer, bindCount, pBinds . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13775–13778

```
13777 Возвращает std::tie( buffer, bindCount, pBinds )
```

<a id="sym-1956473"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13782 · prototype

```
auto VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator <=>(SparseBufferMemoryBindInfo const &) const
```

Явное объявление · строки 13782–13782

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956474"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13784 · function

```
bool VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator ==(SparseBufferMemoryBindInfo const & rhs) const
```

AST · строки 13784–13791

```
13786 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
13787   Возвращает this->reflect() == rhs.reflect()
13788   Ветка препроцессора — # else
13789     Возвращает ( buffer == rhs.buffer ) && ( bindCount == rhs.bindCount ) && ( pBinds == rhs.pBinds )
```

<a id="sym-1956475"></a>

## VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13793 · function

```
bool VULKAN_HPP_NAMESPACE::SparseBufferMemoryBindInfo::operator !=(SparseBufferMemoryBindInfo const & rhs) const
```

AST · строки 13793–13796

```
13795 Возвращает !operator==( rhs )
```

<a id="sym-1956476"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::SparseImageOpaqueMemoryBindInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13821 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::SparseImageOpaqueMemoryBindInfo(Image image_={},uint32_t bindCount_={},const SparseMemoryBind * pBinds_={} )
```

AST · строки 13821–13826

```
13822 Инициализирует — : image{ image_ } , bindCount{ bindCount_ } , pBinds{ pBinds_ }
13825 Пустое тело функции.
```

<a id="sym-1956477"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::SparseImageOpaqueMemoryBindInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13828 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::SparseImageOpaqueMemoryBindInfo(SparseImageOpaqueMemoryBindInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956478"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::SparseImageOpaqueMemoryBindInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13830 · function

```
VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::SparseImageOpaqueMemoryBindInfo(VkSparseImageOpaqueMemoryBindInfo const & rhs)
```

AST · строки 13830–13833

```
13831 Инициализирует — : SparseImageOpaqueMemoryBindInfo( *reinterpret_cast<SparseImageOpaqueMemoryBindInfo const *>( &rhs ) )
13832 Пустое тело функции.
```

<a id="sym-1956479"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::SparseImageOpaqueMemoryBindInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13836 · function

```
VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::SparseImageOpaqueMemoryBindInfo(Image image_,ArrayProxyNoTemporaries<const SparseMemoryBind> const & binds_)
```

AST · строки 13836–13839

```
13837 Инициализирует — : image( image_ ), bindCount( static_cast<uint32_t>( binds_.size() ) ), pBinds( binds_.data() )
13838 Пустое тело функции.
```

<a id="sym-1956480"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13842 · prototype

```
SparseImageOpaqueMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator =(SparseImageOpaqueMemoryBindInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956481"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13845 · function

```
SparseImageOpaqueMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator =(VkSparseImageOpaqueMemoryBindInfo const & rhs)
```

Границы Ctags · строки 13845–13849

```
13847 Записывает в *this значение *reinterpret_cast<SparseImageOpaqueMemoryBindInfo const *>( &rhs )
13848 Возвращает *this
```

<a id="sym-1956482"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::setImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13852 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageOpaqueMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::setImage(Image image_)
```

Границы Ctags · строки 13852–13856

```
13854 Записывает в image значение image_
13855 Возвращает *this
```

<a id="sym-1956483"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::setImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13858 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageOpaqueMemoryBindInfo && VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::setImage(Image image_)
```

Границы Ctags · строки 13858–13862

```
13860 Записывает в image значение image_
13861 Возвращает std::move( *this )
```

<a id="sym-1956484"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::setBindCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13864 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageOpaqueMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::setBindCount(uint32_t bindCount_)
```

Границы Ctags · строки 13864–13868

```
13866 Записывает в bindCount значение bindCount_
13867 Возвращает *this
```

<a id="sym-1956485"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::setBindCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13870 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageOpaqueMemoryBindInfo && VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::setBindCount(uint32_t bindCount_)
```

Границы Ctags · строки 13870–13874

```
13872 Записывает в bindCount значение bindCount_
13873 Возвращает std::move( *this )
```

<a id="sym-1956486"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::setPBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13876 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageOpaqueMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::setPBinds(const SparseMemoryBind * pBinds_)
```

Границы Ctags · строки 13876–13880

```
13878 Записывает в pBinds значение pBinds_
13879 Возвращает *this
```

<a id="sym-1956487"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::setPBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13882 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageOpaqueMemoryBindInfo && VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::setPBinds(const SparseMemoryBind * pBinds_)
```

Границы Ctags · строки 13882–13886

```
13884 Записывает в pBinds значение pBinds_
13885 Возвращает std::move( *this )
```

<a id="sym-1956488"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::setBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13889 · function

```
SparseImageOpaqueMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::setBinds(ArrayProxyNoTemporaries<const SparseMemoryBind> const & binds_)
```

Границы Ctags · строки 13889–13894

```
13891 Записывает в bindCount значение static_cast<uint32_t>( binds_.size() )
13892 Записывает в pBinds значение binds_.data()
13893 Возвращает *this
```

<a id="sym-1956489"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator VkSparseImageOpaqueMemoryBindInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13898 · function

```
VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator VkSparseImageOpaqueMemoryBindInfo const&() const
```

Границы Ctags · строки 13898–13901

```
13900 Возвращает *reinterpret_cast<const VkSparseImageOpaqueMemoryBindInfo *>( this )
```

<a id="sym-1956490"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator VkSparseImageOpaqueMemoryBindInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13903 · function

```
VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator VkSparseImageOpaqueMemoryBindInfo&()
```

Границы Ctags · строки 13903–13906

```
13905 Возвращает *reinterpret_cast<VkSparseImageOpaqueMemoryBindInfo *>( this )
```

<a id="sym-1956491"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator VkSparseImageOpaqueMemoryBindInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13908 · function

```
VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator VkSparseImageOpaqueMemoryBindInfo const*() const
```

Границы Ctags · строки 13908–13911

```
13910 Возвращает reinterpret_cast<const VkSparseImageOpaqueMemoryBindInfo *>( this )
```

<a id="sym-1956492"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator VkSparseImageOpaqueMemoryBindInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13913 · function

```
VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator VkSparseImageOpaqueMemoryBindInfo*()
```

Границы Ctags · строки 13913–13916

```
13915 Возвращает reinterpret_cast<VkSparseImageOpaqueMemoryBindInfo *>( this )
```

<a id="sym-1956493"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13919 · function

```
std::tuple<Image const &,uint32_t const &,const SparseMemoryBind * const &> VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::reflect() const
```

Возвращает результат std::tie с аргументами  image, bindCount, pBinds . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13919–13922

```
13921 Возвращает std::tie( image, bindCount, pBinds )
```

<a id="sym-1956494"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13926 · prototype

```
auto VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator <=>(SparseImageOpaqueMemoryBindInfo const &) const
```

Явное объявление · строки 13926–13926

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956495"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13928 · function

```
bool VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator ==(SparseImageOpaqueMemoryBindInfo const & rhs) const
```

AST · строки 13928–13935

```
13930 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
13931   Возвращает this->reflect() == rhs.reflect()
13932   Ветка препроцессора — # else
13933     Возвращает ( image == rhs.image ) && ( bindCount == rhs.bindCount ) && ( pBinds == rhs.pBinds )
```

<a id="sym-1956496"></a>

## VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13937 · function

```
bool VULKAN_HPP_NAMESPACE::SparseImageOpaqueMemoryBindInfo::operator !=(SparseImageOpaqueMemoryBindInfo const & rhs) const
```

AST · строки 13937–13940

```
13939 Возвращает !operator==( rhs )
```

<a id="sym-1956497"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::ImageSubresource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13963 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImageSubresource::ImageSubresource(ImageAspectFlags aspectMask_={},uint32_t mipLevel_={},uint32_t arrayLayer_={} )
```

Границы Ctags · строки 13963–13968

```
13967 Пустое тело функции.
```

<a id="sym-1956498"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::ImageSubresource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13970 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImageSubresource::ImageSubresource(ImageSubresource const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956499"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::ImageSubresource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13972 · function

```
VULKAN_HPP_NAMESPACE::ImageSubresource::ImageSubresource(VkImageSubresource const & rhs)
```

AST · строки 13972–13972

```
13972 Инициализирует — : ImageSubresource( *reinterpret_cast<ImageSubresource const *>( &rhs ) )
13972 Пустое тело функции.
```

<a id="sym-1956500"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13974 · prototype

```
ImageSubresource & VULKAN_HPP_NAMESPACE::ImageSubresource::operator =(ImageSubresource const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956501"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13977 · function

```
ImageSubresource & VULKAN_HPP_NAMESPACE::ImageSubresource::operator =(VkImageSubresource const & rhs)
```

Границы Ctags · строки 13977–13981

```
13979 Записывает в *this значение *reinterpret_cast<ImageSubresource const *>( &rhs )
13980 Возвращает *this
```

<a id="sym-1956502"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::setAspectMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13984 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresource & VULKAN_HPP_NAMESPACE::ImageSubresource::setAspectMask(ImageAspectFlags aspectMask_)
```

Границы Ctags · строки 13984–13988

```
13986 Записывает в aspectMask значение aspectMask_
13987 Возвращает *this
```

<a id="sym-1956503"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::setAspectMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13990 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresource && VULKAN_HPP_NAMESPACE::ImageSubresource::setAspectMask(ImageAspectFlags aspectMask_)
```

Границы Ctags · строки 13990–13994

```
13992 Записывает в aspectMask значение aspectMask_
13993 Возвращает std::move( *this )
```

<a id="sym-1956504"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::setMipLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 13996 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresource & VULKAN_HPP_NAMESPACE::ImageSubresource::setMipLevel(uint32_t mipLevel_)
```

Границы Ctags · строки 13996–14000

```
13998 Записывает в mipLevel значение mipLevel_
13999 Возвращает *this
```

<a id="sym-1956505"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::setMipLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14002 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresource && VULKAN_HPP_NAMESPACE::ImageSubresource::setMipLevel(uint32_t mipLevel_)
```

Границы Ctags · строки 14002–14006

```
14004 Записывает в mipLevel значение mipLevel_
14005 Возвращает std::move( *this )
```

<a id="sym-1956506"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::setArrayLayer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14008 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresource & VULKAN_HPP_NAMESPACE::ImageSubresource::setArrayLayer(uint32_t arrayLayer_)
```

Границы Ctags · строки 14008–14012

```
14010 Записывает в arrayLayer значение arrayLayer_
14011 Возвращает *this
```

<a id="sym-1956507"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::setArrayLayer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14014 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresource && VULKAN_HPP_NAMESPACE::ImageSubresource::setArrayLayer(uint32_t arrayLayer_)
```

Границы Ctags · строки 14014–14018

```
14016 Записывает в arrayLayer значение arrayLayer_
14017 Возвращает std::move( *this )
```

<a id="sym-1956508"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::operator VkImageSubresource const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14021 · function

```
VULKAN_HPP_NAMESPACE::ImageSubresource::operator VkImageSubresource const&() const
```

Границы Ctags · строки 14021–14024

```
14023 Возвращает *reinterpret_cast<const VkImageSubresource *>( this )
```

<a id="sym-1956509"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::operator VkImageSubresource&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14026 · function

```
VULKAN_HPP_NAMESPACE::ImageSubresource::operator VkImageSubresource&()
```

Границы Ctags · строки 14026–14029

```
14028 Возвращает *reinterpret_cast<VkImageSubresource *>( this )
```

<a id="sym-1956510"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::operator VkImageSubresource const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14031 · function

```
VULKAN_HPP_NAMESPACE::ImageSubresource::operator VkImageSubresource const*() const
```

Границы Ctags · строки 14031–14034

```
14033 Возвращает reinterpret_cast<const VkImageSubresource *>( this )
```

<a id="sym-1956511"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::operator VkImageSubresource*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14036 · function

```
VULKAN_HPP_NAMESPACE::ImageSubresource::operator VkImageSubresource*()
```

Границы Ctags · строки 14036–14039

```
14038 Возвращает reinterpret_cast<VkImageSubresource *>( this )
```

<a id="sym-1956512"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14042 · function

```
std::tuple<ImageAspectFlags const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::ImageSubresource::reflect() const
```

Возвращает результат std::tie с аргументами  aspectMask, mipLevel, arrayLayer . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14042–14045

```
14044 Возвращает std::tie( aspectMask, mipLevel, arrayLayer )
```

<a id="sym-1956513"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14049 · prototype

```
auto VULKAN_HPP_NAMESPACE::ImageSubresource::operator <=>(ImageSubresource const &) const
```

Явное объявление · строки 14049–14049

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956514"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14051 · function

```
bool VULKAN_HPP_NAMESPACE::ImageSubresource::operator ==(ImageSubresource const & rhs) const
```

AST · строки 14051–14058

```
14053 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
14054   Возвращает this->reflect() == rhs.reflect()
14055   Ветка препроцессора — # else
14056     Возвращает ( aspectMask == rhs.aspectMask ) && ( mipLevel == rhs.mipLevel ) && ( arrayLayer == rhs.arrayLayer )
```

<a id="sym-1956515"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresource::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14060 · function

```
bool VULKAN_HPP_NAMESPACE::ImageSubresource::operator !=(ImageSubresource const & rhs) const
```

AST · строки 14060–14063

```
14062 Возвращает !operator==( rhs )
```

<a id="sym-1956516"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::Offset3D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14086 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Offset3D::Offset3D(int32_t x_={},int32_t y_={},int32_t z_={} )
```

Границы Ctags · строки 14086–14091

```
14090 Пустое тело функции.
```

<a id="sym-1956517"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::Offset3D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14093 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Offset3D::Offset3D(Offset3D const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956518"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::Offset3D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14095 · function

```
VULKAN_HPP_NAMESPACE::Offset3D::Offset3D(VkOffset3D const & rhs)
```

AST · строки 14095–14095

```
14095 Инициализирует — : Offset3D( *reinterpret_cast<Offset3D const *>( &rhs ) )
14095 Пустое тело функции.
```

<a id="sym-1956519"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::Offset3D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14097 · function

```
VULKAN_HPP_NAMESPACE::Offset3D::Offset3D(Offset2D const & offset2D,int32_t z_={} )
```

AST · строки 14097–14097

```
14097 Инициализирует — : x( offset2D.x ), y( offset2D.y ), z( z_ )
14097 Пустое тело функции.
```

<a id="sym-1956520"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14099 · prototype

```
Offset3D & VULKAN_HPP_NAMESPACE::Offset3D::operator =(Offset3D const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956521"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14102 · function

```
Offset3D & VULKAN_HPP_NAMESPACE::Offset3D::operator =(VkOffset3D const & rhs)
```

Границы Ctags · строки 14102–14106

```
14104 Записывает в *this значение *reinterpret_cast<Offset3D const *>( &rhs )
14105 Возвращает *this
```

<a id="sym-1956522"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::setX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14109 · function

```
VULKAN_HPP_CONSTEXPR_14 Offset3D & VULKAN_HPP_NAMESPACE::Offset3D::setX(int32_t x_)
```

Границы Ctags · строки 14109–14113

```
14111 Записывает в x значение x_
14112 Возвращает *this
```

<a id="sym-1956523"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::setX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14115 · function

```
VULKAN_HPP_CONSTEXPR_14 Offset3D && VULKAN_HPP_NAMESPACE::Offset3D::setX(int32_t x_)
```

Границы Ctags · строки 14115–14119

```
14117 Записывает в x значение x_
14118 Возвращает std::move( *this )
```

<a id="sym-1956524"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::setY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14121 · function

```
VULKAN_HPP_CONSTEXPR_14 Offset3D & VULKAN_HPP_NAMESPACE::Offset3D::setY(int32_t y_)
```

Границы Ctags · строки 14121–14125

```
14123 Записывает в y значение y_
14124 Возвращает *this
```

<a id="sym-1956525"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::setY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14127 · function

```
VULKAN_HPP_CONSTEXPR_14 Offset3D && VULKAN_HPP_NAMESPACE::Offset3D::setY(int32_t y_)
```

Границы Ctags · строки 14127–14131

```
14129 Записывает в y значение y_
14130 Возвращает std::move( *this )
```

<a id="sym-1956526"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::setZ

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14133 · function

```
VULKAN_HPP_CONSTEXPR_14 Offset3D & VULKAN_HPP_NAMESPACE::Offset3D::setZ(int32_t z_)
```

Границы Ctags · строки 14133–14137

```
14135 Записывает в z значение z_
14136 Возвращает *this
```

<a id="sym-1956527"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::setZ

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14139 · function

```
VULKAN_HPP_CONSTEXPR_14 Offset3D && VULKAN_HPP_NAMESPACE::Offset3D::setZ(int32_t z_)
```

Границы Ctags · строки 14139–14143

```
14141 Записывает в z значение z_
14142 Возвращает std::move( *this )
```

<a id="sym-1956528"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::operator VkOffset3D const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14146 · function

```
VULKAN_HPP_NAMESPACE::Offset3D::operator VkOffset3D const&() const
```

Границы Ctags · строки 14146–14149

```
14148 Возвращает *reinterpret_cast<const VkOffset3D *>( this )
```

<a id="sym-1956529"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::operator VkOffset3D&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14151 · function

```
VULKAN_HPP_NAMESPACE::Offset3D::operator VkOffset3D&()
```

Границы Ctags · строки 14151–14154

```
14153 Возвращает *reinterpret_cast<VkOffset3D *>( this )
```

<a id="sym-1956530"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::operator VkOffset3D const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14156 · function

```
VULKAN_HPP_NAMESPACE::Offset3D::operator VkOffset3D const*() const
```

Границы Ctags · строки 14156–14159

```
14158 Возвращает reinterpret_cast<const VkOffset3D *>( this )
```

<a id="sym-1956531"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::operator VkOffset3D*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14161 · function

```
VULKAN_HPP_NAMESPACE::Offset3D::operator VkOffset3D*()
```

Границы Ctags · строки 14161–14164

```
14163 Возвращает reinterpret_cast<VkOffset3D *>( this )
```

<a id="sym-1956532"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14167 · function

```
std::tuple<int32_t const &,int32_t const &,int32_t const &> VULKAN_HPP_NAMESPACE::Offset3D::reflect() const
```

Возвращает результат std::tie с аргументами  x, y, z . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14167–14170

```
14169 Возвращает std::tie( x, y, z )
```

<a id="sym-1956533"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14174 · prototype

```
auto VULKAN_HPP_NAMESPACE::Offset3D::operator <=>(Offset3D const &) const
```

Явное объявление · строки 14174–14174

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956534"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14176 · function

```
bool VULKAN_HPP_NAMESPACE::Offset3D::operator ==(Offset3D const & rhs) const
```

AST · строки 14176–14183

```
14178 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
14179   Возвращает this->reflect() == rhs.reflect()
14180   Ветка препроцессора — # else
14181     Возвращает ( x == rhs.x ) && ( y == rhs.y ) && ( z == rhs.z )
```

<a id="sym-1956535"></a>

## VULKAN_HPP_NAMESPACE::Offset3D::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14185 · function

```
bool VULKAN_HPP_NAMESPACE::Offset3D::operator !=(Offset3D const & rhs) const
```

AST · строки 14185–14188

```
14187 Возвращает !operator==( rhs )
```

<a id="sym-1956536"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::Extent3D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14211 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Extent3D::Extent3D(uint32_t width_={},uint32_t height_={},uint32_t depth_={} )
```

Границы Ctags · строки 14211–14216

```
14215 Пустое тело функции.
```

<a id="sym-1956537"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::Extent3D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14218 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::Extent3D::Extent3D(Extent3D const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956538"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::Extent3D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14220 · function

```
VULKAN_HPP_NAMESPACE::Extent3D::Extent3D(VkExtent3D const & rhs)
```

AST · строки 14220–14220

```
14220 Инициализирует — : Extent3D( *reinterpret_cast<Extent3D const *>( &rhs ) )
14220 Пустое тело функции.
```

<a id="sym-1956539"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::Extent3D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14222 · function

```
VULKAN_HPP_NAMESPACE::Extent3D::Extent3D(Extent2D const & extent2D,uint32_t depth_={} )
```

AST · строки 14222–14222

```
14222 Инициализирует — : width( extent2D.width ), height( extent2D.height ), depth( depth_ )
14222 Пустое тело функции.
```

<a id="sym-1956540"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14224 · prototype

```
Extent3D & VULKAN_HPP_NAMESPACE::Extent3D::operator =(Extent3D const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956541"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14227 · function

```
Extent3D & VULKAN_HPP_NAMESPACE::Extent3D::operator =(VkExtent3D const & rhs)
```

Границы Ctags · строки 14227–14231

```
14229 Записывает в *this значение *reinterpret_cast<Extent3D const *>( &rhs )
14230 Возвращает *this
```

<a id="sym-1956542"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::setWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14234 · function

```
VULKAN_HPP_CONSTEXPR_14 Extent3D & VULKAN_HPP_NAMESPACE::Extent3D::setWidth(uint32_t width_)
```

Границы Ctags · строки 14234–14238

```
14236 Записывает в width значение width_
14237 Возвращает *this
```

<a id="sym-1956543"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::setWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14240 · function

```
VULKAN_HPP_CONSTEXPR_14 Extent3D && VULKAN_HPP_NAMESPACE::Extent3D::setWidth(uint32_t width_)
```

Границы Ctags · строки 14240–14244

```
14242 Записывает в width значение width_
14243 Возвращает std::move( *this )
```

<a id="sym-1956544"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::setHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14246 · function

```
VULKAN_HPP_CONSTEXPR_14 Extent3D & VULKAN_HPP_NAMESPACE::Extent3D::setHeight(uint32_t height_)
```

Границы Ctags · строки 14246–14250

```
14248 Записывает в height значение height_
14249 Возвращает *this
```

<a id="sym-1956545"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::setHeight

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14252 · function

```
VULKAN_HPP_CONSTEXPR_14 Extent3D && VULKAN_HPP_NAMESPACE::Extent3D::setHeight(uint32_t height_)
```

Границы Ctags · строки 14252–14256

```
14254 Записывает в height значение height_
14255 Возвращает std::move( *this )
```

<a id="sym-1956546"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::setDepth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14258 · function

```
VULKAN_HPP_CONSTEXPR_14 Extent3D & VULKAN_HPP_NAMESPACE::Extent3D::setDepth(uint32_t depth_)
```

Границы Ctags · строки 14258–14262

```
14260 Записывает в depth значение depth_
14261 Возвращает *this
```

<a id="sym-1956547"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::setDepth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14264 · function

```
VULKAN_HPP_CONSTEXPR_14 Extent3D && VULKAN_HPP_NAMESPACE::Extent3D::setDepth(uint32_t depth_)
```

Границы Ctags · строки 14264–14268

```
14266 Записывает в depth значение depth_
14267 Возвращает std::move( *this )
```

<a id="sym-1956548"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::operator VkExtent3D const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14271 · function

```
VULKAN_HPP_NAMESPACE::Extent3D::operator VkExtent3D const&() const
```

Границы Ctags · строки 14271–14274

```
14273 Возвращает *reinterpret_cast<const VkExtent3D *>( this )
```

<a id="sym-1956549"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::operator VkExtent3D&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14276 · function

```
VULKAN_HPP_NAMESPACE::Extent3D::operator VkExtent3D&()
```

Границы Ctags · строки 14276–14279

```
14278 Возвращает *reinterpret_cast<VkExtent3D *>( this )
```

<a id="sym-1956550"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::operator VkExtent3D const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14281 · function

```
VULKAN_HPP_NAMESPACE::Extent3D::operator VkExtent3D const*() const
```

Границы Ctags · строки 14281–14284

```
14283 Возвращает reinterpret_cast<const VkExtent3D *>( this )
```

<a id="sym-1956551"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::operator VkExtent3D*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14286 · function

```
VULKAN_HPP_NAMESPACE::Extent3D::operator VkExtent3D*()
```

Границы Ctags · строки 14286–14289

```
14288 Возвращает reinterpret_cast<VkExtent3D *>( this )
```

<a id="sym-1956552"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14292 · function

```
std::tuple<uint32_t const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::Extent3D::reflect() const
```

Возвращает результат std::tie с аргументами  width, height, depth . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14292–14295

```
14294 Возвращает std::tie( width, height, depth )
```

<a id="sym-1956553"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14299 · prototype

```
auto VULKAN_HPP_NAMESPACE::Extent3D::operator <=>(Extent3D const &) const
```

Явное объявление · строки 14299–14299

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956554"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14301 · function

```
bool VULKAN_HPP_NAMESPACE::Extent3D::operator ==(Extent3D const & rhs) const
```

AST · строки 14301–14308

```
14303 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
14304   Возвращает this->reflect() == rhs.reflect()
14305   Ветка препроцессора — # else
14306     Возвращает ( width == rhs.width ) && ( height == rhs.height ) && ( depth == rhs.depth )
```

<a id="sym-1956555"></a>

## VULKAN_HPP_NAMESPACE::Extent3D::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14310 · function

```
bool VULKAN_HPP_NAMESPACE::Extent3D::operator !=(Extent3D const & rhs) const
```

AST · строки 14310–14313

```
14312 Возвращает !operator==( rhs )
```

<a id="sym-1956556"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::SparseImageMemoryBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14336 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::SparseImageMemoryBind(ImageSubresource subresource_={},Offset3D offset_={},Extent3D extent_={},DeviceMemory memory_={},DeviceSize memoryOffset_={},SparseMemoryBindFlags flags_={} )
```

Границы Ctags · строки 14336–14349

```
14348 Пустое тело функции.
```

<a id="sym-1956557"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::SparseImageMemoryBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14351 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::SparseImageMemoryBind(SparseImageMemoryBind const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956558"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::SparseImageMemoryBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14353 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::SparseImageMemoryBind(VkSparseImageMemoryBind const & rhs)
```

AST · строки 14353–14356

```
14354 Инициализирует — : SparseImageMemoryBind( *reinterpret_cast<SparseImageMemoryBind const *>( &rhs ) )
14355 Пустое тело функции.
```

<a id="sym-1956559"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14358 · prototype

```
SparseImageMemoryBind & VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator =(SparseImageMemoryBind const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956560"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14361 · function

```
SparseImageMemoryBind & VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator =(VkSparseImageMemoryBind const & rhs)
```

Границы Ctags · строки 14361–14365

```
14363 Записывает в *this значение *reinterpret_cast<SparseImageMemoryBind const *>( &rhs )
14364 Возвращает *this
```

<a id="sym-1956561"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setSubresource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14368 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBind & VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setSubresource(ImageSubresource const & subresource_)
```

Границы Ctags · строки 14368–14372

```
14370 Записывает в subresource значение subresource_
14371 Возвращает *this
```

<a id="sym-1956562"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setSubresource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14374 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBind && VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setSubresource(ImageSubresource const & subresource_)
```

Границы Ctags · строки 14374–14378

```
14376 Записывает в subresource значение subresource_
14377 Возвращает std::move( *this )
```

<a id="sym-1956563"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14380 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBind & VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setOffset(Offset3D const & offset_)
```

Границы Ctags · строки 14380–14384

```
14382 Записывает в offset значение offset_
14383 Возвращает *this
```

<a id="sym-1956564"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14386 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBind && VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setOffset(Offset3D const & offset_)
```

Границы Ctags · строки 14386–14390

```
14388 Записывает в offset значение offset_
14389 Возвращает std::move( *this )
```

<a id="sym-1956565"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14392 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBind & VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setExtent(Extent3D const & extent_)
```

Границы Ctags · строки 14392–14396

```
14394 Записывает в extent значение extent_
14395 Возвращает *this
```

<a id="sym-1956566"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14398 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBind && VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setExtent(Extent3D const & extent_)
```

Границы Ctags · строки 14398–14402

```
14400 Записывает в extent значение extent_
14401 Возвращает std::move( *this )
```

<a id="sym-1956567"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14404 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBind & VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 14404–14408

```
14406 Записывает в memory значение memory_
14407 Возвращает *this
```

<a id="sym-1956568"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14410 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBind && VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 14410–14414

```
14412 Записывает в memory значение memory_
14413 Возвращает std::move( *this )
```

<a id="sym-1956569"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setMemoryOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14416 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBind & VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setMemoryOffset(DeviceSize memoryOffset_)
```

Границы Ctags · строки 14416–14420

```
14418 Записывает в memoryOffset значение memoryOffset_
14419 Возвращает *this
```

<a id="sym-1956570"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setMemoryOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14422 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBind && VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setMemoryOffset(DeviceSize memoryOffset_)
```

Границы Ctags · строки 14422–14426

```
14424 Записывает в memoryOffset значение memoryOffset_
14425 Возвращает std::move( *this )
```

<a id="sym-1956571"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14428 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBind & VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setFlags(SparseMemoryBindFlags flags_)
```

Границы Ctags · строки 14428–14432

```
14430 Записывает в flags значение flags_
14431 Возвращает *this
```

<a id="sym-1956572"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14434 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBind && VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::setFlags(SparseMemoryBindFlags flags_)
```

Границы Ctags · строки 14434–14438

```
14436 Записывает в flags значение flags_
14437 Возвращает std::move( *this )
```

<a id="sym-1956573"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator VkSparseImageMemoryBind const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14441 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator VkSparseImageMemoryBind const&() const
```

Границы Ctags · строки 14441–14444

```
14443 Возвращает *reinterpret_cast<const VkSparseImageMemoryBind *>( this )
```

<a id="sym-1956574"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator VkSparseImageMemoryBind&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14446 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator VkSparseImageMemoryBind&()
```

Границы Ctags · строки 14446–14449

```
14448 Возвращает *reinterpret_cast<VkSparseImageMemoryBind *>( this )
```

<a id="sym-1956575"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator VkSparseImageMemoryBind const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14451 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator VkSparseImageMemoryBind const*() const
```

Границы Ctags · строки 14451–14454

```
14453 Возвращает reinterpret_cast<const VkSparseImageMemoryBind *>( this )
```

<a id="sym-1956576"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator VkSparseImageMemoryBind*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14456 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator VkSparseImageMemoryBind*()
```

Границы Ctags · строки 14456–14459

```
14458 Возвращает reinterpret_cast<VkSparseImageMemoryBind *>( this )
```

<a id="sym-1956577"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14463 · function

```
std::tuple<ImageSubresource const &,Offset3D const &,Extent3D const &,DeviceMemory const &,DeviceSize const &,SparseMemoryBindFlags const &> VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::reflect() const
```

Возвращает результат std::tie с аргументами  subresource, offset, extent, memory, memoryOffset, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14463–14466

```
14465 Возвращает std::tie( subresource, offset, extent, memory, memoryOffset, flags )
```

<a id="sym-1956578"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14470 · prototype

```
auto VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator <=>(SparseImageMemoryBind const &) const
```

Явное объявление · строки 14470–14470

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956579"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14472 · function

```
bool VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator ==(SparseImageMemoryBind const & rhs) const
```

AST · строки 14472–14480

```
14474 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
14475   Возвращает this->reflect() == rhs.reflect()
14476   Ветка препроцессора — # else
14477     Возвращает ( subresource == rhs.subresource ) && ( offset == rhs.offset ) && ( extent == rhs.extent ) && ( memory == rhs.memory ) && ( memoryOffset == rhs.memoryOffset ) && ( flags == rhs.flags )
```

<a id="sym-1956580"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14482 · function

```
bool VULKAN_HPP_NAMESPACE::SparseImageMemoryBind::operator !=(SparseImageMemoryBind const & rhs) const
```

AST · строки 14482–14485

```
14484 Возвращает !operator==( rhs )
```

<a id="sym-1956581"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::SparseImageMemoryBindInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14512 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::SparseImageMemoryBindInfo(Image image_={},uint32_t bindCount_={},const SparseImageMemoryBind * pBinds_={} )
```

AST · строки 14512–14517

```
14513 Инициализирует — : image{ image_ } , bindCount{ bindCount_ } , pBinds{ pBinds_ }
14516 Пустое тело функции.
```

<a id="sym-1956582"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::SparseImageMemoryBindInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14519 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::SparseImageMemoryBindInfo(SparseImageMemoryBindInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956583"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::SparseImageMemoryBindInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14521 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::SparseImageMemoryBindInfo(VkSparseImageMemoryBindInfo const & rhs)
```

AST · строки 14521–14524

```
14522 Инициализирует — : SparseImageMemoryBindInfo( *reinterpret_cast<SparseImageMemoryBindInfo const *>( &rhs ) )
14523 Пустое тело функции.
```

<a id="sym-1956584"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::SparseImageMemoryBindInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14527 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::SparseImageMemoryBindInfo(Image image_,ArrayProxyNoTemporaries<const SparseImageMemoryBind> const & binds_)
```

AST · строки 14527–14530

```
14528 Инициализирует — : image( image_ ), bindCount( static_cast<uint32_t>( binds_.size() ) ), pBinds( binds_.data() )
14529 Пустое тело функции.
```

<a id="sym-1956585"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14533 · prototype

```
SparseImageMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator =(SparseImageMemoryBindInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956586"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14536 · function

```
SparseImageMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator =(VkSparseImageMemoryBindInfo const & rhs)
```

Границы Ctags · строки 14536–14540

```
14538 Записывает в *this значение *reinterpret_cast<SparseImageMemoryBindInfo const *>( &rhs )
14539 Возвращает *this
```

<a id="sym-1956587"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::setImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14543 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::setImage(Image image_)
```

Границы Ctags · строки 14543–14547

```
14545 Записывает в image значение image_
14546 Возвращает *this
```

<a id="sym-1956588"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::setImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14549 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBindInfo && VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::setImage(Image image_)
```

Границы Ctags · строки 14549–14553

```
14551 Записывает в image значение image_
14552 Возвращает std::move( *this )
```

<a id="sym-1956589"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::setBindCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14555 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::setBindCount(uint32_t bindCount_)
```

Границы Ctags · строки 14555–14559

```
14557 Записывает в bindCount значение bindCount_
14558 Возвращает *this
```

<a id="sym-1956590"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::setBindCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14561 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBindInfo && VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::setBindCount(uint32_t bindCount_)
```

Границы Ctags · строки 14561–14565

```
14563 Записывает в bindCount значение bindCount_
14564 Возвращает std::move( *this )
```

<a id="sym-1956591"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::setPBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14567 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::setPBinds(const SparseImageMemoryBind * pBinds_)
```

Границы Ctags · строки 14567–14571

```
14569 Записывает в pBinds значение pBinds_
14570 Возвращает *this
```

<a id="sym-1956592"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::setPBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14573 · function

```
VULKAN_HPP_CONSTEXPR_14 SparseImageMemoryBindInfo && VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::setPBinds(const SparseImageMemoryBind * pBinds_)
```

Границы Ctags · строки 14573–14577

```
14575 Записывает в pBinds значение pBinds_
14576 Возвращает std::move( *this )
```

<a id="sym-1956593"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::setBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14580 · function

```
SparseImageMemoryBindInfo & VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::setBinds(ArrayProxyNoTemporaries<const SparseImageMemoryBind> const & binds_)
```

Границы Ctags · строки 14580–14585

```
14582 Записывает в bindCount значение static_cast<uint32_t>( binds_.size() )
14583 Записывает в pBinds значение binds_.data()
14584 Возвращает *this
```

<a id="sym-1956594"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator VkSparseImageMemoryBindInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14589 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator VkSparseImageMemoryBindInfo const&() const
```

Границы Ctags · строки 14589–14592

```
14591 Возвращает *reinterpret_cast<const VkSparseImageMemoryBindInfo *>( this )
```

<a id="sym-1956595"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator VkSparseImageMemoryBindInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14594 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator VkSparseImageMemoryBindInfo&()
```

Границы Ctags · строки 14594–14597

```
14596 Возвращает *reinterpret_cast<VkSparseImageMemoryBindInfo *>( this )
```

<a id="sym-1956596"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator VkSparseImageMemoryBindInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14599 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator VkSparseImageMemoryBindInfo const*() const
```

Границы Ctags · строки 14599–14602

```
14601 Возвращает reinterpret_cast<const VkSparseImageMemoryBindInfo *>( this )
```

<a id="sym-1956597"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator VkSparseImageMemoryBindInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14604 · function

```
VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator VkSparseImageMemoryBindInfo*()
```

Границы Ctags · строки 14604–14607

```
14606 Возвращает reinterpret_cast<VkSparseImageMemoryBindInfo *>( this )
```

<a id="sym-1956598"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14610 · function

```
std::tuple<Image const &,uint32_t const &,const SparseImageMemoryBind * const &> VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::reflect() const
```

Возвращает результат std::tie с аргументами  image, bindCount, pBinds . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14610–14613

```
14612 Возвращает std::tie( image, bindCount, pBinds )
```

<a id="sym-1956599"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14617 · prototype

```
auto VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator <=>(SparseImageMemoryBindInfo const &) const
```

Явное объявление · строки 14617–14617

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956600"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14619 · function

```
bool VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator ==(SparseImageMemoryBindInfo const & rhs) const
```

AST · строки 14619–14626

```
14621 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
14622   Возвращает this->reflect() == rhs.reflect()
14623   Ветка препроцессора — # else
14624     Возвращает ( image == rhs.image ) && ( bindCount == rhs.bindCount ) && ( pBinds == rhs.pBinds )
```

<a id="sym-1956601"></a>

## VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14628 · function

```
bool VULKAN_HPP_NAMESPACE::SparseImageMemoryBindInfo::operator !=(SparseImageMemoryBindInfo const & rhs) const
```

AST · строки 14628–14631

```
14630 Возвращает !operator==( rhs )
```

<a id="sym-1956602"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::BindSparseInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14657 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindSparseInfo::BindSparseInfo(uint32_t waitSemaphoreCount_={},const Semaphore * pWaitSemaphores_={},uint32_t bufferBindCount_={},const SparseBufferMemoryBindInfo * pBufferBinds_={},uint32_t imageOpaqueBindCount_={},const SparseImageOpaqueMemoryBindInfo * pImageOpaqueBinds_={},uint32_t imageBindCount_={},const SparseImageMemoryBindInfo * pImageBinds_={},uint32_t signalSemaphoreCount_={},const Semaphore * pSignalSemaphores_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 14657–14680

```
14679 Пустое тело функции.
```

<a id="sym-1956603"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::BindSparseInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14682 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindSparseInfo::BindSparseInfo(BindSparseInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956604"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::BindSparseInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14684 · function

```
VULKAN_HPP_NAMESPACE::BindSparseInfo::BindSparseInfo(VkBindSparseInfo const & rhs)
```

AST · строки 14684–14684

```
14684 Инициализирует — : BindSparseInfo( *reinterpret_cast<BindSparseInfo const *>( &rhs ) )
14684 Пустое тело функции.
```

<a id="sym-1956605"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::BindSparseInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14687 · function

```
VULKAN_HPP_NAMESPACE::BindSparseInfo::BindSparseInfo(ArrayProxyNoTemporaries<const Semaphore> const & waitSemaphores_,ArrayProxyNoTemporaries<const SparseBufferMemoryBindInfo> const & bufferBinds_={},ArrayProxyNoTemporaries<const SparseImageOpaqueMemoryBindInfo> const & imageOpaqueBinds_={},ArrayProxyNoTemporaries<const SparseImageMemoryBindInfo> const & imageBinds_={},ArrayProxyNoTemporaries<const Semaphore> const & signalSemaphores_={},const void * pNext_=nullptr)
```

AST · строки 14687–14705

```
14693 Инициализирует — : pNext( pNext_ ) , waitSemaphoreCount( static_cast<uint32_t>( waitSemaphores_.size() ) ) , pWaitSemaphores( waitSemaphores_.data() ) , bufferBindCount( static_cast<uint32_t>( bufferBinds_.size() ) ) , pBufferBinds( bufferBinds_.data() ) , imageOpaqueBindCount( static_cast<uint32_t>( imageOpaqueBinds_.size() ) ) , pImageOpaqueBinds( imageOpaqueBinds_.data() ) , imageBindCount( static_cast<uint32_t>( imageBinds_.size() ) ) , pImageBinds( imageBinds_.data() ) , signalSemaphoreCount( static_cast<uint32_t>( signalSemaphores_.size() ) ) , pSignalSemaphores( signalSemaphores_.data() )
14704 Пустое тело функции.
```

<a id="sym-1956606"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14708 · prototype

```
BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::operator =(BindSparseInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956607"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14711 · function

```
BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::operator =(VkBindSparseInfo const & rhs)
```

Границы Ctags · строки 14711–14715

```
14713 Записывает в *this значение *reinterpret_cast<BindSparseInfo const *>( &rhs )
14714 Возвращает *this
```

<a id="sym-1956608"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14718 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 14718–14722

```
14720 Записывает в pNext значение pNext_
14721 Возвращает *this
```

<a id="sym-1956609"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14724 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo && VULKAN_HPP_NAMESPACE::BindSparseInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 14724–14728

```
14726 Записывает в pNext значение pNext_
14727 Возвращает std::move( *this )
```

<a id="sym-1956610"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setWaitSemaphoreCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14730 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::setWaitSemaphoreCount(uint32_t waitSemaphoreCount_)
```

Границы Ctags · строки 14730–14734

```
14732 Записывает в waitSemaphoreCount значение waitSemaphoreCount_
14733 Возвращает *this
```

<a id="sym-1956611"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setWaitSemaphoreCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14736 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo && VULKAN_HPP_NAMESPACE::BindSparseInfo::setWaitSemaphoreCount(uint32_t waitSemaphoreCount_)
```

Границы Ctags · строки 14736–14740

```
14738 Записывает в waitSemaphoreCount значение waitSemaphoreCount_
14739 Возвращает std::move( *this )
```

<a id="sym-1956612"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setPWaitSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14742 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::setPWaitSemaphores(const Semaphore * pWaitSemaphores_)
```

Границы Ctags · строки 14742–14746

```
14744 Записывает в pWaitSemaphores значение pWaitSemaphores_
14745 Возвращает *this
```

<a id="sym-1956613"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setPWaitSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14748 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo && VULKAN_HPP_NAMESPACE::BindSparseInfo::setPWaitSemaphores(const Semaphore * pWaitSemaphores_)
```

Границы Ctags · строки 14748–14752

```
14750 Записывает в pWaitSemaphores значение pWaitSemaphores_
14751 Возвращает std::move( *this )
```

<a id="sym-1956614"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setWaitSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14755 · function

```
BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::setWaitSemaphores(ArrayProxyNoTemporaries<const Semaphore> const & waitSemaphores_)
```

Границы Ctags · строки 14755–14760

```
14757 Записывает в waitSemaphoreCount значение static_cast<uint32_t>( waitSemaphores_.size() )
14758 Записывает в pWaitSemaphores значение waitSemaphores_.data()
14759 Возвращает *this
```

<a id="sym-1956615"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setBufferBindCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14763 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::setBufferBindCount(uint32_t bufferBindCount_)
```

Границы Ctags · строки 14763–14767

```
14765 Записывает в bufferBindCount значение bufferBindCount_
14766 Возвращает *this
```

<a id="sym-1956616"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setBufferBindCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14769 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo && VULKAN_HPP_NAMESPACE::BindSparseInfo::setBufferBindCount(uint32_t bufferBindCount_)
```

Границы Ctags · строки 14769–14773

```
14771 Записывает в bufferBindCount значение bufferBindCount_
14772 Возвращает std::move( *this )
```

<a id="sym-1956617"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setPBufferBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14775 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::setPBufferBinds(const SparseBufferMemoryBindInfo * pBufferBinds_)
```

Границы Ctags · строки 14775–14779

```
14777 Записывает в pBufferBinds значение pBufferBinds_
14778 Возвращает *this
```

<a id="sym-1956618"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setPBufferBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14781 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo && VULKAN_HPP_NAMESPACE::BindSparseInfo::setPBufferBinds(const SparseBufferMemoryBindInfo * pBufferBinds_)
```

Границы Ctags · строки 14781–14785

```
14783 Записывает в pBufferBinds значение pBufferBinds_
14784 Возвращает std::move( *this )
```

<a id="sym-1956619"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setBufferBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14788 · function

```
BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::setBufferBinds(ArrayProxyNoTemporaries<const SparseBufferMemoryBindInfo> const & bufferBinds_)
```

Границы Ctags · строки 14788–14793

```
14790 Записывает в bufferBindCount значение static_cast<uint32_t>( bufferBinds_.size() )
14791 Записывает в pBufferBinds значение bufferBinds_.data()
14792 Возвращает *this
```

<a id="sym-1956620"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setImageOpaqueBindCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14796 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::setImageOpaqueBindCount(uint32_t imageOpaqueBindCount_)
```

Границы Ctags · строки 14796–14800

```
14798 Записывает в imageOpaqueBindCount значение imageOpaqueBindCount_
14799 Возвращает *this
```

<a id="sym-1956621"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setImageOpaqueBindCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14802 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo && VULKAN_HPP_NAMESPACE::BindSparseInfo::setImageOpaqueBindCount(uint32_t imageOpaqueBindCount_)
```

Границы Ctags · строки 14802–14806

```
14804 Записывает в imageOpaqueBindCount значение imageOpaqueBindCount_
14805 Возвращает std::move( *this )
```

<a id="sym-1956622"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setPImageOpaqueBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14808 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::setPImageOpaqueBinds(const SparseImageOpaqueMemoryBindInfo * pImageOpaqueBinds_)
```

Границы Ctags · строки 14808–14812

```
14810 Записывает в pImageOpaqueBinds значение pImageOpaqueBinds_
14811 Возвращает *this
```

<a id="sym-1956623"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setPImageOpaqueBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14814 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo && VULKAN_HPP_NAMESPACE::BindSparseInfo::setPImageOpaqueBinds(const SparseImageOpaqueMemoryBindInfo * pImageOpaqueBinds_)
```

Границы Ctags · строки 14814–14818

```
14816 Записывает в pImageOpaqueBinds значение pImageOpaqueBinds_
14817 Возвращает std::move( *this )
```

<a id="sym-1956624"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setImageOpaqueBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14821 · function

```
BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::setImageOpaqueBinds(ArrayProxyNoTemporaries<const SparseImageOpaqueMemoryBindInfo> const & imageOpaqueBinds_)
```

Границы Ctags · строки 14821–14826

```
14823 Записывает в imageOpaqueBindCount значение static_cast<uint32_t>( imageOpaqueBinds_.size() )
14824 Записывает в pImageOpaqueBinds значение imageOpaqueBinds_.data()
14825 Возвращает *this
```

<a id="sym-1956625"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setImageBindCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14829 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::setImageBindCount(uint32_t imageBindCount_)
```

Границы Ctags · строки 14829–14833

```
14831 Записывает в imageBindCount значение imageBindCount_
14832 Возвращает *this
```

<a id="sym-1956626"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setImageBindCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14835 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo && VULKAN_HPP_NAMESPACE::BindSparseInfo::setImageBindCount(uint32_t imageBindCount_)
```

Границы Ctags · строки 14835–14839

```
14837 Записывает в imageBindCount значение imageBindCount_
14838 Возвращает std::move( *this )
```

<a id="sym-1956627"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setPImageBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14841 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::setPImageBinds(const SparseImageMemoryBindInfo * pImageBinds_)
```

Границы Ctags · строки 14841–14845

```
14843 Записывает в pImageBinds значение pImageBinds_
14844 Возвращает *this
```

<a id="sym-1956628"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setPImageBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14847 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo && VULKAN_HPP_NAMESPACE::BindSparseInfo::setPImageBinds(const SparseImageMemoryBindInfo * pImageBinds_)
```

Границы Ctags · строки 14847–14851

```
14849 Записывает в pImageBinds значение pImageBinds_
14850 Возвращает std::move( *this )
```

<a id="sym-1956629"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setImageBinds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14854 · function

```
BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::setImageBinds(ArrayProxyNoTemporaries<const SparseImageMemoryBindInfo> const & imageBinds_)
```

Границы Ctags · строки 14854–14859

```
14856 Записывает в imageBindCount значение static_cast<uint32_t>( imageBinds_.size() )
14857 Записывает в pImageBinds значение imageBinds_.data()
14858 Возвращает *this
```

<a id="sym-1956630"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setSignalSemaphoreCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14862 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::setSignalSemaphoreCount(uint32_t signalSemaphoreCount_)
```

Границы Ctags · строки 14862–14866

```
14864 Записывает в signalSemaphoreCount значение signalSemaphoreCount_
14865 Возвращает *this
```

<a id="sym-1956631"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setSignalSemaphoreCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14868 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo && VULKAN_HPP_NAMESPACE::BindSparseInfo::setSignalSemaphoreCount(uint32_t signalSemaphoreCount_)
```

Границы Ctags · строки 14868–14872

```
14870 Записывает в signalSemaphoreCount значение signalSemaphoreCount_
14871 Возвращает std::move( *this )
```

<a id="sym-1956632"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setPSignalSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14874 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::setPSignalSemaphores(const Semaphore * pSignalSemaphores_)
```

Границы Ctags · строки 14874–14878

```
14876 Записывает в pSignalSemaphores значение pSignalSemaphores_
14877 Возвращает *this
```

<a id="sym-1956633"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setPSignalSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14880 · function

```
VULKAN_HPP_CONSTEXPR_14 BindSparseInfo && VULKAN_HPP_NAMESPACE::BindSparseInfo::setPSignalSemaphores(const Semaphore * pSignalSemaphores_)
```

Границы Ctags · строки 14880–14884

```
14882 Записывает в pSignalSemaphores значение pSignalSemaphores_
14883 Возвращает std::move( *this )
```

<a id="sym-1956634"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::setSignalSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14887 · function

```
BindSparseInfo & VULKAN_HPP_NAMESPACE::BindSparseInfo::setSignalSemaphores(ArrayProxyNoTemporaries<const Semaphore> const & signalSemaphores_)
```

Границы Ctags · строки 14887–14892

```
14889 Записывает в signalSemaphoreCount значение static_cast<uint32_t>( signalSemaphores_.size() )
14890 Записывает в pSignalSemaphores значение signalSemaphores_.data()
14891 Возвращает *this
```

<a id="sym-1956635"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::operator VkBindSparseInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14896 · function

```
VULKAN_HPP_NAMESPACE::BindSparseInfo::operator VkBindSparseInfo const&() const
```

Границы Ctags · строки 14896–14899

```
14898 Возвращает *reinterpret_cast<const VkBindSparseInfo *>( this )
```

<a id="sym-1956636"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::operator VkBindSparseInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14901 · function

```
VULKAN_HPP_NAMESPACE::BindSparseInfo::operator VkBindSparseInfo&()
```

Границы Ctags · строки 14901–14904

```
14903 Возвращает *reinterpret_cast<VkBindSparseInfo *>( this )
```

<a id="sym-1956637"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::operator VkBindSparseInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14906 · function

```
VULKAN_HPP_NAMESPACE::BindSparseInfo::operator VkBindSparseInfo const*() const
```

Границы Ctags · строки 14906–14909

```
14908 Возвращает reinterpret_cast<const VkBindSparseInfo *>( this )
```

<a id="sym-1956638"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::operator VkBindSparseInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14911 · function

```
VULKAN_HPP_NAMESPACE::BindSparseInfo::operator VkBindSparseInfo*()
```

Границы Ctags · строки 14911–14914

```
14913 Возвращает reinterpret_cast<VkBindSparseInfo *>( this )
```

<a id="sym-1956639"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14929 · function

```
VULKAN_HPP_NAMESPACE::BindSparseInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, waitSemaphoreCount, pWaitSemaphores, bufferBindCount, pBufferBinds, imageOpaqueBindCount, pImageOpaqueBinds, imageBindCount, pImageBinds, signalSemaphoreCount, pSignalSemaphores . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14929–14943

```
14931 Возвращает std::tie( sType, pNext, waitSemaphoreCount, pWaitSemaphores, bufferBindCount, pBufferBinds, imageOpaqueBindCount, pImageOpaqueBinds, imageBindCount, pImageBinds, signalSemaphoreCount, pSignalSemaphores )
```

<a id="sym-1956640"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14947 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindSparseInfo::operator <=>(BindSparseInfo const &) const
```

Явное объявление · строки 14947–14947

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956641"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14949 · function

```
bool VULKAN_HPP_NAMESPACE::BindSparseInfo::operator ==(BindSparseInfo const & rhs) const
```

AST · строки 14949–14960

```
14951 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
14952   Возвращает this->reflect() == rhs.reflect()
14953   Ветка препроцессора — # else
14954     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( waitSemaphoreCount == rhs.waitSemaphoreCount ) && ( pWaitSemaphores == rhs.pWaitSemaphores ) && ( bufferBindCount == rhs.bufferBindCount ) && ( pBufferBinds == rhs.pBufferBinds ) && ( imageOpaqueBindCount == rhs.imageOpaqueBindCount ) && ( pImageOpaqueBinds == rhs.pImageOpaqueBinds ) && ( imageBindCount == rhs.imageBindCount ) && ( pImageBinds == rhs.pImageBinds ) && ( signalSemaphoreCount == rhs.signalSemaphoreCount ) && ( pSignalSemaphores == rhs.pSignalSemaphores )
```

<a id="sym-1956642"></a>

## VULKAN_HPP_NAMESPACE::BindSparseInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 14962 · function

```
bool VULKAN_HPP_NAMESPACE::BindSparseInfo::operator !=(BindSparseInfo const & rhs) const
```

AST · строки 14962–14965

```
14964 Возвращает !operator==( rhs )
```

<a id="sym-1956643"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::BindTensorMemoryInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15006 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::BindTensorMemoryInfoARM(TensorARM tensor_={},DeviceMemory memory_={},DeviceSize memoryOffset_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 15006–15015

```
15014 Пустое тело функции.
```

<a id="sym-1956644"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::BindTensorMemoryInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15017 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::BindTensorMemoryInfoARM(BindTensorMemoryInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956645"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::BindTensorMemoryInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15019 · function

```
VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::BindTensorMemoryInfoARM(VkBindTensorMemoryInfoARM const & rhs)
```

AST · строки 15019–15022

```
15020 Инициализирует — : BindTensorMemoryInfoARM( *reinterpret_cast<BindTensorMemoryInfoARM const *>( &rhs ) )
15021 Пустое тело функции.
```

<a id="sym-1956646"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15024 · prototype

```
BindTensorMemoryInfoARM & VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator =(BindTensorMemoryInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956647"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15027 · function

```
BindTensorMemoryInfoARM & VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator =(VkBindTensorMemoryInfoARM const & rhs)
```

Границы Ctags · строки 15027–15031

```
15029 Записывает в *this значение *reinterpret_cast<BindTensorMemoryInfoARM const *>( &rhs )
15030 Возвращает *this
```

<a id="sym-1956648"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15034 · function

```
VULKAN_HPP_CONSTEXPR_14 BindTensorMemoryInfoARM & VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 15034–15038

```
15036 Записывает в pNext значение pNext_
15037 Возвращает *this
```

<a id="sym-1956649"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15040 · function

```
VULKAN_HPP_CONSTEXPR_14 BindTensorMemoryInfoARM && VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 15040–15044

```
15042 Записывает в pNext значение pNext_
15043 Возвращает std::move( *this )
```

<a id="sym-1956650"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::setTensor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15046 · function

```
VULKAN_HPP_CONSTEXPR_14 BindTensorMemoryInfoARM & VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::setTensor(TensorARM tensor_)
```

Границы Ctags · строки 15046–15050

```
15048 Записывает в tensor значение tensor_
15049 Возвращает *this
```

<a id="sym-1956651"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::setTensor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15052 · function

```
VULKAN_HPP_CONSTEXPR_14 BindTensorMemoryInfoARM && VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::setTensor(TensorARM tensor_)
```

Границы Ctags · строки 15052–15056

```
15054 Записывает в tensor значение tensor_
15055 Возвращает std::move( *this )
```

<a id="sym-1956652"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15058 · function

```
VULKAN_HPP_CONSTEXPR_14 BindTensorMemoryInfoARM & VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 15058–15062

```
15060 Записывает в memory значение memory_
15061 Возвращает *this
```

<a id="sym-1956653"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15064 · function

```
VULKAN_HPP_CONSTEXPR_14 BindTensorMemoryInfoARM && VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 15064–15068

```
15066 Записывает в memory значение memory_
15067 Возвращает std::move( *this )
```

<a id="sym-1956654"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::setMemoryOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15070 · function

```
VULKAN_HPP_CONSTEXPR_14 BindTensorMemoryInfoARM & VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::setMemoryOffset(DeviceSize memoryOffset_)
```

Границы Ctags · строки 15070–15074

```
15072 Записывает в memoryOffset значение memoryOffset_
15073 Возвращает *this
```

<a id="sym-1956655"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::setMemoryOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15076 · function

```
VULKAN_HPP_CONSTEXPR_14 BindTensorMemoryInfoARM && VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::setMemoryOffset(DeviceSize memoryOffset_)
```

Границы Ctags · строки 15076–15080

```
15078 Записывает в memoryOffset значение memoryOffset_
15079 Возвращает std::move( *this )
```

<a id="sym-1956656"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator VkBindTensorMemoryInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15083 · function

```
VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator VkBindTensorMemoryInfoARM const&() const
```

Границы Ctags · строки 15083–15086

```
15085 Возвращает *reinterpret_cast<const VkBindTensorMemoryInfoARM *>( this )
```

<a id="sym-1956657"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator VkBindTensorMemoryInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15088 · function

```
VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator VkBindTensorMemoryInfoARM&()
```

Границы Ctags · строки 15088–15091

```
15090 Возвращает *reinterpret_cast<VkBindTensorMemoryInfoARM *>( this )
```

<a id="sym-1956658"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator VkBindTensorMemoryInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15093 · function

```
VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator VkBindTensorMemoryInfoARM const*() const
```

Границы Ctags · строки 15093–15096

```
15095 Возвращает reinterpret_cast<const VkBindTensorMemoryInfoARM *>( this )
```

<a id="sym-1956659"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator VkBindTensorMemoryInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15098 · function

```
VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator VkBindTensorMemoryInfoARM*()
```

Границы Ctags · строки 15098–15101

```
15100 Возвращает reinterpret_cast<VkBindTensorMemoryInfoARM *>( this )
```

<a id="sym-1956660"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15104 · function

```
std::tuple<StructureType const &,const void * const &,TensorARM const &,DeviceMemory const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, tensor, memory, memoryOffset . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15104–15107

```
15106 Возвращает std::tie( sType, pNext, tensor, memory, memoryOffset )
```

<a id="sym-1956661"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15111 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator <=>(BindTensorMemoryInfoARM const &) const
```

Явное объявление · строки 15111–15111

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956662"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15113 · function

```
bool VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator ==(BindTensorMemoryInfoARM const & rhs) const
```

AST · строки 15113–15120

```
15115 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
15116   Возвращает this->reflect() == rhs.reflect()
15117   Ветка препроцессора — # else
15118     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( tensor == rhs.tensor ) && ( memory == rhs.memory ) && ( memoryOffset == rhs.memoryOffset )
```

<a id="sym-1956663"></a>

## VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15122 · function

```
bool VULKAN_HPP_NAMESPACE::BindTensorMemoryInfoARM::operator !=(BindTensorMemoryInfoARM const & rhs) const
```

AST · строки 15122–15125

```
15124 Возвращает !operator==( rhs )
```

<a id="sym-1956664"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::BindVertexBufferIndirectCommandEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15157 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::BindVertexBufferIndirectCommandEXT(DeviceAddress bufferAddress_={},uint32_t size_={},uint32_t stride_={} )
```

Границы Ctags · строки 15157–15162

```
15161 Пустое тело функции.
```

<a id="sym-1956665"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::BindVertexBufferIndirectCommandEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15164 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::BindVertexBufferIndirectCommandEXT(BindVertexBufferIndirectCommandEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956666"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::BindVertexBufferIndirectCommandEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15166 · function

```
VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::BindVertexBufferIndirectCommandEXT(VkBindVertexBufferIndirectCommandEXT const & rhs)
```

AST · строки 15166–15169

```
15167 Инициализирует — : BindVertexBufferIndirectCommandEXT( *reinterpret_cast<BindVertexBufferIndirectCommandEXT const *>( &rhs ) )
15168 Пустое тело функции.
```

<a id="sym-1956667"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15171 · prototype

```
BindVertexBufferIndirectCommandEXT & VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator =(BindVertexBufferIndirectCommandEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956668"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15174 · function

```
BindVertexBufferIndirectCommandEXT & VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator =(VkBindVertexBufferIndirectCommandEXT const & rhs)
```

Границы Ctags · строки 15174–15178

```
15176 Записывает в *this значение *reinterpret_cast<BindVertexBufferIndirectCommandEXT const *>( &rhs )
15177 Возвращает *this
```

<a id="sym-1956669"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::setBufferAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15181 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVertexBufferIndirectCommandEXT & VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::setBufferAddress(DeviceAddress bufferAddress_)
```

Границы Ctags · строки 15181–15185

```
15183 Записывает в bufferAddress значение bufferAddress_
15184 Возвращает *this
```

<a id="sym-1956670"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::setBufferAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15187 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVertexBufferIndirectCommandEXT && VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::setBufferAddress(DeviceAddress bufferAddress_)
```

Границы Ctags · строки 15187–15191

```
15189 Записывает в bufferAddress значение bufferAddress_
15190 Возвращает std::move( *this )
```

<a id="sym-1956671"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15193 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVertexBufferIndirectCommandEXT & VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::setSize(uint32_t size_)
```

Границы Ctags · строки 15193–15197

```
15195 Записывает в size значение size_
15196 Возвращает *this
```

<a id="sym-1956672"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15199 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVertexBufferIndirectCommandEXT && VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::setSize(uint32_t size_)
```

Границы Ctags · строки 15199–15203

```
15201 Записывает в size значение size_
15202 Возвращает std::move( *this )
```

<a id="sym-1956673"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::setStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15205 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVertexBufferIndirectCommandEXT & VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::setStride(uint32_t stride_)
```

Границы Ctags · строки 15205–15209

```
15207 Записывает в stride значение stride_
15208 Возвращает *this
```

<a id="sym-1956674"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::setStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15211 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVertexBufferIndirectCommandEXT && VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::setStride(uint32_t stride_)
```

Границы Ctags · строки 15211–15215

```
15213 Записывает в stride значение stride_
15214 Возвращает std::move( *this )
```

<a id="sym-1956675"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator VkBindVertexBufferIndirectCommandEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15218 · function

```
VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator VkBindVertexBufferIndirectCommandEXT const&() const
```

Границы Ctags · строки 15218–15221

```
15220 Возвращает *reinterpret_cast<const VkBindVertexBufferIndirectCommandEXT *>( this )
```

<a id="sym-1956676"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator VkBindVertexBufferIndirectCommandEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15223 · function

```
VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator VkBindVertexBufferIndirectCommandEXT&()
```

Границы Ctags · строки 15223–15226

```
15225 Возвращает *reinterpret_cast<VkBindVertexBufferIndirectCommandEXT *>( this )
```

<a id="sym-1956677"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator VkBindVertexBufferIndirectCommandEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15228 · function

```
VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator VkBindVertexBufferIndirectCommandEXT const*() const
```

Границы Ctags · строки 15228–15231

```
15230 Возвращает reinterpret_cast<const VkBindVertexBufferIndirectCommandEXT *>( this )
```

<a id="sym-1956678"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator VkBindVertexBufferIndirectCommandEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15233 · function

```
VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator VkBindVertexBufferIndirectCommandEXT*()
```

Границы Ctags · строки 15233–15236

```
15235 Возвращает reinterpret_cast<VkBindVertexBufferIndirectCommandEXT *>( this )
```

<a id="sym-1956679"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15239 · function

```
std::tuple<DeviceAddress const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::reflect() const
```

Возвращает результат std::tie с аргументами  bufferAddress, size, stride . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15239–15242

```
15241 Возвращает std::tie( bufferAddress, size, stride )
```

<a id="sym-1956680"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15246 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator <=>(BindVertexBufferIndirectCommandEXT const &) const
```

Явное объявление · строки 15246–15246

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956681"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15248 · function

```
bool VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator ==(BindVertexBufferIndirectCommandEXT const & rhs) const
```

AST · строки 15248–15255

```
15250 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
15251   Возвращает this->reflect() == rhs.reflect()
15252   Ветка препроцессора — # else
15253     Возвращает ( bufferAddress == rhs.bufferAddress ) && ( size == rhs.size ) && ( stride == rhs.stride )
```

<a id="sym-1956682"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15257 · function

```
bool VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandEXT::operator !=(BindVertexBufferIndirectCommandEXT const & rhs) const
```

AST · строки 15257–15260

```
15259 Возвращает !operator==( rhs )
```

<a id="sym-1956683"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::BindVertexBufferIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15284 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::BindVertexBufferIndirectCommandNV(DeviceAddress bufferAddress_={},uint32_t size_={},uint32_t stride_={} )
```

Границы Ctags · строки 15284–15289

```
15288 Пустое тело функции.
```

<a id="sym-1956684"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::BindVertexBufferIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15291 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::BindVertexBufferIndirectCommandNV(BindVertexBufferIndirectCommandNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956685"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::BindVertexBufferIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15293 · function

```
VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::BindVertexBufferIndirectCommandNV(VkBindVertexBufferIndirectCommandNV const & rhs)
```

AST · строки 15293–15296

```
15294 Инициализирует — : BindVertexBufferIndirectCommandNV( *reinterpret_cast<BindVertexBufferIndirectCommandNV const *>( &rhs ) )
15295 Пустое тело функции.
```

<a id="sym-1956686"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15298 · prototype

```
BindVertexBufferIndirectCommandNV & VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator =(BindVertexBufferIndirectCommandNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956687"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15301 · function

```
BindVertexBufferIndirectCommandNV & VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator =(VkBindVertexBufferIndirectCommandNV const & rhs)
```

Границы Ctags · строки 15301–15305

```
15303 Записывает в *this значение *reinterpret_cast<BindVertexBufferIndirectCommandNV const *>( &rhs )
15304 Возвращает *this
```

<a id="sym-1956688"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::setBufferAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15308 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVertexBufferIndirectCommandNV & VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::setBufferAddress(DeviceAddress bufferAddress_)
```

Границы Ctags · строки 15308–15312

```
15310 Записывает в bufferAddress значение bufferAddress_
15311 Возвращает *this
```

<a id="sym-1956689"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::setBufferAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15314 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVertexBufferIndirectCommandNV && VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::setBufferAddress(DeviceAddress bufferAddress_)
```

Границы Ctags · строки 15314–15318

```
15316 Записывает в bufferAddress значение bufferAddress_
15317 Возвращает std::move( *this )
```

<a id="sym-1956690"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15320 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVertexBufferIndirectCommandNV & VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::setSize(uint32_t size_)
```

Границы Ctags · строки 15320–15324

```
15322 Записывает в size значение size_
15323 Возвращает *this
```

<a id="sym-1956691"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15326 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVertexBufferIndirectCommandNV && VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::setSize(uint32_t size_)
```

Границы Ctags · строки 15326–15330

```
15328 Записывает в size значение size_
15329 Возвращает std::move( *this )
```

<a id="sym-1956692"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::setStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15332 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVertexBufferIndirectCommandNV & VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::setStride(uint32_t stride_)
```

Границы Ctags · строки 15332–15336

```
15334 Записывает в stride значение stride_
15335 Возвращает *this
```

<a id="sym-1956693"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::setStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15338 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVertexBufferIndirectCommandNV && VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::setStride(uint32_t stride_)
```

Границы Ctags · строки 15338–15342

```
15340 Записывает в stride значение stride_
15341 Возвращает std::move( *this )
```

<a id="sym-1956694"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator VkBindVertexBufferIndirectCommandNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15345 · function

```
VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator VkBindVertexBufferIndirectCommandNV const&() const
```

Границы Ctags · строки 15345–15348

```
15347 Возвращает *reinterpret_cast<const VkBindVertexBufferIndirectCommandNV *>( this )
```

<a id="sym-1956695"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator VkBindVertexBufferIndirectCommandNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15350 · function

```
VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator VkBindVertexBufferIndirectCommandNV&()
```

Границы Ctags · строки 15350–15353

```
15352 Возвращает *reinterpret_cast<VkBindVertexBufferIndirectCommandNV *>( this )
```

<a id="sym-1956696"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator VkBindVertexBufferIndirectCommandNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15355 · function

```
VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator VkBindVertexBufferIndirectCommandNV const*() const
```

Границы Ctags · строки 15355–15358

```
15357 Возвращает reinterpret_cast<const VkBindVertexBufferIndirectCommandNV *>( this )
```

<a id="sym-1956697"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator VkBindVertexBufferIndirectCommandNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15360 · function

```
VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator VkBindVertexBufferIndirectCommandNV*()
```

Границы Ctags · строки 15360–15363

```
15362 Возвращает reinterpret_cast<VkBindVertexBufferIndirectCommandNV *>( this )
```

<a id="sym-1956698"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15366 · function

```
std::tuple<DeviceAddress const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::reflect() const
```

Возвращает результат std::tie с аргументами  bufferAddress, size, stride . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15366–15369

```
15368 Возвращает std::tie( bufferAddress, size, stride )
```

<a id="sym-1956699"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15373 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator <=>(BindVertexBufferIndirectCommandNV const &) const
```

Явное объявление · строки 15373–15373

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956700"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15375 · function

```
bool VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator ==(BindVertexBufferIndirectCommandNV const & rhs) const
```

AST · строки 15375–15382

```
15377 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
15378   Возвращает this->reflect() == rhs.reflect()
15379   Ветка препроцессора — # else
15380     Возвращает ( bufferAddress == rhs.bufferAddress ) && ( size == rhs.size ) && ( stride == rhs.stride )
```

<a id="sym-1956701"></a>

## VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15384 · function

```
bool VULKAN_HPP_NAMESPACE::BindVertexBufferIndirectCommandNV::operator !=(BindVertexBufferIndirectCommandNV const & rhs) const
```

AST · строки 15384–15387

```
15386 Возвращает !operator==( rhs )
```

<a id="sym-1956702"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::BindVideoSessionMemoryInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15414 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::BindVideoSessionMemoryInfoKHR(uint32_t memoryBindIndex_={},DeviceMemory memory_={},DeviceSize memoryOffset_={},DeviceSize memorySize_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 15414–15425

```
15424 Пустое тело функции.
```

<a id="sym-1956703"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::BindVideoSessionMemoryInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15427 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::BindVideoSessionMemoryInfoKHR(BindVideoSessionMemoryInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956704"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::BindVideoSessionMemoryInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15429 · function

```
VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::BindVideoSessionMemoryInfoKHR(VkBindVideoSessionMemoryInfoKHR const & rhs)
```

AST · строки 15429–15432

```
15430 Инициализирует — : BindVideoSessionMemoryInfoKHR( *reinterpret_cast<BindVideoSessionMemoryInfoKHR const *>( &rhs ) )
15431 Пустое тело функции.
```

<a id="sym-1956705"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15434 · prototype

```
BindVideoSessionMemoryInfoKHR & VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator =(BindVideoSessionMemoryInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956706"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15437 · function

```
BindVideoSessionMemoryInfoKHR & VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator =(VkBindVideoSessionMemoryInfoKHR const & rhs)
```

Границы Ctags · строки 15437–15441

```
15439 Записывает в *this значение *reinterpret_cast<BindVideoSessionMemoryInfoKHR const *>( &rhs )
15440 Возвращает *this
```

<a id="sym-1956707"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15444 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVideoSessionMemoryInfoKHR & VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 15444–15448

```
15446 Записывает в pNext значение pNext_
15447 Возвращает *this
```

<a id="sym-1956708"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15450 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVideoSessionMemoryInfoKHR && VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 15450–15454

```
15452 Записывает в pNext значение pNext_
15453 Возвращает std::move( *this )
```

<a id="sym-1956709"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setMemoryBindIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15456 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVideoSessionMemoryInfoKHR & VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setMemoryBindIndex(uint32_t memoryBindIndex_)
```

Границы Ctags · строки 15456–15460

```
15458 Записывает в memoryBindIndex значение memoryBindIndex_
15459 Возвращает *this
```

<a id="sym-1956710"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setMemoryBindIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15462 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVideoSessionMemoryInfoKHR && VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setMemoryBindIndex(uint32_t memoryBindIndex_)
```

Границы Ctags · строки 15462–15466

```
15464 Записывает в memoryBindIndex значение memoryBindIndex_
15465 Возвращает std::move( *this )
```

<a id="sym-1956711"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15468 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVideoSessionMemoryInfoKHR & VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 15468–15472

```
15470 Записывает в memory значение memory_
15471 Возвращает *this
```

<a id="sym-1956712"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15474 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVideoSessionMemoryInfoKHR && VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 15474–15478

```
15476 Записывает в memory значение memory_
15477 Возвращает std::move( *this )
```

<a id="sym-1956713"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setMemoryOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15480 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVideoSessionMemoryInfoKHR & VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setMemoryOffset(DeviceSize memoryOffset_)
```

Границы Ctags · строки 15480–15484

```
15482 Записывает в memoryOffset значение memoryOffset_
15483 Возвращает *this
```

<a id="sym-1956714"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setMemoryOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15486 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVideoSessionMemoryInfoKHR && VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setMemoryOffset(DeviceSize memoryOffset_)
```

Границы Ctags · строки 15486–15490

```
15488 Записывает в memoryOffset значение memoryOffset_
15489 Возвращает std::move( *this )
```

<a id="sym-1956715"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setMemorySize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15492 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVideoSessionMemoryInfoKHR & VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setMemorySize(DeviceSize memorySize_)
```

Границы Ctags · строки 15492–15496

```
15494 Записывает в memorySize значение memorySize_
15495 Возвращает *this
```

<a id="sym-1956716"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setMemorySize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15498 · function

```
VULKAN_HPP_CONSTEXPR_14 BindVideoSessionMemoryInfoKHR && VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::setMemorySize(DeviceSize memorySize_)
```

Границы Ctags · строки 15498–15502

```
15500 Записывает в memorySize значение memorySize_
15501 Возвращает std::move( *this )
```

<a id="sym-1956717"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator VkBindVideoSessionMemoryInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15505 · function

```
VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator VkBindVideoSessionMemoryInfoKHR const&() const
```

Границы Ctags · строки 15505–15508

```
15507 Возвращает *reinterpret_cast<const VkBindVideoSessionMemoryInfoKHR *>( this )
```

<a id="sym-1956718"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator VkBindVideoSessionMemoryInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15510 · function

```
VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator VkBindVideoSessionMemoryInfoKHR&()
```

Границы Ctags · строки 15510–15513

```
15512 Возвращает *reinterpret_cast<VkBindVideoSessionMemoryInfoKHR *>( this )
```

<a id="sym-1956719"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator VkBindVideoSessionMemoryInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15515 · function

```
VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator VkBindVideoSessionMemoryInfoKHR const*() const
```

Границы Ctags · строки 15515–15518

```
15517 Возвращает reinterpret_cast<const VkBindVideoSessionMemoryInfoKHR *>( this )
```

<a id="sym-1956720"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator VkBindVideoSessionMemoryInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15520 · function

```
VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator VkBindVideoSessionMemoryInfoKHR*()
```

Границы Ctags · строки 15520–15523

```
15522 Возвращает reinterpret_cast<VkBindVideoSessionMemoryInfoKHR *>( this )
```

<a id="sym-1956721"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15527 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,DeviceMemory const &,DeviceSize const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memoryBindIndex, memory, memoryOffset, memorySize . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15527–15530

```
15529 Возвращает std::tie( sType, pNext, memoryBindIndex, memory, memoryOffset, memorySize )
```

<a id="sym-1956722"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15534 · prototype

```
auto VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator <=>(BindVideoSessionMemoryInfoKHR const &) const
```

Явное объявление · строки 15534–15534

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956723"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15536 · function

```
bool VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator ==(BindVideoSessionMemoryInfoKHR const & rhs) const
```

AST · строки 15536–15544

```
15538 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
15539   Возвращает this->reflect() == rhs.reflect()
15540   Ветка препроцессора — # else
15541     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memoryBindIndex == rhs.memoryBindIndex ) && ( memory == rhs.memory ) && ( memoryOffset == rhs.memoryOffset ) && ( memorySize == rhs.memorySize )
```

<a id="sym-1956724"></a>

## VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15546 · function

```
bool VULKAN_HPP_NAMESPACE::BindVideoSessionMemoryInfoKHR::operator !=(BindVideoSessionMemoryInfoKHR const & rhs) const
```

AST · строки 15546–15549

```
15548 Возвращает !operator==( rhs )
```

<a id="sym-1956725"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::BlitImageCubicWeightsInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15585 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::BlitImageCubicWeightsInfoQCOM(CubicFilterWeightsQCOM cubicWeights_=CubicFilterWeightsQCOM::eCatmullRom,const void * pNext_=nullptr)
```

Границы Ctags · строки 15585–15590

```
15589 Пустое тело функции.
```

<a id="sym-1956726"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::BlitImageCubicWeightsInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15592 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::BlitImageCubicWeightsInfoQCOM(BlitImageCubicWeightsInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956727"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::BlitImageCubicWeightsInfoQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15594 · function

```
VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::BlitImageCubicWeightsInfoQCOM(VkBlitImageCubicWeightsInfoQCOM const & rhs)
```

AST · строки 15594–15597

```
15595 Инициализирует — : BlitImageCubicWeightsInfoQCOM( *reinterpret_cast<BlitImageCubicWeightsInfoQCOM const *>( &rhs ) )
15596 Пустое тело функции.
```

<a id="sym-1956728"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15599 · prototype

```
BlitImageCubicWeightsInfoQCOM & VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator =(BlitImageCubicWeightsInfoQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956729"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15602 · function

```
BlitImageCubicWeightsInfoQCOM & VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator =(VkBlitImageCubicWeightsInfoQCOM const & rhs)
```

Границы Ctags · строки 15602–15606

```
15604 Записывает в *this значение *reinterpret_cast<BlitImageCubicWeightsInfoQCOM const *>( &rhs )
15605 Возвращает *this
```

<a id="sym-1956730"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15609 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageCubicWeightsInfoQCOM & VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 15609–15613

```
15611 Записывает в pNext значение pNext_
15612 Возвращает *this
```

<a id="sym-1956731"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15615 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageCubicWeightsInfoQCOM && VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::setPNext(const void * pNext_)
```

Границы Ctags · строки 15615–15619

```
15617 Записывает в pNext значение pNext_
15618 Возвращает std::move( *this )
```

<a id="sym-1956732"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::setCubicWeights

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15621 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageCubicWeightsInfoQCOM & VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::setCubicWeights(CubicFilterWeightsQCOM cubicWeights_)
```

Границы Ctags · строки 15621–15625

```
15623 Записывает в cubicWeights значение cubicWeights_
15624 Возвращает *this
```

<a id="sym-1956733"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::setCubicWeights

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15627 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageCubicWeightsInfoQCOM && VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::setCubicWeights(CubicFilterWeightsQCOM cubicWeights_)
```

Границы Ctags · строки 15627–15631

```
15629 Записывает в cubicWeights значение cubicWeights_
15630 Возвращает std::move( *this )
```

<a id="sym-1956734"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator VkBlitImageCubicWeightsInfoQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15634 · function

```
VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator VkBlitImageCubicWeightsInfoQCOM const&() const
```

Границы Ctags · строки 15634–15637

```
15636 Возвращает *reinterpret_cast<const VkBlitImageCubicWeightsInfoQCOM *>( this )
```

<a id="sym-1956735"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator VkBlitImageCubicWeightsInfoQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15639 · function

```
VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator VkBlitImageCubicWeightsInfoQCOM&()
```

Границы Ctags · строки 15639–15642

```
15641 Возвращает *reinterpret_cast<VkBlitImageCubicWeightsInfoQCOM *>( this )
```

<a id="sym-1956736"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator VkBlitImageCubicWeightsInfoQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15644 · function

```
VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator VkBlitImageCubicWeightsInfoQCOM const*() const
```

Границы Ctags · строки 15644–15647

```
15646 Возвращает reinterpret_cast<const VkBlitImageCubicWeightsInfoQCOM *>( this )
```

<a id="sym-1956737"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator VkBlitImageCubicWeightsInfoQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15649 · function

```
VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator VkBlitImageCubicWeightsInfoQCOM*()
```

Границы Ctags · строки 15649–15652

```
15651 Возвращает reinterpret_cast<VkBlitImageCubicWeightsInfoQCOM *>( this )
```

<a id="sym-1956738"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15655 · function

```
std::tuple<StructureType const &,const void * const &,CubicFilterWeightsQCOM const &> VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, cubicWeights . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15655–15658

```
15657 Возвращает std::tie( sType, pNext, cubicWeights )
```

<a id="sym-1956739"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15662 · prototype

```
auto VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator <=>(BlitImageCubicWeightsInfoQCOM const &) const
```

Явное объявление · строки 15662–15662

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956740"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15664 · function

```
bool VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator ==(BlitImageCubicWeightsInfoQCOM const & rhs) const
```

AST · строки 15664–15671

```
15666 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
15667   Возвращает this->reflect() == rhs.reflect()
15668   Ветка препроцессора — # else
15669     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( cubicWeights == rhs.cubicWeights )
```

<a id="sym-1956741"></a>

## VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15673 · function

```
bool VULKAN_HPP_NAMESPACE::BlitImageCubicWeightsInfoQCOM::operator !=(BlitImageCubicWeightsInfoQCOM const & rhs) const
```

AST · строки 15673–15676

```
15675 Возвращает !operator==( rhs )
```

<a id="sym-1956742"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::ImageSubresourceLayers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15705 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::ImageSubresourceLayers(ImageAspectFlags aspectMask_={},uint32_t mipLevel_={},uint32_t baseArrayLayer_={},uint32_t layerCount_={} )
```

Границы Ctags · строки 15705–15714

```
15713 Пустое тело функции.
```

<a id="sym-1956743"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::ImageSubresourceLayers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15716 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::ImageSubresourceLayers(ImageSubresourceLayers const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956744"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::ImageSubresourceLayers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15718 · function

```
VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::ImageSubresourceLayers(VkImageSubresourceLayers const & rhs)
```

AST · строки 15718–15721

```
15719 Инициализирует — : ImageSubresourceLayers( *reinterpret_cast<ImageSubresourceLayers const *>( &rhs ) )
15720 Пустое тело функции.
```

<a id="sym-1956745"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15723 · prototype

```
ImageSubresourceLayers & VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator =(ImageSubresourceLayers const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956746"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15726 · function

```
ImageSubresourceLayers & VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator =(VkImageSubresourceLayers const & rhs)
```

Границы Ctags · строки 15726–15730

```
15728 Записывает в *this значение *reinterpret_cast<ImageSubresourceLayers const *>( &rhs )
15729 Возвращает *this
```

<a id="sym-1956747"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::setAspectMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15733 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceLayers & VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::setAspectMask(ImageAspectFlags aspectMask_)
```

Границы Ctags · строки 15733–15737

```
15735 Записывает в aspectMask значение aspectMask_
15736 Возвращает *this
```

<a id="sym-1956748"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::setAspectMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15739 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceLayers && VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::setAspectMask(ImageAspectFlags aspectMask_)
```

Границы Ctags · строки 15739–15743

```
15741 Записывает в aspectMask значение aspectMask_
15742 Возвращает std::move( *this )
```

<a id="sym-1956749"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::setMipLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15745 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceLayers & VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::setMipLevel(uint32_t mipLevel_)
```

Границы Ctags · строки 15745–15749

```
15747 Записывает в mipLevel значение mipLevel_
15748 Возвращает *this
```

<a id="sym-1956750"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::setMipLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15751 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceLayers && VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::setMipLevel(uint32_t mipLevel_)
```

Границы Ctags · строки 15751–15755

```
15753 Записывает в mipLevel значение mipLevel_
15754 Возвращает std::move( *this )
```

<a id="sym-1956751"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::setBaseArrayLayer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15757 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceLayers & VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::setBaseArrayLayer(uint32_t baseArrayLayer_)
```

Границы Ctags · строки 15757–15761

```
15759 Записывает в baseArrayLayer значение baseArrayLayer_
15760 Возвращает *this
```

<a id="sym-1956752"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::setBaseArrayLayer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15763 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceLayers && VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::setBaseArrayLayer(uint32_t baseArrayLayer_)
```

Границы Ctags · строки 15763–15767

```
15765 Записывает в baseArrayLayer значение baseArrayLayer_
15766 Возвращает std::move( *this )
```

<a id="sym-1956753"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::setLayerCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15769 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceLayers & VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::setLayerCount(uint32_t layerCount_)
```

Границы Ctags · строки 15769–15773

```
15771 Записывает в layerCount значение layerCount_
15772 Возвращает *this
```

<a id="sym-1956754"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::setLayerCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15775 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageSubresourceLayers && VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::setLayerCount(uint32_t layerCount_)
```

Границы Ctags · строки 15775–15779

```
15777 Записывает в layerCount значение layerCount_
15778 Возвращает std::move( *this )
```

<a id="sym-1956755"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator VkImageSubresourceLayers const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15782 · function

```
VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator VkImageSubresourceLayers const&() const
```

Границы Ctags · строки 15782–15785

```
15784 Возвращает *reinterpret_cast<const VkImageSubresourceLayers *>( this )
```

<a id="sym-1956756"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator VkImageSubresourceLayers&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15787 · function

```
VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator VkImageSubresourceLayers&()
```

Границы Ctags · строки 15787–15790

```
15789 Возвращает *reinterpret_cast<VkImageSubresourceLayers *>( this )
```

<a id="sym-1956757"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator VkImageSubresourceLayers const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15792 · function

```
VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator VkImageSubresourceLayers const*() const
```

Границы Ctags · строки 15792–15795

```
15794 Возвращает reinterpret_cast<const VkImageSubresourceLayers *>( this )
```

<a id="sym-1956758"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator VkImageSubresourceLayers*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15797 · function

```
VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator VkImageSubresourceLayers*()
```

Границы Ctags · строки 15797–15800

```
15799 Возвращает reinterpret_cast<VkImageSubresourceLayers *>( this )
```

<a id="sym-1956759"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15803 · function

```
std::tuple<ImageAspectFlags const &,uint32_t const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::reflect() const
```

Возвращает результат std::tie с аргументами  aspectMask, mipLevel, baseArrayLayer, layerCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15803–15806

```
15805 Возвращает std::tie( aspectMask, mipLevel, baseArrayLayer, layerCount )
```

<a id="sym-1956760"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15810 · prototype

```
auto VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator <=>(ImageSubresourceLayers const &) const
```

Явное объявление · строки 15810–15810

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956761"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15812 · function

```
bool VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator ==(ImageSubresourceLayers const & rhs) const
```

AST · строки 15812–15819

```
15814 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
15815   Возвращает this->reflect() == rhs.reflect()
15816   Ветка препроцессора — # else
15817     Возвращает ( aspectMask == rhs.aspectMask ) && ( mipLevel == rhs.mipLevel ) && ( baseArrayLayer == rhs.baseArrayLayer ) && ( layerCount == rhs.layerCount )
```

<a id="sym-1956762"></a>

## VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15821 · function

```
bool VULKAN_HPP_NAMESPACE::ImageSubresourceLayers::operator !=(ImageSubresourceLayers const & rhs) const
```

AST · строки 15821–15824

```
15823 Возвращает !operator==( rhs )
```

<a id="sym-1956763"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::ImageBlit2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15851 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ImageBlit2::ImageBlit2(ImageSubresourceLayers srcSubresource_={},std::array<Offset3D,2> const & srcOffsets_={},ImageSubresourceLayers dstSubresource_={},std::array<Offset3D,2> const & dstOffsets_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 15851–15862

```
15861 Пустое тело функции.
```

<a id="sym-1956764"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::ImageBlit2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15864 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ImageBlit2::ImageBlit2(ImageBlit2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956765"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::ImageBlit2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15866 · function

```
VULKAN_HPP_NAMESPACE::ImageBlit2::ImageBlit2(VkImageBlit2 const & rhs)
```

AST · строки 15866–15866

```
15866 Инициализирует — : ImageBlit2( *reinterpret_cast<ImageBlit2 const *>( &rhs ) )
15866 Пустое тело функции.
```

<a id="sym-1956766"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15868 · prototype

```
ImageBlit2 & VULKAN_HPP_NAMESPACE::ImageBlit2::operator =(ImageBlit2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956767"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15871 · function

```
ImageBlit2 & VULKAN_HPP_NAMESPACE::ImageBlit2::operator =(VkImageBlit2 const & rhs)
```

Границы Ctags · строки 15871–15875

```
15873 Записывает в *this значение *reinterpret_cast<ImageBlit2 const *>( &rhs )
15874 Возвращает *this
```

<a id="sym-1956768"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15878 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageBlit2 & VULKAN_HPP_NAMESPACE::ImageBlit2::setPNext(const void * pNext_)
```

Границы Ctags · строки 15878–15882

```
15880 Записывает в pNext значение pNext_
15881 Возвращает *this
```

<a id="sym-1956769"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15884 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageBlit2 && VULKAN_HPP_NAMESPACE::ImageBlit2::setPNext(const void * pNext_)
```

Границы Ctags · строки 15884–15888

```
15886 Записывает в pNext значение pNext_
15887 Возвращает std::move( *this )
```

<a id="sym-1956770"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::setSrcSubresource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15890 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageBlit2 & VULKAN_HPP_NAMESPACE::ImageBlit2::setSrcSubresource(ImageSubresourceLayers const & srcSubresource_)
```

Границы Ctags · строки 15890–15894

```
15892 Записывает в srcSubresource значение srcSubresource_
15893 Возвращает *this
```

<a id="sym-1956771"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::setSrcSubresource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15896 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageBlit2 && VULKAN_HPP_NAMESPACE::ImageBlit2::setSrcSubresource(ImageSubresourceLayers const & srcSubresource_)
```

Границы Ctags · строки 15896–15900

```
15898 Записывает в srcSubresource значение srcSubresource_
15899 Возвращает std::move( *this )
```

<a id="sym-1956772"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::setSrcOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15902 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageBlit2 & VULKAN_HPP_NAMESPACE::ImageBlit2::setSrcOffsets(std::array<Offset3D,2> const & srcOffsets_)
```

Границы Ctags · строки 15902–15906

```
15904 Записывает в srcOffsets значение srcOffsets_
15905 Возвращает *this
```

<a id="sym-1956773"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::setSrcOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15908 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageBlit2 && VULKAN_HPP_NAMESPACE::ImageBlit2::setSrcOffsets(std::array<Offset3D,2> const & srcOffsets_)
```

Границы Ctags · строки 15908–15912

```
15910 Записывает в srcOffsets значение srcOffsets_
15911 Возвращает std::move( *this )
```

<a id="sym-1956774"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::setDstSubresource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15914 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageBlit2 & VULKAN_HPP_NAMESPACE::ImageBlit2::setDstSubresource(ImageSubresourceLayers const & dstSubresource_)
```

Границы Ctags · строки 15914–15918

```
15916 Записывает в dstSubresource значение dstSubresource_
15917 Возвращает *this
```

<a id="sym-1956775"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::setDstSubresource

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15920 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageBlit2 && VULKAN_HPP_NAMESPACE::ImageBlit2::setDstSubresource(ImageSubresourceLayers const & dstSubresource_)
```

Границы Ctags · строки 15920–15924

```
15922 Записывает в dstSubresource значение dstSubresource_
15923 Возвращает std::move( *this )
```

<a id="sym-1956776"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::setDstOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15926 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageBlit2 & VULKAN_HPP_NAMESPACE::ImageBlit2::setDstOffsets(std::array<Offset3D,2> const & dstOffsets_)
```

Границы Ctags · строки 15926–15930

```
15928 Записывает в dstOffsets значение dstOffsets_
15929 Возвращает *this
```

<a id="sym-1956777"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::setDstOffsets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15932 · function

```
VULKAN_HPP_CONSTEXPR_14 ImageBlit2 && VULKAN_HPP_NAMESPACE::ImageBlit2::setDstOffsets(std::array<Offset3D,2> const & dstOffsets_)
```

Границы Ctags · строки 15932–15936

```
15934 Записывает в dstOffsets значение dstOffsets_
15935 Возвращает std::move( *this )
```

<a id="sym-1956778"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::operator VkImageBlit2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15939 · function

```
VULKAN_HPP_NAMESPACE::ImageBlit2::operator VkImageBlit2 const&() const
```

Границы Ctags · строки 15939–15942

```
15941 Возвращает *reinterpret_cast<const VkImageBlit2 *>( this )
```

<a id="sym-1956779"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::operator VkImageBlit2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15944 · function

```
VULKAN_HPP_NAMESPACE::ImageBlit2::operator VkImageBlit2&()
```

Границы Ctags · строки 15944–15947

```
15946 Возвращает *reinterpret_cast<VkImageBlit2 *>( this )
```

<a id="sym-1956780"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::operator VkImageBlit2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15949 · function

```
VULKAN_HPP_NAMESPACE::ImageBlit2::operator VkImageBlit2 const*() const
```

Границы Ctags · строки 15949–15952

```
15951 Возвращает reinterpret_cast<const VkImageBlit2 *>( this )
```

<a id="sym-1956781"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::operator VkImageBlit2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15954 · function

```
VULKAN_HPP_NAMESPACE::ImageBlit2::operator VkImageBlit2*()
```

Границы Ctags · строки 15954–15957

```
15956 Возвращает reinterpret_cast<VkImageBlit2 *>( this )
```

<a id="sym-1956782"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15966 · function

```
VULKAN_HPP_NAMESPACE::ImageBlit2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, srcSubresource, srcOffsets, dstSubresource, dstOffsets . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15966–15969

```
15968 Возвращает std::tie( sType, pNext, srcSubresource, srcOffsets, dstSubresource, dstOffsets )
```

<a id="sym-1956783"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15973 · prototype

```
auto VULKAN_HPP_NAMESPACE::ImageBlit2::operator <=>(ImageBlit2 const &) const
```

Явное объявление · строки 15973–15973

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956784"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15975 · function

```
bool VULKAN_HPP_NAMESPACE::ImageBlit2::operator ==(ImageBlit2 const & rhs) const
```

AST · строки 15975–15983

```
15977 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
15978   Возвращает this->reflect() == rhs.reflect()
15979   Ветка препроцессора — # else
15980     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( srcSubresource == rhs.srcSubresource ) && ( srcOffsets == rhs.srcOffsets ) && ( dstSubresource == rhs.dstSubresource ) && ( dstOffsets == rhs.dstOffsets )
```

<a id="sym-1956785"></a>

## VULKAN_HPP_NAMESPACE::ImageBlit2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 15985 · function

```
bool VULKAN_HPP_NAMESPACE::ImageBlit2::operator !=(ImageBlit2 const & rhs) const
```

AST · строки 15985–15988

```
15987 Возвращает !operator==( rhs )
```

<a id="sym-1956786"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::BlitImageInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16025 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::BlitImageInfo2::BlitImageInfo2(Image srcImage_={},ImageLayout srcImageLayout_=ImageLayout::eUndefined,Image dstImage_={},ImageLayout dstImageLayout_=ImageLayout::eUndefined,uint32_t regionCount_={},const ImageBlit2 * pRegions_={},Filter filter_=Filter::eNearest,const void * pNext_=nullptr)
```

Границы Ctags · строки 16025–16042

```
16041 Пустое тело функции.
```

<a id="sym-1956787"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::BlitImageInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16044 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::BlitImageInfo2::BlitImageInfo2(BlitImageInfo2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956788"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::BlitImageInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16046 · function

```
VULKAN_HPP_NAMESPACE::BlitImageInfo2::BlitImageInfo2(VkBlitImageInfo2 const & rhs)
```

AST · строки 16046–16046

```
16046 Инициализирует — : BlitImageInfo2( *reinterpret_cast<BlitImageInfo2 const *>( &rhs ) )
16046 Пустое тело функции.
```

<a id="sym-1956789"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::BlitImageInfo2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16049 · function

```
VULKAN_HPP_NAMESPACE::BlitImageInfo2::BlitImageInfo2(Image srcImage_,ImageLayout srcImageLayout_,Image dstImage_,ImageLayout dstImageLayout_,ArrayProxyNoTemporaries<const ImageBlit2> const & regions_,Filter filter_=Filter::eNearest,const void * pNext_=nullptr)
```

AST · строки 16049–16065

```
16056 Инициализирует — : pNext( pNext_ ) , srcImage( srcImage_ ) , srcImageLayout( srcImageLayout_ ) , dstImage( dstImage_ ) , dstImageLayout( dstImageLayout_ ) , regionCount( static_cast<uint32_t>( regions_.size() ) ) , pRegions( regions_.data() ) , filter( filter_ )
16064 Пустое тело функции.
```

<a id="sym-1956790"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16068 · prototype

```
BlitImageInfo2 & VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator =(BlitImageInfo2 const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956791"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16071 · function

```
BlitImageInfo2 & VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator =(VkBlitImageInfo2 const & rhs)
```

Границы Ctags · строки 16071–16075

```
16073 Записывает в *this значение *reinterpret_cast<BlitImageInfo2 const *>( &rhs )
16074 Возвращает *this
```

<a id="sym-1956792"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16078 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageInfo2 & VULKAN_HPP_NAMESPACE::BlitImageInfo2::setPNext(const void * pNext_)
```

Границы Ctags · строки 16078–16082

```
16080 Записывает в pNext значение pNext_
16081 Возвращает *this
```

<a id="sym-1956793"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16084 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageInfo2 && VULKAN_HPP_NAMESPACE::BlitImageInfo2::setPNext(const void * pNext_)
```

Границы Ctags · строки 16084–16088

```
16086 Записывает в pNext значение pNext_
16087 Возвращает std::move( *this )
```

<a id="sym-1956794"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setSrcImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16090 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageInfo2 & VULKAN_HPP_NAMESPACE::BlitImageInfo2::setSrcImage(Image srcImage_)
```

Границы Ctags · строки 16090–16094

```
16092 Записывает в srcImage значение srcImage_
16093 Возвращает *this
```

<a id="sym-1956795"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setSrcImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16096 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageInfo2 && VULKAN_HPP_NAMESPACE::BlitImageInfo2::setSrcImage(Image srcImage_)
```

Границы Ctags · строки 16096–16100

```
16098 Записывает в srcImage значение srcImage_
16099 Возвращает std::move( *this )
```

<a id="sym-1956796"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setSrcImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16102 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageInfo2 & VULKAN_HPP_NAMESPACE::BlitImageInfo2::setSrcImageLayout(ImageLayout srcImageLayout_)
```

Границы Ctags · строки 16102–16106

```
16104 Записывает в srcImageLayout значение srcImageLayout_
16105 Возвращает *this
```

<a id="sym-1956797"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setSrcImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16108 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageInfo2 && VULKAN_HPP_NAMESPACE::BlitImageInfo2::setSrcImageLayout(ImageLayout srcImageLayout_)
```

Границы Ctags · строки 16108–16112

```
16110 Записывает в srcImageLayout значение srcImageLayout_
16111 Возвращает std::move( *this )
```

<a id="sym-1956798"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setDstImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16114 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageInfo2 & VULKAN_HPP_NAMESPACE::BlitImageInfo2::setDstImage(Image dstImage_)
```

Границы Ctags · строки 16114–16118

```
16116 Записывает в dstImage значение dstImage_
16117 Возвращает *this
```

<a id="sym-1956799"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setDstImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16120 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageInfo2 && VULKAN_HPP_NAMESPACE::BlitImageInfo2::setDstImage(Image dstImage_)
```

Границы Ctags · строки 16120–16124

```
16122 Записывает в dstImage значение dstImage_
16123 Возвращает std::move( *this )
```

<a id="sym-1956800"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setDstImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16126 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageInfo2 & VULKAN_HPP_NAMESPACE::BlitImageInfo2::setDstImageLayout(ImageLayout dstImageLayout_)
```

Границы Ctags · строки 16126–16130

```
16128 Записывает в dstImageLayout значение dstImageLayout_
16129 Возвращает *this
```

<a id="sym-1956801"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setDstImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16132 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageInfo2 && VULKAN_HPP_NAMESPACE::BlitImageInfo2::setDstImageLayout(ImageLayout dstImageLayout_)
```

Границы Ctags · строки 16132–16136

```
16134 Записывает в dstImageLayout значение dstImageLayout_
16135 Возвращает std::move( *this )
```

<a id="sym-1956802"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setRegionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16138 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageInfo2 & VULKAN_HPP_NAMESPACE::BlitImageInfo2::setRegionCount(uint32_t regionCount_)
```

Границы Ctags · строки 16138–16142

```
16140 Записывает в regionCount значение regionCount_
16141 Возвращает *this
```

<a id="sym-1956803"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setRegionCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16144 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageInfo2 && VULKAN_HPP_NAMESPACE::BlitImageInfo2::setRegionCount(uint32_t regionCount_)
```

Границы Ctags · строки 16144–16148

```
16146 Записывает в regionCount значение regionCount_
16147 Возвращает std::move( *this )
```

<a id="sym-1956804"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setPRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16150 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageInfo2 & VULKAN_HPP_NAMESPACE::BlitImageInfo2::setPRegions(const ImageBlit2 * pRegions_)
```

Границы Ctags · строки 16150–16154

```
16152 Записывает в pRegions значение pRegions_
16153 Возвращает *this
```

<a id="sym-1956805"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setPRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16156 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageInfo2 && VULKAN_HPP_NAMESPACE::BlitImageInfo2::setPRegions(const ImageBlit2 * pRegions_)
```

Границы Ctags · строки 16156–16160

```
16158 Записывает в pRegions значение pRegions_
16159 Возвращает std::move( *this )
```

<a id="sym-1956806"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setRegions

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16163 · function

```
BlitImageInfo2 & VULKAN_HPP_NAMESPACE::BlitImageInfo2::setRegions(ArrayProxyNoTemporaries<const ImageBlit2> const & regions_)
```

Границы Ctags · строки 16163–16168

```
16165 Записывает в regionCount значение static_cast<uint32_t>( regions_.size() )
16166 Записывает в pRegions значение regions_.data()
16167 Возвращает *this
```

<a id="sym-1956807"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setFilter

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16171 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageInfo2 & VULKAN_HPP_NAMESPACE::BlitImageInfo2::setFilter(Filter filter_)
```

Границы Ctags · строки 16171–16175

```
16173 Записывает в filter значение filter_
16174 Возвращает *this
```

<a id="sym-1956808"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::setFilter

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16177 · function

```
VULKAN_HPP_CONSTEXPR_14 BlitImageInfo2 && VULKAN_HPP_NAMESPACE::BlitImageInfo2::setFilter(Filter filter_)
```

Границы Ctags · строки 16177–16181

```
16179 Записывает в filter значение filter_
16180 Возвращает std::move( *this )
```

<a id="sym-1956809"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator VkBlitImageInfo2 const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16184 · function

```
VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator VkBlitImageInfo2 const&() const
```

Границы Ctags · строки 16184–16187

```
16186 Возвращает *reinterpret_cast<const VkBlitImageInfo2 *>( this )
```

<a id="sym-1956810"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator VkBlitImageInfo2&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16189 · function

```
VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator VkBlitImageInfo2&()
```

Границы Ctags · строки 16189–16192

```
16191 Возвращает *reinterpret_cast<VkBlitImageInfo2 *>( this )
```

<a id="sym-1956811"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator VkBlitImageInfo2 const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16194 · function

```
VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator VkBlitImageInfo2 const*() const
```

Границы Ctags · строки 16194–16197

```
16196 Возвращает reinterpret_cast<const VkBlitImageInfo2 *>( this )
```

<a id="sym-1956812"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator VkBlitImageInfo2*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16199 · function

```
VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator VkBlitImageInfo2*()
```

Границы Ctags · строки 16199–16202

```
16201 Возвращает reinterpret_cast<VkBlitImageInfo2 *>( this )
```

<a id="sym-1956813"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16214 · function

```
VULKAN_HPP_NAMESPACE::BlitImageInfo2::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, srcImage, srcImageLayout, dstImage, dstImageLayout, regionCount, pRegions, filter . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16214–16217

```
16216 Возвращает std::tie( sType, pNext, srcImage, srcImageLayout, dstImage, dstImageLayout, regionCount, pRegions, filter )
```

<a id="sym-1956814"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16221 · prototype

```
auto VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator <=>(BlitImageInfo2 const &) const
```

Явное объявление · строки 16221–16221

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956815"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16223 · function

```
bool VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator ==(BlitImageInfo2 const & rhs) const
```

AST · строки 16223–16232

```
16225 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
16226   Возвращает this->reflect() == rhs.reflect()
16227   Ветка препроцессора — # else
16228     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( srcImage == rhs.srcImage ) && ( srcImageLayout == rhs.srcImageLayout ) && ( dstImage == rhs.dstImage ) && ( dstImageLayout == rhs.dstImageLayout ) && ( regionCount == rhs.regionCount ) && ( pRegions == rhs.pRegions ) && ( filter == rhs.filter )
```

<a id="sym-1956816"></a>

## VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16234 · function

```
bool VULKAN_HPP_NAMESPACE::BlitImageInfo2::operator !=(BlitImageInfo2 const & rhs) const
```

AST · строки 16234–16237

```
16236 Возвращает !operator==( rhs )
```

<a id="sym-1956817"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::BufferCaptureDescriptorDataInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16278 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::BufferCaptureDescriptorDataInfoEXT(Buffer buffer_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 16278–16282

```
16281 Пустое тело функции.
```

<a id="sym-1956818"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::BufferCaptureDescriptorDataInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16284 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::BufferCaptureDescriptorDataInfoEXT(BufferCaptureDescriptorDataInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956819"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::BufferCaptureDescriptorDataInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16286 · function

```
VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::BufferCaptureDescriptorDataInfoEXT(VkBufferCaptureDescriptorDataInfoEXT const & rhs)
```

AST · строки 16286–16289

```
16287 Инициализирует — : BufferCaptureDescriptorDataInfoEXT( *reinterpret_cast<BufferCaptureDescriptorDataInfoEXT const *>( &rhs ) )
16288 Пустое тело функции.
```

<a id="sym-1956820"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16291 · prototype

```
BufferCaptureDescriptorDataInfoEXT & VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator =(BufferCaptureDescriptorDataInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956821"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16294 · function

```
BufferCaptureDescriptorDataInfoEXT & VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator =(VkBufferCaptureDescriptorDataInfoEXT const & rhs)
```

Границы Ctags · строки 16294–16298

```
16296 Записывает в *this значение *reinterpret_cast<BufferCaptureDescriptorDataInfoEXT const *>( &rhs )
16297 Возвращает *this
```

<a id="sym-1956822"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16301 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCaptureDescriptorDataInfoEXT & VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 16301–16305

```
16303 Записывает в pNext значение pNext_
16304 Возвращает *this
```

<a id="sym-1956823"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16307 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCaptureDescriptorDataInfoEXT && VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 16307–16311

```
16309 Записывает в pNext значение pNext_
16310 Возвращает std::move( *this )
```

<a id="sym-1956824"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16313 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCaptureDescriptorDataInfoEXT & VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 16313–16317

```
16315 Записывает в buffer значение buffer_
16316 Возвращает *this
```

<a id="sym-1956825"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::setBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16319 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCaptureDescriptorDataInfoEXT && VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::setBuffer(Buffer buffer_)
```

Границы Ctags · строки 16319–16323

```
16321 Записывает в buffer значение buffer_
16322 Возвращает std::move( *this )
```

<a id="sym-1956826"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator VkBufferCaptureDescriptorDataInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16326 · function

```
VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator VkBufferCaptureDescriptorDataInfoEXT const&() const
```

Границы Ctags · строки 16326–16329

```
16328 Возвращает *reinterpret_cast<const VkBufferCaptureDescriptorDataInfoEXT *>( this )
```

<a id="sym-1956827"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator VkBufferCaptureDescriptorDataInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16331 · function

```
VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator VkBufferCaptureDescriptorDataInfoEXT&()
```

Границы Ctags · строки 16331–16334

```
16333 Возвращает *reinterpret_cast<VkBufferCaptureDescriptorDataInfoEXT *>( this )
```

<a id="sym-1956828"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator VkBufferCaptureDescriptorDataInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16336 · function

```
VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator VkBufferCaptureDescriptorDataInfoEXT const*() const
```

Границы Ctags · строки 16336–16339

```
16338 Возвращает reinterpret_cast<const VkBufferCaptureDescriptorDataInfoEXT *>( this )
```

<a id="sym-1956829"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator VkBufferCaptureDescriptorDataInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16341 · function

```
VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator VkBufferCaptureDescriptorDataInfoEXT*()
```

Границы Ctags · строки 16341–16344

```
16343 Возвращает reinterpret_cast<VkBufferCaptureDescriptorDataInfoEXT *>( this )
```

<a id="sym-1956830"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16347 · function

```
std::tuple<StructureType const &,const void * const &,Buffer const &> VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, buffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16347–16350

```
16349 Возвращает std::tie( sType, pNext, buffer )
```

<a id="sym-1956831"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16354 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator <=>(BufferCaptureDescriptorDataInfoEXT const &) const
```

Явное объявление · строки 16354–16354

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956832"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16356 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator ==(BufferCaptureDescriptorDataInfoEXT const & rhs) const
```

AST · строки 16356–16363

```
16358 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
16359   Возвращает this->reflect() == rhs.reflect()
16360   Ветка препроцессора — # else
16361     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( buffer == rhs.buffer )
```

<a id="sym-1956833"></a>

## VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16365 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCaptureDescriptorDataInfoEXT::operator !=(BufferCaptureDescriptorDataInfoEXT const & rhs) const
```

AST · строки 16365–16368

```
16367 Возвращает !operator==( rhs )
```

<a id="sym-1956834"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::BufferCollectionBufferCreateInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16402 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::BufferCollectionBufferCreateInfoFUCHSIA(BufferCollectionFUCHSIA collection_={},uint32_t index_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 16402–16409

```
16408 Пустое тело функции.
```

<a id="sym-1956835"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::BufferCollectionBufferCreateInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16411 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::BufferCollectionBufferCreateInfoFUCHSIA(BufferCollectionBufferCreateInfoFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956836"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::BufferCollectionBufferCreateInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16413 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::BufferCollectionBufferCreateInfoFUCHSIA(VkBufferCollectionBufferCreateInfoFUCHSIA const & rhs)
```

AST · строки 16413–16416

```
16414 Инициализирует — : BufferCollectionBufferCreateInfoFUCHSIA( *reinterpret_cast<BufferCollectionBufferCreateInfoFUCHSIA const *>( &rhs ) )
16415 Пустое тело функции.
```

<a id="sym-1956837"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16418 · prototype

```
BufferCollectionBufferCreateInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator =(BufferCollectionBufferCreateInfoFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956838"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16421 · function

```
BufferCollectionBufferCreateInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator =(VkBufferCollectionBufferCreateInfoFUCHSIA const & rhs)
```

Границы Ctags · строки 16421–16425

```
16423 Записывает в *this значение *reinterpret_cast<BufferCollectionBufferCreateInfoFUCHSIA const *>( &rhs )
16424 Возвращает *this
```

<a id="sym-1956839"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16428 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionBufferCreateInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 16428–16432

```
16430 Записывает в pNext значение pNext_
16431 Возвращает *this
```

<a id="sym-1956840"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16434 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionBufferCreateInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 16434–16438

```
16436 Записывает в pNext значение pNext_
16437 Возвращает std::move( *this )
```

<a id="sym-1956841"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::setCollection

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16440 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionBufferCreateInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::setCollection(BufferCollectionFUCHSIA collection_)
```

Границы Ctags · строки 16440–16444

```
16442 Записывает в collection значение collection_
16443 Возвращает *this
```

<a id="sym-1956842"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::setCollection

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16446 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionBufferCreateInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::setCollection(BufferCollectionFUCHSIA collection_)
```

Границы Ctags · строки 16446–16450

```
16448 Записывает в collection значение collection_
16449 Возвращает std::move( *this )
```

<a id="sym-1956843"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::setIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16452 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionBufferCreateInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::setIndex(uint32_t index_)
```

Границы Ctags · строки 16452–16456

```
16454 Записывает в index значение index_
16455 Возвращает *this
```

<a id="sym-1956844"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::setIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16458 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionBufferCreateInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::setIndex(uint32_t index_)
```

Границы Ctags · строки 16458–16462

```
16460 Записывает в index значение index_
16461 Возвращает std::move( *this )
```

<a id="sym-1956845"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator VkBufferCollectionBufferCreateInfoFUCHSIA const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16465 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator VkBufferCollectionBufferCreateInfoFUCHSIA const&() const
```

Границы Ctags · строки 16465–16468

```
16467 Возвращает *reinterpret_cast<const VkBufferCollectionBufferCreateInfoFUCHSIA *>( this )
```

<a id="sym-1956846"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator VkBufferCollectionBufferCreateInfoFUCHSIA&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16470 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator VkBufferCollectionBufferCreateInfoFUCHSIA&()
```

Границы Ctags · строки 16470–16473

```
16472 Возвращает *reinterpret_cast<VkBufferCollectionBufferCreateInfoFUCHSIA *>( this )
```

<a id="sym-1956847"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator VkBufferCollectionBufferCreateInfoFUCHSIA const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16475 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator VkBufferCollectionBufferCreateInfoFUCHSIA const*() const
```

Границы Ctags · строки 16475–16478

```
16477 Возвращает reinterpret_cast<const VkBufferCollectionBufferCreateInfoFUCHSIA *>( this )
```

<a id="sym-1956848"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator VkBufferCollectionBufferCreateInfoFUCHSIA*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16480 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator VkBufferCollectionBufferCreateInfoFUCHSIA*()
```

Границы Ctags · строки 16480–16483

```
16482 Возвращает reinterpret_cast<VkBufferCollectionBufferCreateInfoFUCHSIA *>( this )
```

<a id="sym-1956849"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16486 · function

```
std::tuple<StructureType const &,const void * const &,BufferCollectionFUCHSIA const &,uint32_t const &> VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, collection, index . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16486–16489

```
16488 Возвращает std::tie( sType, pNext, collection, index )
```

<a id="sym-1956850"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16493 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator <=>(BufferCollectionBufferCreateInfoFUCHSIA const &) const
```

Явное объявление · строки 16493–16493

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956851"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16495 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator ==(BufferCollectionBufferCreateInfoFUCHSIA const & rhs) const
```

AST · строки 16495–16502

```
16497 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
16498   Возвращает this->reflect() == rhs.reflect()
16499   Ветка препроцессора — # else
16500     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( collection == rhs.collection ) && ( index == rhs.index )
```

<a id="sym-1956852"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16504 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCollectionBufferCreateInfoFUCHSIA::operator !=(BufferCollectionBufferCreateInfoFUCHSIA const & rhs) const
```

AST · строки 16504–16507

```
16506 Возвращает !operator==( rhs )
```

<a id="sym-1956853"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::BufferCollectionConstraintsInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16543 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::BufferCollectionConstraintsInfoFUCHSIA(uint32_t minBufferCount_={},uint32_t maxBufferCount_={},uint32_t minBufferCountForCamping_={},uint32_t minBufferCountForDedicatedSlack_={},uint32_t minBufferCountForSharedSlack_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 16543–16556

```
16555 Пустое тело функции.
```

<a id="sym-1956854"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::BufferCollectionConstraintsInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16558 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::BufferCollectionConstraintsInfoFUCHSIA(BufferCollectionConstraintsInfoFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956855"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::BufferCollectionConstraintsInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16560 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::BufferCollectionConstraintsInfoFUCHSIA(VkBufferCollectionConstraintsInfoFUCHSIA const & rhs)
```

AST · строки 16560–16563

```
16561 Инициализирует — : BufferCollectionConstraintsInfoFUCHSIA( *reinterpret_cast<BufferCollectionConstraintsInfoFUCHSIA const *>( &rhs ) )
16562 Пустое тело функции.
```

<a id="sym-1956856"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16565 · prototype

```
BufferCollectionConstraintsInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator =(BufferCollectionConstraintsInfoFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956857"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16568 · function

```
BufferCollectionConstraintsInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator =(VkBufferCollectionConstraintsInfoFUCHSIA const & rhs)
```

Границы Ctags · строки 16568–16572

```
16570 Записывает в *this значение *reinterpret_cast<BufferCollectionConstraintsInfoFUCHSIA const *>( &rhs )
16571 Возвращает *this
```

<a id="sym-1956858"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16575 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionConstraintsInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 16575–16579

```
16577 Записывает в pNext значение pNext_
16578 Возвращает *this
```

<a id="sym-1956859"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16581 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionConstraintsInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 16581–16585

```
16583 Записывает в pNext значение pNext_
16584 Возвращает std::move( *this )
```

<a id="sym-1956860"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMinBufferCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16587 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionConstraintsInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMinBufferCount(uint32_t minBufferCount_)
```

Границы Ctags · строки 16587–16591

```
16589 Записывает в minBufferCount значение minBufferCount_
16590 Возвращает *this
```

<a id="sym-1956861"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMinBufferCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16593 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionConstraintsInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMinBufferCount(uint32_t minBufferCount_)
```

Границы Ctags · строки 16593–16597

```
16595 Записывает в minBufferCount значение minBufferCount_
16596 Возвращает std::move( *this )
```

<a id="sym-1956862"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMaxBufferCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16599 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionConstraintsInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMaxBufferCount(uint32_t maxBufferCount_)
```

Границы Ctags · строки 16599–16603

```
16601 Записывает в maxBufferCount значение maxBufferCount_
16602 Возвращает *this
```

<a id="sym-1956863"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMaxBufferCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16605 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionConstraintsInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMaxBufferCount(uint32_t maxBufferCount_)
```

Границы Ctags · строки 16605–16609

```
16607 Записывает в maxBufferCount значение maxBufferCount_
16608 Возвращает std::move( *this )
```

<a id="sym-1956864"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMinBufferCountForCamping

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16611 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionConstraintsInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMinBufferCountForCamping(uint32_t minBufferCountForCamping_)
```

Границы Ctags · строки 16611–16615

```
16613 Записывает в minBufferCountForCamping значение minBufferCountForCamping_
16614 Возвращает *this
```

<a id="sym-1956865"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMinBufferCountForCamping

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16617 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionConstraintsInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMinBufferCountForCamping(uint32_t minBufferCountForCamping_)
```

Границы Ctags · строки 16617–16621

```
16619 Записывает в minBufferCountForCamping значение minBufferCountForCamping_
16620 Возвращает std::move( *this )
```

<a id="sym-1956866"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMinBufferCountForDedicatedSlack

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16623 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionConstraintsInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMinBufferCountForDedicatedSlack(uint32_t minBufferCountForDedicatedSlack_)
```

Границы Ctags · строки 16623–16628

```
16626 Записывает в minBufferCountForDedicatedSlack значение minBufferCountForDedicatedSlack_
16627 Возвращает *this
```

<a id="sym-1956867"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMinBufferCountForDedicatedSlack

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16630 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionConstraintsInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMinBufferCountForDedicatedSlack(uint32_t minBufferCountForDedicatedSlack_)
```

Границы Ctags · строки 16630–16635

```
16633 Записывает в minBufferCountForDedicatedSlack значение minBufferCountForDedicatedSlack_
16634 Возвращает std::move( *this )
```

<a id="sym-1956868"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMinBufferCountForSharedSlack

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16637 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionConstraintsInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMinBufferCountForSharedSlack(uint32_t minBufferCountForSharedSlack_)
```

Границы Ctags · строки 16637–16642

```
16640 Записывает в minBufferCountForSharedSlack значение minBufferCountForSharedSlack_
16641 Возвращает *this
```

<a id="sym-1956869"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMinBufferCountForSharedSlack

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16644 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionConstraintsInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::setMinBufferCountForSharedSlack(uint32_t minBufferCountForSharedSlack_)
```

Границы Ctags · строки 16644–16649

```
16647 Записывает в minBufferCountForSharedSlack значение minBufferCountForSharedSlack_
16648 Возвращает std::move( *this )
```

<a id="sym-1956870"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator VkBufferCollectionConstraintsInfoFUCHSIA const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16652 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator VkBufferCollectionConstraintsInfoFUCHSIA const&() const
```

Границы Ctags · строки 16652–16655

```
16654 Возвращает *reinterpret_cast<const VkBufferCollectionConstraintsInfoFUCHSIA *>( this )
```

<a id="sym-1956871"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator VkBufferCollectionConstraintsInfoFUCHSIA&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16657 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator VkBufferCollectionConstraintsInfoFUCHSIA&()
```

Границы Ctags · строки 16657–16660

```
16659 Возвращает *reinterpret_cast<VkBufferCollectionConstraintsInfoFUCHSIA *>( this )
```

<a id="sym-1956872"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator VkBufferCollectionConstraintsInfoFUCHSIA const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16662 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator VkBufferCollectionConstraintsInfoFUCHSIA const*() const
```

Границы Ctags · строки 16662–16665

```
16664 Возвращает reinterpret_cast<const VkBufferCollectionConstraintsInfoFUCHSIA *>( this )
```

<a id="sym-1956873"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator VkBufferCollectionConstraintsInfoFUCHSIA*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16667 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator VkBufferCollectionConstraintsInfoFUCHSIA*()
```

Границы Ctags · строки 16667–16670

```
16669 Возвращает reinterpret_cast<VkBufferCollectionConstraintsInfoFUCHSIA *>( this )
```

<a id="sym-1956874"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16674 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, minBufferCount, maxBufferCount, minBufferCountForCamping, minBufferCountForDedicatedSlack, minBufferCountForSharedSlack . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16674–16677

```
16676 Возвращает std::tie( sType, pNext, minBufferCount, maxBufferCount, minBufferCountForCamping, minBufferCountForDedicatedSlack, minBufferCountForSharedSlack )
```

<a id="sym-1956875"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16681 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator <=>(BufferCollectionConstraintsInfoFUCHSIA const &) const
```

Явное объявление · строки 16681–16681

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956876"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16683 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator ==(BufferCollectionConstraintsInfoFUCHSIA const & rhs) const
```

AST · строки 16683–16692

```
16685 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
16686   Возвращает this->reflect() == rhs.reflect()
16687   Ветка препроцессора — # else
16688     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( minBufferCount == rhs.minBufferCount ) && ( maxBufferCount == rhs.maxBufferCount ) && ( minBufferCountForCamping == rhs.minBufferCountForCamping ) && ( minBufferCountForDedicatedSlack == rhs.minBufferCountForDedicatedSlack ) && ( minBufferCountForSharedSlack == rhs.minBufferCountForSharedSlack )
```

<a id="sym-1956877"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16694 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCollectionConstraintsInfoFUCHSIA::operator !=(BufferCollectionConstraintsInfoFUCHSIA const & rhs) const
```

AST · строки 16694–16697

```
16696 Возвращает !operator==( rhs )
```

<a id="sym-1956878"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::BufferCollectionCreateInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16736 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::BufferCollectionCreateInfoFUCHSIA(zx_handle_t collectionToken_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 16736–16740

```
16739 Пустое тело функции.
```

<a id="sym-1956879"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::BufferCollectionCreateInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16742 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::BufferCollectionCreateInfoFUCHSIA(BufferCollectionCreateInfoFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956880"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::BufferCollectionCreateInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16744 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::BufferCollectionCreateInfoFUCHSIA(VkBufferCollectionCreateInfoFUCHSIA const & rhs)
```

AST · строки 16744–16747

```
16745 Инициализирует — : BufferCollectionCreateInfoFUCHSIA( *reinterpret_cast<BufferCollectionCreateInfoFUCHSIA const *>( &rhs ) )
16746 Пустое тело функции.
```

<a id="sym-1956881"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16749 · prototype

```
BufferCollectionCreateInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator =(BufferCollectionCreateInfoFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956882"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16752 · function

```
BufferCollectionCreateInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator =(VkBufferCollectionCreateInfoFUCHSIA const & rhs)
```

Границы Ctags · строки 16752–16756

```
16754 Записывает в *this значение *reinterpret_cast<BufferCollectionCreateInfoFUCHSIA const *>( &rhs )
16755 Возвращает *this
```

<a id="sym-1956883"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16759 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionCreateInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 16759–16763

```
16761 Записывает в pNext значение pNext_
16762 Возвращает *this
```

<a id="sym-1956884"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16765 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionCreateInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 16765–16769

```
16767 Записывает в pNext значение pNext_
16768 Возвращает std::move( *this )
```

<a id="sym-1956885"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::setCollectionToken

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16771 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionCreateInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::setCollectionToken(zx_handle_t collectionToken_)
```

Границы Ctags · строки 16771–16775

```
16773 Записывает в collectionToken значение collectionToken_
16774 Возвращает *this
```

<a id="sym-1956886"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::setCollectionToken

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16777 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionCreateInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::setCollectionToken(zx_handle_t collectionToken_)
```

Границы Ctags · строки 16777–16781

```
16779 Записывает в collectionToken значение collectionToken_
16780 Возвращает std::move( *this )
```

<a id="sym-1956887"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator VkBufferCollectionCreateInfoFUCHSIA const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16784 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator VkBufferCollectionCreateInfoFUCHSIA const&() const
```

Границы Ctags · строки 16784–16787

```
16786 Возвращает *reinterpret_cast<const VkBufferCollectionCreateInfoFUCHSIA *>( this )
```

<a id="sym-1956888"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator VkBufferCollectionCreateInfoFUCHSIA&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16789 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator VkBufferCollectionCreateInfoFUCHSIA&()
```

Границы Ctags · строки 16789–16792

```
16791 Возвращает *reinterpret_cast<VkBufferCollectionCreateInfoFUCHSIA *>( this )
```

<a id="sym-1956889"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator VkBufferCollectionCreateInfoFUCHSIA const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16794 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator VkBufferCollectionCreateInfoFUCHSIA const*() const
```

Границы Ctags · строки 16794–16797

```
16796 Возвращает reinterpret_cast<const VkBufferCollectionCreateInfoFUCHSIA *>( this )
```

<a id="sym-1956890"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator VkBufferCollectionCreateInfoFUCHSIA*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16799 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator VkBufferCollectionCreateInfoFUCHSIA*()
```

Границы Ctags · строки 16799–16802

```
16801 Возвращает reinterpret_cast<VkBufferCollectionCreateInfoFUCHSIA *>( this )
```

<a id="sym-1956891"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16805 · function

```
std::tuple<StructureType const &,const void * const &,zx_handle_t const &> VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, collectionToken . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16805–16808

```
16807 Возвращает std::tie( sType, pNext, collectionToken )
```

<a id="sym-1956892"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16812 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator <=>(BufferCollectionCreateInfoFUCHSIA const & rhs) const
```

AST · строки 16812–16822

```
16814 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
16815   Возвращает cmp
16816 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
16817   Возвращает cmp
16818 Если ( auto cmp = memcmp( &collectionToken, &rhs.collectionToken, sizeof( zx_handle_t ) ); cmp != 0 )
16819   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
16821 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1956893"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16825 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator ==(BufferCollectionCreateInfoFUCHSIA const & rhs) const
```

AST · строки 16825–16828

```
16827 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memcmp( &collectionToken, &rhs.collectionToken, sizeof( zx_handle_t ) ) == 0 )
```

<a id="sym-1956894"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16830 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCollectionCreateInfoFUCHSIA::operator !=(BufferCollectionCreateInfoFUCHSIA const & rhs) const
```

AST · строки 16830–16833

```
16832 Возвращает !operator==( rhs )
```

<a id="sym-1956895"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::BufferCollectionImageCreateInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16867 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::BufferCollectionImageCreateInfoFUCHSIA(BufferCollectionFUCHSIA collection_={},uint32_t index_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 16867–16874

```
16873 Пустое тело функции.
```

<a id="sym-1956896"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::BufferCollectionImageCreateInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16876 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::BufferCollectionImageCreateInfoFUCHSIA(BufferCollectionImageCreateInfoFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956897"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::BufferCollectionImageCreateInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16878 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::BufferCollectionImageCreateInfoFUCHSIA(VkBufferCollectionImageCreateInfoFUCHSIA const & rhs)
```

AST · строки 16878–16881

```
16879 Инициализирует — : BufferCollectionImageCreateInfoFUCHSIA( *reinterpret_cast<BufferCollectionImageCreateInfoFUCHSIA const *>( &rhs ) )
16880 Пустое тело функции.
```

<a id="sym-1956898"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16883 · prototype

```
BufferCollectionImageCreateInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator =(BufferCollectionImageCreateInfoFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956899"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16886 · function

```
BufferCollectionImageCreateInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator =(VkBufferCollectionImageCreateInfoFUCHSIA const & rhs)
```

Границы Ctags · строки 16886–16890

```
16888 Записывает в *this значение *reinterpret_cast<BufferCollectionImageCreateInfoFUCHSIA const *>( &rhs )
16889 Возвращает *this
```

<a id="sym-1956900"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16893 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionImageCreateInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 16893–16897

```
16895 Записывает в pNext значение pNext_
16896 Возвращает *this
```

<a id="sym-1956901"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16899 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionImageCreateInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 16899–16903

```
16901 Записывает в pNext значение pNext_
16902 Возвращает std::move( *this )
```

<a id="sym-1956902"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::setCollection

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16905 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionImageCreateInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::setCollection(BufferCollectionFUCHSIA collection_)
```

Границы Ctags · строки 16905–16909

```
16907 Записывает в collection значение collection_
16908 Возвращает *this
```

<a id="sym-1956903"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::setCollection

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16911 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionImageCreateInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::setCollection(BufferCollectionFUCHSIA collection_)
```

Границы Ctags · строки 16911–16915

```
16913 Записывает в collection значение collection_
16914 Возвращает std::move( *this )
```

<a id="sym-1956904"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::setIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16917 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionImageCreateInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::setIndex(uint32_t index_)
```

Границы Ctags · строки 16917–16921

```
16919 Записывает в index значение index_
16920 Возвращает *this
```

<a id="sym-1956905"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::setIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16923 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCollectionImageCreateInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::setIndex(uint32_t index_)
```

Границы Ctags · строки 16923–16927

```
16925 Записывает в index значение index_
16926 Возвращает std::move( *this )
```

<a id="sym-1956906"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator VkBufferCollectionImageCreateInfoFUCHSIA const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16930 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator VkBufferCollectionImageCreateInfoFUCHSIA const&() const
```

Границы Ctags · строки 16930–16933

```
16932 Возвращает *reinterpret_cast<const VkBufferCollectionImageCreateInfoFUCHSIA *>( this )
```

<a id="sym-1956907"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator VkBufferCollectionImageCreateInfoFUCHSIA&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16935 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator VkBufferCollectionImageCreateInfoFUCHSIA&()
```

Границы Ctags · строки 16935–16938

```
16937 Возвращает *reinterpret_cast<VkBufferCollectionImageCreateInfoFUCHSIA *>( this )
```

<a id="sym-1956908"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator VkBufferCollectionImageCreateInfoFUCHSIA const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16940 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator VkBufferCollectionImageCreateInfoFUCHSIA const*() const
```

Границы Ctags · строки 16940–16943

```
16942 Возвращает reinterpret_cast<const VkBufferCollectionImageCreateInfoFUCHSIA *>( this )
```

<a id="sym-1956909"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator VkBufferCollectionImageCreateInfoFUCHSIA*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16945 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator VkBufferCollectionImageCreateInfoFUCHSIA*()
```

Границы Ctags · строки 16945–16948

```
16947 Возвращает reinterpret_cast<VkBufferCollectionImageCreateInfoFUCHSIA *>( this )
```

<a id="sym-1956910"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16951 · function

```
std::tuple<StructureType const &,const void * const &,BufferCollectionFUCHSIA const &,uint32_t const &> VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, collection, index . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16951–16954

```
16953 Возвращает std::tie( sType, pNext, collection, index )
```

<a id="sym-1956911"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16958 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator <=>(BufferCollectionImageCreateInfoFUCHSIA const &) const
```

Явное объявление · строки 16958–16958

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956912"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16960 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator ==(BufferCollectionImageCreateInfoFUCHSIA const & rhs) const
```

AST · строки 16960–16967

```
16962 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
16963   Возвращает this->reflect() == rhs.reflect()
16964   Ветка препроцессора — # else
16965     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( collection == rhs.collection ) && ( index == rhs.index )
```

<a id="sym-1956913"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 16969 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCollectionImageCreateInfoFUCHSIA::operator !=(BufferCollectionImageCreateInfoFUCHSIA const & rhs) const
```

AST · строки 16969–16972

```
16971 Возвращает !operator==( rhs )
```

<a id="sym-1956914"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::SysmemColorSpaceFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17007 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::SysmemColorSpaceFUCHSIA(uint32_t colorSpace_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 17007–17011

```
17010 Пустое тело функции.
```

<a id="sym-1956915"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::SysmemColorSpaceFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17013 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::SysmemColorSpaceFUCHSIA(SysmemColorSpaceFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956916"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::SysmemColorSpaceFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17015 · function

```
VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::SysmemColorSpaceFUCHSIA(VkSysmemColorSpaceFUCHSIA const & rhs)
```

AST · строки 17015–17018

```
17016 Инициализирует — : SysmemColorSpaceFUCHSIA( *reinterpret_cast<SysmemColorSpaceFUCHSIA const *>( &rhs ) )
17017 Пустое тело функции.
```

<a id="sym-1956917"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17020 · prototype

```
SysmemColorSpaceFUCHSIA & VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator =(SysmemColorSpaceFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956918"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17023 · function

```
SysmemColorSpaceFUCHSIA & VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator =(VkSysmemColorSpaceFUCHSIA const & rhs)
```

Границы Ctags · строки 17023–17027

```
17025 Записывает в *this значение *reinterpret_cast<SysmemColorSpaceFUCHSIA const *>( &rhs )
17026 Возвращает *this
```

<a id="sym-1956919"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17030 · function

```
VULKAN_HPP_CONSTEXPR_14 SysmemColorSpaceFUCHSIA & VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 17030–17034

```
17032 Записывает в pNext значение pNext_
17033 Возвращает *this
```

<a id="sym-1956920"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17036 · function

```
VULKAN_HPP_CONSTEXPR_14 SysmemColorSpaceFUCHSIA && VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 17036–17040

```
17038 Записывает в pNext значение pNext_
17039 Возвращает std::move( *this )
```

<a id="sym-1956921"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::setColorSpace

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17042 · function

```
VULKAN_HPP_CONSTEXPR_14 SysmemColorSpaceFUCHSIA & VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::setColorSpace(uint32_t colorSpace_)
```

Границы Ctags · строки 17042–17046

```
17044 Записывает в colorSpace значение colorSpace_
17045 Возвращает *this
```

<a id="sym-1956922"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::setColorSpace

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17048 · function

```
VULKAN_HPP_CONSTEXPR_14 SysmemColorSpaceFUCHSIA && VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::setColorSpace(uint32_t colorSpace_)
```

Границы Ctags · строки 17048–17052

```
17050 Записывает в colorSpace значение colorSpace_
17051 Возвращает std::move( *this )
```

<a id="sym-1956923"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator VkSysmemColorSpaceFUCHSIA const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17055 · function

```
VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator VkSysmemColorSpaceFUCHSIA const&() const
```

Границы Ctags · строки 17055–17058

```
17057 Возвращает *reinterpret_cast<const VkSysmemColorSpaceFUCHSIA *>( this )
```

<a id="sym-1956924"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator VkSysmemColorSpaceFUCHSIA&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17060 · function

```
VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator VkSysmemColorSpaceFUCHSIA&()
```

Границы Ctags · строки 17060–17063

```
17062 Возвращает *reinterpret_cast<VkSysmemColorSpaceFUCHSIA *>( this )
```

<a id="sym-1956925"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator VkSysmemColorSpaceFUCHSIA const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17065 · function

```
VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator VkSysmemColorSpaceFUCHSIA const*() const
```

Границы Ctags · строки 17065–17068

```
17067 Возвращает reinterpret_cast<const VkSysmemColorSpaceFUCHSIA *>( this )
```

<a id="sym-1956926"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator VkSysmemColorSpaceFUCHSIA*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17070 · function

```
VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator VkSysmemColorSpaceFUCHSIA*()
```

Границы Ctags · строки 17070–17073

```
17072 Возвращает reinterpret_cast<VkSysmemColorSpaceFUCHSIA *>( this )
```

<a id="sym-1956927"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17076 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, colorSpace . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17076–17079

```
17078 Возвращает std::tie( sType, pNext, colorSpace )
```

<a id="sym-1956928"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17083 · prototype

```
auto VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator <=>(SysmemColorSpaceFUCHSIA const &) const
```

Явное объявление · строки 17083–17083

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956929"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17085 · function

```
bool VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator ==(SysmemColorSpaceFUCHSIA const & rhs) const
```

AST · строки 17085–17092

```
17087 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
17088   Возвращает this->reflect() == rhs.reflect()
17089   Ветка препроцессора — # else
17090     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( colorSpace == rhs.colorSpace )
```

<a id="sym-1956930"></a>

## VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17094 · function

```
bool VULKAN_HPP_NAMESPACE::SysmemColorSpaceFUCHSIA::operator !=(SysmemColorSpaceFUCHSIA const & rhs) const
```

AST · строки 17094–17097

```
17096 Возвращает !operator==( rhs )
```

<a id="sym-1956931"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::BufferCollectionPropertiesFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17132 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::BufferCollectionPropertiesFUCHSIA(uint32_t memoryTypeBits_={},uint32_t bufferCount_={},uint32_t createInfoIndex_={},uint64_t sysmemPixelFormat_={},FormatFeatureFlags formatFeatures_={},SysmemColorSpaceFUCHSIA sysmemColorSpaceIndex_={},ComponentMapping samplerYcbcrConversionComponents_={},SamplerYcbcrModelConversion suggestedYcbcrModel_=SamplerYcbcrModelConversion::eRgbIdentity,SamplerYcbcrRange suggestedYcbcrRange_=SamplerYcbcrRange::eItuFull,ChromaLocation suggestedXChromaOffset_=ChromaLocation::eCositedEven,ChromaLocation suggestedYChromaOffset_=ChromaLocation::eCositedEven,void * pNext_=nullptr)
```

Границы Ctags · строки 17132–17157

```
17156 Пустое тело функции.
```

<a id="sym-1956932"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::BufferCollectionPropertiesFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17159 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::BufferCollectionPropertiesFUCHSIA(BufferCollectionPropertiesFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956933"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::BufferCollectionPropertiesFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17161 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::BufferCollectionPropertiesFUCHSIA(VkBufferCollectionPropertiesFUCHSIA const & rhs)
```

AST · строки 17161–17164

```
17162 Инициализирует — : BufferCollectionPropertiesFUCHSIA( *reinterpret_cast<BufferCollectionPropertiesFUCHSIA const *>( &rhs ) )
17163 Пустое тело функции.
```

<a id="sym-1956934"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17166 · prototype

```
BufferCollectionPropertiesFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator =(BufferCollectionPropertiesFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956935"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17169 · function

```
BufferCollectionPropertiesFUCHSIA & VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator =(VkBufferCollectionPropertiesFUCHSIA const & rhs)
```

Границы Ctags · строки 17169–17173

```
17171 Записывает в *this значение *reinterpret_cast<BufferCollectionPropertiesFUCHSIA const *>( &rhs )
17172 Возвращает *this
```

<a id="sym-1956936"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator VkBufferCollectionPropertiesFUCHSIA const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17175 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator VkBufferCollectionPropertiesFUCHSIA const&() const
```

Границы Ctags · строки 17175–17178

```
17177 Возвращает *reinterpret_cast<const VkBufferCollectionPropertiesFUCHSIA *>( this )
```

<a id="sym-1956937"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator VkBufferCollectionPropertiesFUCHSIA&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17180 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator VkBufferCollectionPropertiesFUCHSIA&()
```

Границы Ctags · строки 17180–17183

```
17182 Возвращает *reinterpret_cast<VkBufferCollectionPropertiesFUCHSIA *>( this )
```

<a id="sym-1956938"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator VkBufferCollectionPropertiesFUCHSIA const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17185 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator VkBufferCollectionPropertiesFUCHSIA const*() const
```

Границы Ctags · строки 17185–17188

```
17187 Возвращает reinterpret_cast<const VkBufferCollectionPropertiesFUCHSIA *>( this )
```

<a id="sym-1956939"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator VkBufferCollectionPropertiesFUCHSIA*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17190 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator VkBufferCollectionPropertiesFUCHSIA*()
```

Границы Ctags · строки 17190–17193

```
17192 Возвращает reinterpret_cast<VkBufferCollectionPropertiesFUCHSIA *>( this )
```

<a id="sym-1956940"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17209 · function

```
VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memoryTypeBits, bufferCount, createInfoIndex, sysmemPixelFormat, formatFeatures, sysmemColorSpaceIndex, samplerYcbcrConversionComponents, suggestedYcbcrModel, suggestedYcbcrRange, suggestedXChromaOffset, suggestedYChromaOffset . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17209–17224

```
17211 Возвращает std::tie( sType, pNext, memoryTypeBits, bufferCount, createInfoIndex, sysmemPixelFormat, formatFeatures, sysmemColorSpaceIndex, samplerYcbcrConversionComponents, suggestedYcbcrModel, suggestedYcbcrRange, suggestedXChromaOffset, suggestedYChromaOffset )
```

<a id="sym-1956941"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17228 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator <=>(BufferCollectionPropertiesFUCHSIA const &) const
```

Явное объявление · строки 17228–17228

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956942"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17230 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator ==(BufferCollectionPropertiesFUCHSIA const & rhs) const
```

AST · строки 17230–17241

```
17232 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
17233   Возвращает this->reflect() == rhs.reflect()
17234   Ветка препроцессора — # else
17235     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memoryTypeBits == rhs.memoryTypeBits ) && ( bufferCount == rhs.bufferCount ) && ( createInfoIndex == rhs.createInfoIndex ) && ( sysmemPixelFormat == rhs.sysmemPixelFormat ) && ( formatFeatures == rhs.formatFeatures ) && ( sysmemColorSpaceIndex == rhs.sysmemColorSpaceIndex ) && ( samplerYcbcrConversionComponents == rhs.samplerYcbcrConversionComponents ) && ( suggestedYcbcrModel == rhs.suggestedYcbcrModel ) && ( suggestedYcbcrRange == rhs.suggestedYcbcrRange ) && ( suggestedXChromaOffset == rhs.suggestedXChromaOffset ) && ( suggestedYChromaOffset == rhs.suggestedYChromaOffset )
```

<a id="sym-1956943"></a>

## VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17243 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCollectionPropertiesFUCHSIA::operator !=(BufferCollectionPropertiesFUCHSIA const & rhs) const
```

AST · строки 17243–17246

```
17245 Возвращает !operator==( rhs )
```

<a id="sym-1956944"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::BufferCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17289 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCreateInfo::BufferCreateInfo(BufferCreateFlags flags_={},DeviceSize size_={},BufferUsageFlags usage_={},SharingMode sharingMode_=SharingMode::eExclusive,uint32_t queueFamilyIndexCount_={},const uint32_t * pQueueFamilyIndices_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 17289–17304

```
17303 Пустое тело функции.
```

<a id="sym-1956945"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::BufferCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17306 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCreateInfo::BufferCreateInfo(BufferCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956946"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::BufferCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17308 · function

```
VULKAN_HPP_NAMESPACE::BufferCreateInfo::BufferCreateInfo(VkBufferCreateInfo const & rhs)
```

AST · строки 17308–17308

```
17308 Инициализирует — : BufferCreateInfo( *reinterpret_cast<BufferCreateInfo const *>( &rhs ) )
17308 Пустое тело функции.
```

<a id="sym-1956947"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::BufferCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17311 · function

```
VULKAN_HPP_NAMESPACE::BufferCreateInfo::BufferCreateInfo(BufferCreateFlags flags_,DeviceSize size_,BufferUsageFlags usage_,SharingMode sharingMode_,ArrayProxyNoTemporaries<const uint32_t> const & queueFamilyIndices_,const void * pNext_=nullptr)
```

AST · строки 17311–17325

```
17317 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , size( size_ ) , usage( usage_ ) , sharingMode( sharingMode_ ) , queueFamilyIndexCount( static_cast<uint32_t>( queueFamilyIndices_.size() ) ) , pQueueFamilyIndices( queueFamilyIndices_.data() )
17324 Пустое тело функции.
```

<a id="sym-1956948"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17328 · prototype

```
BufferCreateInfo & VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator =(BufferCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956949"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17331 · function

```
BufferCreateInfo & VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator =(VkBufferCreateInfo const & rhs)
```

Границы Ctags · строки 17331–17335

```
17333 Записывает в *this значение *reinterpret_cast<BufferCreateInfo const *>( &rhs )
17334 Возвращает *this
```

<a id="sym-1956950"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17338 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCreateInfo & VULKAN_HPP_NAMESPACE::BufferCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 17338–17342

```
17340 Записывает в pNext значение pNext_
17341 Возвращает *this
```

<a id="sym-1956951"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17344 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCreateInfo && VULKAN_HPP_NAMESPACE::BufferCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 17344–17348

```
17346 Записывает в pNext значение pNext_
17347 Возвращает std::move( *this )
```

<a id="sym-1956952"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17350 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCreateInfo & VULKAN_HPP_NAMESPACE::BufferCreateInfo::setFlags(BufferCreateFlags flags_)
```

Границы Ctags · строки 17350–17354

```
17352 Записывает в flags значение flags_
17353 Возвращает *this
```

<a id="sym-1956953"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17356 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCreateInfo && VULKAN_HPP_NAMESPACE::BufferCreateInfo::setFlags(BufferCreateFlags flags_)
```

Границы Ctags · строки 17356–17360

```
17358 Записывает в flags значение flags_
17359 Возвращает std::move( *this )
```

<a id="sym-1956954"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17362 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCreateInfo & VULKAN_HPP_NAMESPACE::BufferCreateInfo::setSize(DeviceSize size_)
```

Границы Ctags · строки 17362–17366

```
17364 Записывает в size значение size_
17365 Возвращает *this
```

<a id="sym-1956955"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::setSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17368 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCreateInfo && VULKAN_HPP_NAMESPACE::BufferCreateInfo::setSize(DeviceSize size_)
```

Границы Ctags · строки 17368–17372

```
17370 Записывает в size значение size_
17371 Возвращает std::move( *this )
```

<a id="sym-1956956"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::setUsage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17374 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCreateInfo & VULKAN_HPP_NAMESPACE::BufferCreateInfo::setUsage(BufferUsageFlags usage_)
```

Границы Ctags · строки 17374–17378

```
17376 Записывает в usage значение usage_
17377 Возвращает *this
```

<a id="sym-1956957"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::setUsage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17380 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCreateInfo && VULKAN_HPP_NAMESPACE::BufferCreateInfo::setUsage(BufferUsageFlags usage_)
```

Границы Ctags · строки 17380–17384

```
17382 Записывает в usage значение usage_
17383 Возвращает std::move( *this )
```

<a id="sym-1956958"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::setSharingMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17386 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCreateInfo & VULKAN_HPP_NAMESPACE::BufferCreateInfo::setSharingMode(SharingMode sharingMode_)
```

Границы Ctags · строки 17386–17390

```
17388 Записывает в sharingMode значение sharingMode_
17389 Возвращает *this
```

<a id="sym-1956959"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::setSharingMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17392 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCreateInfo && VULKAN_HPP_NAMESPACE::BufferCreateInfo::setSharingMode(SharingMode sharingMode_)
```

Границы Ctags · строки 17392–17396

```
17394 Записывает в sharingMode значение sharingMode_
17395 Возвращает std::move( *this )
```

<a id="sym-1956960"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::setQueueFamilyIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17398 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCreateInfo & VULKAN_HPP_NAMESPACE::BufferCreateInfo::setQueueFamilyIndexCount(uint32_t queueFamilyIndexCount_)
```

Границы Ctags · строки 17398–17402

```
17400 Записывает в queueFamilyIndexCount значение queueFamilyIndexCount_
17401 Возвращает *this
```

<a id="sym-1956961"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::setQueueFamilyIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17404 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCreateInfo && VULKAN_HPP_NAMESPACE::BufferCreateInfo::setQueueFamilyIndexCount(uint32_t queueFamilyIndexCount_)
```

Границы Ctags · строки 17404–17408

```
17406 Записывает в queueFamilyIndexCount значение queueFamilyIndexCount_
17407 Возвращает std::move( *this )
```

<a id="sym-1956962"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::setPQueueFamilyIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17410 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCreateInfo & VULKAN_HPP_NAMESPACE::BufferCreateInfo::setPQueueFamilyIndices(const uint32_t * pQueueFamilyIndices_)
```

Границы Ctags · строки 17410–17414

```
17412 Записывает в pQueueFamilyIndices значение pQueueFamilyIndices_
17413 Возвращает *this
```

<a id="sym-1956963"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::setPQueueFamilyIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17416 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCreateInfo && VULKAN_HPP_NAMESPACE::BufferCreateInfo::setPQueueFamilyIndices(const uint32_t * pQueueFamilyIndices_)
```

Границы Ctags · строки 17416–17420

```
17418 Записывает в pQueueFamilyIndices значение pQueueFamilyIndices_
17419 Возвращает std::move( *this )
```

<a id="sym-1956964"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::setQueueFamilyIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17423 · function

```
BufferCreateInfo & VULKAN_HPP_NAMESPACE::BufferCreateInfo::setQueueFamilyIndices(ArrayProxyNoTemporaries<const uint32_t> const & queueFamilyIndices_)
```

Границы Ctags · строки 17423–17428

```
17425 Записывает в queueFamilyIndexCount значение static_cast<uint32_t>( queueFamilyIndices_.size() )
17426 Записывает в pQueueFamilyIndices значение queueFamilyIndices_.data()
17427 Возвращает *this
```

<a id="sym-1956965"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator VkBufferCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17432 · function

```
VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator VkBufferCreateInfo const&() const
```

Границы Ctags · строки 17432–17435

```
17434 Возвращает *reinterpret_cast<const VkBufferCreateInfo *>( this )
```

<a id="sym-1956966"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator VkBufferCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17437 · function

```
VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator VkBufferCreateInfo&()
```

Границы Ctags · строки 17437–17440

```
17439 Возвращает *reinterpret_cast<VkBufferCreateInfo *>( this )
```

<a id="sym-1956967"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator VkBufferCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17442 · function

```
VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator VkBufferCreateInfo const*() const
```

Границы Ctags · строки 17442–17445

```
17444 Возвращает reinterpret_cast<const VkBufferCreateInfo *>( this )
```

<a id="sym-1956968"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator VkBufferCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17447 · function

```
VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator VkBufferCreateInfo*()
```

Границы Ctags · строки 17447–17450

```
17449 Возвращает reinterpret_cast<VkBufferCreateInfo *>( this )
```

<a id="sym-1956969"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17461 · function

```
VULKAN_HPP_NAMESPACE::BufferCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, size, usage, sharingMode, queueFamilyIndexCount, pQueueFamilyIndices . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17461–17464

```
17463 Возвращает std::tie( sType, pNext, flags, size, usage, sharingMode, queueFamilyIndexCount, pQueueFamilyIndices )
```

<a id="sym-1956970"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17468 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator <=>(BufferCreateInfo const &) const
```

Явное объявление · строки 17468–17468

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956971"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17470 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator ==(BufferCreateInfo const & rhs) const
```

AST · строки 17470–17478

```
17472 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
17473   Возвращает this->reflect() == rhs.reflect()
17474   Ветка препроцессора — # else
17475     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( size == rhs.size ) && ( usage == rhs.usage ) && ( sharingMode == rhs.sharingMode ) && ( queueFamilyIndexCount == rhs.queueFamilyIndexCount ) && ( pQueueFamilyIndices == rhs.pQueueFamilyIndices )
```

<a id="sym-1956972"></a>

## VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17480 · function

```
bool VULKAN_HPP_NAMESPACE::BufferCreateInfo::operator !=(BufferCreateInfo const & rhs) const
```

AST · строки 17480–17483

```
17482 Возвращает !operator==( rhs )
```

<a id="sym-1956973"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::BufferConstraintsInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17521 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::BufferConstraintsInfoFUCHSIA(BufferCreateInfo createInfo_={},FormatFeatureFlags requiredFormatFeatures_={},BufferCollectionConstraintsInfoFUCHSIA bufferCollectionConstraints_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 17521–17530

```
17529 Пустое тело функции.
```

<a id="sym-1956974"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::BufferConstraintsInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17532 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::BufferConstraintsInfoFUCHSIA(BufferConstraintsInfoFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956975"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::BufferConstraintsInfoFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17534 · function

```
VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::BufferConstraintsInfoFUCHSIA(VkBufferConstraintsInfoFUCHSIA const & rhs)
```

AST · строки 17534–17537

```
17535 Инициализирует — : BufferConstraintsInfoFUCHSIA( *reinterpret_cast<BufferConstraintsInfoFUCHSIA const *>( &rhs ) )
17536 Пустое тело функции.
```

<a id="sym-1956976"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17539 · prototype

```
BufferConstraintsInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator =(BufferConstraintsInfoFUCHSIA const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956977"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17542 · function

```
BufferConstraintsInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator =(VkBufferConstraintsInfoFUCHSIA const & rhs)
```

Границы Ctags · строки 17542–17546

```
17544 Записывает в *this значение *reinterpret_cast<BufferConstraintsInfoFUCHSIA const *>( &rhs )
17545 Возвращает *this
```

<a id="sym-1956978"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17549 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferConstraintsInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 17549–17553

```
17551 Записывает в pNext значение pNext_
17552 Возвращает *this
```

<a id="sym-1956979"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17555 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferConstraintsInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::setPNext(const void * pNext_)
```

Границы Ctags · строки 17555–17559

```
17557 Записывает в pNext значение pNext_
17558 Возвращает std::move( *this )
```

<a id="sym-1956980"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::setCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17561 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferConstraintsInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::setCreateInfo(BufferCreateInfo const & createInfo_)
```

Границы Ctags · строки 17561–17565

```
17563 Записывает в createInfo значение createInfo_
17564 Возвращает *this
```

<a id="sym-1956981"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::setCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17567 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferConstraintsInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::setCreateInfo(BufferCreateInfo const & createInfo_)
```

Границы Ctags · строки 17567–17571

```
17569 Записывает в createInfo значение createInfo_
17570 Возвращает std::move( *this )
```

<a id="sym-1956982"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::setRequiredFormatFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17573 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferConstraintsInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::setRequiredFormatFeatures(FormatFeatureFlags requiredFormatFeatures_)
```

Границы Ctags · строки 17573–17577

```
17575 Записывает в requiredFormatFeatures значение requiredFormatFeatures_
17576 Возвращает *this
```

<a id="sym-1956983"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::setRequiredFormatFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17579 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferConstraintsInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::setRequiredFormatFeatures(FormatFeatureFlags requiredFormatFeatures_)
```

Границы Ctags · строки 17579–17583

```
17581 Записывает в requiredFormatFeatures значение requiredFormatFeatures_
17582 Возвращает std::move( *this )
```

<a id="sym-1956984"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::setBufferCollectionConstraints

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17586 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferConstraintsInfoFUCHSIA & VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::setBufferCollectionConstraints(BufferCollectionConstraintsInfoFUCHSIA const & bufferCollectionConstraints_)
```

AST · строки 17586–17591

```
17589 Записывает в bufferCollectionConstraints значение bufferCollectionConstraints_
17590 Возвращает *this
```

<a id="sym-1956985"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::setBufferCollectionConstraints

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17594 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferConstraintsInfoFUCHSIA && VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::setBufferCollectionConstraints(BufferCollectionConstraintsInfoFUCHSIA const & bufferCollectionConstraints_)
```

AST · строки 17594–17599

```
17597 Записывает в bufferCollectionConstraints значение bufferCollectionConstraints_
17598 Возвращает std::move( *this )
```

<a id="sym-1956986"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator VkBufferConstraintsInfoFUCHSIA const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17602 · function

```
VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator VkBufferConstraintsInfoFUCHSIA const&() const
```

Границы Ctags · строки 17602–17605

```
17604 Возвращает *reinterpret_cast<const VkBufferConstraintsInfoFUCHSIA *>( this )
```

<a id="sym-1956987"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator VkBufferConstraintsInfoFUCHSIA&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17607 · function

```
VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator VkBufferConstraintsInfoFUCHSIA&()
```

Границы Ctags · строки 17607–17610

```
17609 Возвращает *reinterpret_cast<VkBufferConstraintsInfoFUCHSIA *>( this )
```

<a id="sym-1956988"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator VkBufferConstraintsInfoFUCHSIA const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17612 · function

```
VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator VkBufferConstraintsInfoFUCHSIA const*() const
```

Границы Ctags · строки 17612–17615

```
17614 Возвращает reinterpret_cast<const VkBufferConstraintsInfoFUCHSIA *>( this )
```

<a id="sym-1956989"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator VkBufferConstraintsInfoFUCHSIA*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17617 · function

```
VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator VkBufferConstraintsInfoFUCHSIA*()
```

Границы Ctags · строки 17617–17620

```
17619 Возвращает reinterpret_cast<VkBufferConstraintsInfoFUCHSIA *>( this )
```

<a id="sym-1956990"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17625 · function

```
std::tuple<StructureType const &,const void * const &,BufferCreateInfo const &,FormatFeatureFlags const &,BufferCollectionConstraintsInfoFUCHSIA const &> VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, createInfo, requiredFormatFeatures, bufferCollectionConstraints . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17625–17628

```
17627 Возвращает std::tie( sType, pNext, createInfo, requiredFormatFeatures, bufferCollectionConstraints )
```

<a id="sym-1956991"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17632 · prototype

```
auto VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator <=>(BufferConstraintsInfoFUCHSIA const &) const
```

Явное объявление · строки 17632–17632

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1956992"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17634 · function

```
bool VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator ==(BufferConstraintsInfoFUCHSIA const & rhs) const
```

AST · строки 17634–17642

```
17636 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
17637   Возвращает this->reflect() == rhs.reflect()
17638   Ветка препроцессора — # else
17639     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( createInfo == rhs.createInfo ) && ( requiredFormatFeatures == rhs.requiredFormatFeatures ) && ( bufferCollectionConstraints == rhs.bufferCollectionConstraints )
```

<a id="sym-1956993"></a>

## VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17644 · function

```
bool VULKAN_HPP_NAMESPACE::BufferConstraintsInfoFUCHSIA::operator !=(BufferConstraintsInfoFUCHSIA const & rhs) const
```

AST · строки 17644–17647

```
17646 Возвращает !operator==( rhs )
```

<a id="sym-1956994"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::BufferCopy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17679 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCopy::BufferCopy(DeviceSize srcOffset_={},DeviceSize dstOffset_={},DeviceSize size_={} )
```

Границы Ctags · строки 17679–17684

```
17683 Пустое тело функции.
```

<a id="sym-1956995"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::BufferCopy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17686 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::BufferCopy::BufferCopy(BufferCopy const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956996"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::BufferCopy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17688 · function

```
VULKAN_HPP_NAMESPACE::BufferCopy::BufferCopy(VkBufferCopy const & rhs)
```

AST · строки 17688–17688

```
17688 Инициализирует — : BufferCopy( *reinterpret_cast<BufferCopy const *>( &rhs ) )
17688 Пустое тело функции.
```

<a id="sym-1956997"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17690 · prototype

```
BufferCopy & VULKAN_HPP_NAMESPACE::BufferCopy::operator =(BufferCopy const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1956998"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17693 · function

```
BufferCopy & VULKAN_HPP_NAMESPACE::BufferCopy::operator =(VkBufferCopy const & rhs)
```

Границы Ctags · строки 17693–17697

```
17695 Записывает в *this значение *reinterpret_cast<BufferCopy const *>( &rhs )
17696 Возвращает *this
```

<a id="sym-1956999"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::setSrcOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17700 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCopy & VULKAN_HPP_NAMESPACE::BufferCopy::setSrcOffset(DeviceSize srcOffset_)
```

Границы Ctags · строки 17700–17704

```
17702 Записывает в srcOffset значение srcOffset_
17703 Возвращает *this
```

<a id="sym-1957000"></a>

## VULKAN_HPP_NAMESPACE::BufferCopy::setSrcOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 17706 · function

```
VULKAN_HPP_CONSTEXPR_14 BufferCopy && VULKAN_HPP_NAMESPACE::BufferCopy::setSrcOffset(DeviceSize srcOffset_)
```

Границы Ctags · строки 17706–17710

```
17708 Записывает в srcOffset значение srcOffset_
17709 Возвращает std::move( *this )
```

