# Записи 1973001–1974000

[По модулям](README.md) · [Предыдущий том](symbols-1973.md) · [Следующий том](symbols-1975.md)

<a id="sym-1973001"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::setTileMemoryHeap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142221 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileMemoryHeapFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::setTileMemoryHeap(Bool32 tileMemoryHeap_)
```

Границы Ctags · строки 142221–142225

```
142223 Записывает в tileMemoryHeap значение tileMemoryHeap_
142224 Возвращает *this
```

<a id="sym-1973002"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::setTileMemoryHeap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142227 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileMemoryHeapFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::setTileMemoryHeap(Bool32 tileMemoryHeap_)
```

Границы Ctags · строки 142227–142231

```
142229 Записывает в tileMemoryHeap значение tileMemoryHeap_
142230 Возвращает std::move( *this )
```

<a id="sym-1973003"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::operator VkPhysicalDeviceTileMemoryHeapFeaturesQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142234 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::operator VkPhysicalDeviceTileMemoryHeapFeaturesQCOM const&() const
```

Границы Ctags · строки 142234–142237

```
142236 Возвращает *reinterpret_cast<const VkPhysicalDeviceTileMemoryHeapFeaturesQCOM *>( this )
```

<a id="sym-1973004"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::operator VkPhysicalDeviceTileMemoryHeapFeaturesQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142239 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::operator VkPhysicalDeviceTileMemoryHeapFeaturesQCOM&()
```

Границы Ctags · строки 142239–142242

```
142241 Возвращает *reinterpret_cast<VkPhysicalDeviceTileMemoryHeapFeaturesQCOM *>( this )
```

<a id="sym-1973005"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::operator VkPhysicalDeviceTileMemoryHeapFeaturesQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142244 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::operator VkPhysicalDeviceTileMemoryHeapFeaturesQCOM const*() const
```

Границы Ctags · строки 142244–142247

```
142246 Возвращает reinterpret_cast<const VkPhysicalDeviceTileMemoryHeapFeaturesQCOM *>( this )
```

<a id="sym-1973006"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::operator VkPhysicalDeviceTileMemoryHeapFeaturesQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142249 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::operator VkPhysicalDeviceTileMemoryHeapFeaturesQCOM*()
```

Границы Ctags · строки 142249–142252

```
142251 Возвращает reinterpret_cast<VkPhysicalDeviceTileMemoryHeapFeaturesQCOM *>( this )
```

<a id="sym-1973007"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142255 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, tileMemoryHeap . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 142255–142258

```
142257 Возвращает std::tie( sType, pNext, tileMemoryHeap )
```

<a id="sym-1973008"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142262 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::operator <=>(PhysicalDeviceTileMemoryHeapFeaturesQCOM const &) const
```

Явное объявление · строки 142262–142262

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973009"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142264 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::operator ==(PhysicalDeviceTileMemoryHeapFeaturesQCOM const & rhs) const
```

AST · строки 142264–142271

```
142266 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
142267   Возвращает this->reflect() == rhs.reflect()
142268   Ветка препроцессора — # else
142269     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( tileMemoryHeap == rhs.tileMemoryHeap )
```

<a id="sym-1973010"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142273 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM::operator !=(PhysicalDeviceTileMemoryHeapFeaturesQCOM const & rhs) const
```

AST · строки 142273–142276

```
142275 Возвращает !operator==( rhs )
```

<a id="sym-1973011"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::PhysicalDeviceTileMemoryHeapPropertiesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142309 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::PhysicalDeviceTileMemoryHeapPropertiesQCOM(Bool32 queueSubmitBoundary_={},Bool32 tileBufferTransfers_={},void * pNext_=nullptr)
```

Границы Ctags · строки 142309–142316

```
142315 Пустое тело функции.
```

<a id="sym-1973012"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::PhysicalDeviceTileMemoryHeapPropertiesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142318 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::PhysicalDeviceTileMemoryHeapPropertiesQCOM(PhysicalDeviceTileMemoryHeapPropertiesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973013"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::PhysicalDeviceTileMemoryHeapPropertiesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142320 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::PhysicalDeviceTileMemoryHeapPropertiesQCOM(VkPhysicalDeviceTileMemoryHeapPropertiesQCOM const & rhs)
```

AST · строки 142320–142323

```
142321 Инициализирует — : PhysicalDeviceTileMemoryHeapPropertiesQCOM( *reinterpret_cast<PhysicalDeviceTileMemoryHeapPropertiesQCOM const *>( &rhs ) )
142322 Пустое тело функции.
```

<a id="sym-1973014"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142325 · prototype

```
PhysicalDeviceTileMemoryHeapPropertiesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator =(PhysicalDeviceTileMemoryHeapPropertiesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973015"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142328 · function

```
PhysicalDeviceTileMemoryHeapPropertiesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator =(VkPhysicalDeviceTileMemoryHeapPropertiesQCOM const & rhs)
```

Границы Ctags · строки 142328–142332

```
142330 Записывает в *this значение *reinterpret_cast<PhysicalDeviceTileMemoryHeapPropertiesQCOM const *>( &rhs )
142331 Возвращает *this
```

<a id="sym-1973016"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142335 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileMemoryHeapPropertiesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 142335–142339

```
142337 Записывает в pNext значение pNext_
142338 Возвращает *this
```

<a id="sym-1973017"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142341 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileMemoryHeapPropertiesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 142341–142345

```
142343 Записывает в pNext значение pNext_
142344 Возвращает std::move( *this )
```

<a id="sym-1973018"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::setQueueSubmitBoundary

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142347 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileMemoryHeapPropertiesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::setQueueSubmitBoundary(Bool32 queueSubmitBoundary_)
```

Границы Ctags · строки 142347–142351

```
142349 Записывает в queueSubmitBoundary значение queueSubmitBoundary_
142350 Возвращает *this
```

<a id="sym-1973019"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::setQueueSubmitBoundary

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142353 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileMemoryHeapPropertiesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::setQueueSubmitBoundary(Bool32 queueSubmitBoundary_)
```

Границы Ctags · строки 142353–142357

```
142355 Записывает в queueSubmitBoundary значение queueSubmitBoundary_
142356 Возвращает std::move( *this )
```

<a id="sym-1973020"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::setTileBufferTransfers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142359 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileMemoryHeapPropertiesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::setTileBufferTransfers(Bool32 tileBufferTransfers_)
```

Границы Ctags · строки 142359–142363

```
142361 Записывает в tileBufferTransfers значение tileBufferTransfers_
142362 Возвращает *this
```

<a id="sym-1973021"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::setTileBufferTransfers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142365 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileMemoryHeapPropertiesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::setTileBufferTransfers(Bool32 tileBufferTransfers_)
```

Границы Ctags · строки 142365–142369

```
142367 Записывает в tileBufferTransfers значение tileBufferTransfers_
142368 Возвращает std::move( *this )
```

<a id="sym-1973022"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator VkPhysicalDeviceTileMemoryHeapPropertiesQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142372 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator VkPhysicalDeviceTileMemoryHeapPropertiesQCOM const&() const
```

Границы Ctags · строки 142372–142375

```
142374 Возвращает *reinterpret_cast<const VkPhysicalDeviceTileMemoryHeapPropertiesQCOM *>( this )
```

<a id="sym-1973023"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator VkPhysicalDeviceTileMemoryHeapPropertiesQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142377 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator VkPhysicalDeviceTileMemoryHeapPropertiesQCOM&()
```

Границы Ctags · строки 142377–142380

```
142379 Возвращает *reinterpret_cast<VkPhysicalDeviceTileMemoryHeapPropertiesQCOM *>( this )
```

<a id="sym-1973024"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator VkPhysicalDeviceTileMemoryHeapPropertiesQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142382 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator VkPhysicalDeviceTileMemoryHeapPropertiesQCOM const*() const
```

Границы Ctags · строки 142382–142385

```
142384 Возвращает reinterpret_cast<const VkPhysicalDeviceTileMemoryHeapPropertiesQCOM *>( this )
```

<a id="sym-1973025"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator VkPhysicalDeviceTileMemoryHeapPropertiesQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142387 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator VkPhysicalDeviceTileMemoryHeapPropertiesQCOM*()
```

Границы Ctags · строки 142387–142390

```
142389 Возвращает reinterpret_cast<VkPhysicalDeviceTileMemoryHeapPropertiesQCOM *>( this )
```

<a id="sym-1973026"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142393 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, queueSubmitBoundary, tileBufferTransfers . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 142393–142396

```
142395 Возвращает std::tie( sType, pNext, queueSubmitBoundary, tileBufferTransfers )
```

<a id="sym-1973027"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142400 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator <=>(PhysicalDeviceTileMemoryHeapPropertiesQCOM const &) const
```

Явное объявление · строки 142400–142400

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973028"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142402 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator ==(PhysicalDeviceTileMemoryHeapPropertiesQCOM const & rhs) const
```

AST · строки 142402–142410

```
142404 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
142405   Возвращает this->reflect() == rhs.reflect()
142406   Ветка препроцессора — # else
142407     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( queueSubmitBoundary == rhs.queueSubmitBoundary ) && ( tileBufferTransfers == rhs.tileBufferTransfers )
```

<a id="sym-1973029"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142412 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM::operator !=(PhysicalDeviceTileMemoryHeapPropertiesQCOM const & rhs) const
```

AST · строки 142412–142415

```
142414 Возвращает !operator==( rhs )
```

<a id="sym-1973030"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::PhysicalDeviceTilePropertiesFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142449 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::PhysicalDeviceTilePropertiesFeaturesQCOM(Bool32 tileProperties_={},void * pNext_=nullptr)
```

Границы Ctags · строки 142449–142453

```
142452 Пустое тело функции.
```

<a id="sym-1973031"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::PhysicalDeviceTilePropertiesFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142455 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::PhysicalDeviceTilePropertiesFeaturesQCOM(PhysicalDeviceTilePropertiesFeaturesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973032"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::PhysicalDeviceTilePropertiesFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142457 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::PhysicalDeviceTilePropertiesFeaturesQCOM(VkPhysicalDeviceTilePropertiesFeaturesQCOM const & rhs)
```

AST · строки 142457–142460

```
142458 Инициализирует — : PhysicalDeviceTilePropertiesFeaturesQCOM( *reinterpret_cast<PhysicalDeviceTilePropertiesFeaturesQCOM const *>( &rhs ) )
142459 Пустое тело функции.
```

<a id="sym-1973033"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142462 · prototype

```
PhysicalDeviceTilePropertiesFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator =(PhysicalDeviceTilePropertiesFeaturesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973034"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142465 · function

```
PhysicalDeviceTilePropertiesFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator =(VkPhysicalDeviceTilePropertiesFeaturesQCOM const & rhs)
```

Границы Ctags · строки 142465–142469

```
142467 Записывает в *this значение *reinterpret_cast<PhysicalDeviceTilePropertiesFeaturesQCOM const *>( &rhs )
142468 Возвращает *this
```

<a id="sym-1973035"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142472 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTilePropertiesFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 142472–142476

```
142474 Записывает в pNext значение pNext_
142475 Возвращает *this
```

<a id="sym-1973036"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142478 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTilePropertiesFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 142478–142482

```
142480 Записывает в pNext значение pNext_
142481 Возвращает std::move( *this )
```

<a id="sym-1973037"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::setTileProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142484 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTilePropertiesFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::setTileProperties(Bool32 tileProperties_)
```

Границы Ctags · строки 142484–142488

```
142486 Записывает в tileProperties значение tileProperties_
142487 Возвращает *this
```

<a id="sym-1973038"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::setTileProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142490 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTilePropertiesFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::setTileProperties(Bool32 tileProperties_)
```

Границы Ctags · строки 142490–142494

```
142492 Записывает в tileProperties значение tileProperties_
142493 Возвращает std::move( *this )
```

<a id="sym-1973039"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator VkPhysicalDeviceTilePropertiesFeaturesQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142497 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator VkPhysicalDeviceTilePropertiesFeaturesQCOM const&() const
```

Границы Ctags · строки 142497–142500

```
142499 Возвращает *reinterpret_cast<const VkPhysicalDeviceTilePropertiesFeaturesQCOM *>( this )
```

<a id="sym-1973040"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator VkPhysicalDeviceTilePropertiesFeaturesQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142502 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator VkPhysicalDeviceTilePropertiesFeaturesQCOM&()
```

Границы Ctags · строки 142502–142505

```
142504 Возвращает *reinterpret_cast<VkPhysicalDeviceTilePropertiesFeaturesQCOM *>( this )
```

<a id="sym-1973041"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator VkPhysicalDeviceTilePropertiesFeaturesQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142507 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator VkPhysicalDeviceTilePropertiesFeaturesQCOM const*() const
```

Границы Ctags · строки 142507–142510

```
142509 Возвращает reinterpret_cast<const VkPhysicalDeviceTilePropertiesFeaturesQCOM *>( this )
```

<a id="sym-1973042"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator VkPhysicalDeviceTilePropertiesFeaturesQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142512 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator VkPhysicalDeviceTilePropertiesFeaturesQCOM*()
```

Границы Ctags · строки 142512–142515

```
142514 Возвращает reinterpret_cast<VkPhysicalDeviceTilePropertiesFeaturesQCOM *>( this )
```

<a id="sym-1973043"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142518 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, tileProperties . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 142518–142521

```
142520 Возвращает std::tie( sType, pNext, tileProperties )
```

<a id="sym-1973044"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142525 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator <=>(PhysicalDeviceTilePropertiesFeaturesQCOM const &) const
```

Явное объявление · строки 142525–142525

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973045"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142527 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator ==(PhysicalDeviceTilePropertiesFeaturesQCOM const & rhs) const
```

AST · строки 142527–142534

```
142529 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
142530   Возвращает this->reflect() == rhs.reflect()
142531   Ветка препроцессора — # else
142532     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( tileProperties == rhs.tileProperties )
```

<a id="sym-1973046"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142536 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM::operator !=(PhysicalDeviceTilePropertiesFeaturesQCOM const & rhs) const
```

AST · строки 142536–142539

```
142538 Возвращает !operator==( rhs )
```

<a id="sym-1973047"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::PhysicalDeviceTileShadingFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142572 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::PhysicalDeviceTileShadingFeaturesQCOM(Bool32 tileShading_={},Bool32 tileShadingFragmentStage_={},Bool32 tileShadingColorAttachments_={},Bool32 tileShadingDepthAttachments_={},Bool32 tileShadingStencilAttachments_={},Bool32 tileShadingInputAttachments_={},Bool32 tileShadingSampledAttachments_={},Bool32 tileShadingPerTileDraw_={},Bool32 tileShadingPerTileDispatch_={},Bool32 tileShadingDispatchTile_={},Bool32 tileShadingApron_={},Bool32 tileShadingAnisotropicApron_={},Bool32 tileShadingAtomicOps_={},Bool32 tileShadingImageProcessing_={},void * pNext_=nullptr)
```

Границы Ctags · строки 142572–142603

```
142602 Пустое тело функции.
```

<a id="sym-1973048"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::PhysicalDeviceTileShadingFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142605 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::PhysicalDeviceTileShadingFeaturesQCOM(PhysicalDeviceTileShadingFeaturesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973049"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::PhysicalDeviceTileShadingFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142607 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::PhysicalDeviceTileShadingFeaturesQCOM(VkPhysicalDeviceTileShadingFeaturesQCOM const & rhs)
```

AST · строки 142607–142610

```
142608 Инициализирует — : PhysicalDeviceTileShadingFeaturesQCOM( *reinterpret_cast<PhysicalDeviceTileShadingFeaturesQCOM const *>( &rhs ) )
142609 Пустое тело функции.
```

<a id="sym-1973050"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142612 · prototype

```
PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator =(PhysicalDeviceTileShadingFeaturesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973051"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142615 · function

```
PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator =(VkPhysicalDeviceTileShadingFeaturesQCOM const & rhs)
```

Границы Ctags · строки 142615–142619

```
142617 Записывает в *this значение *reinterpret_cast<PhysicalDeviceTileShadingFeaturesQCOM const *>( &rhs )
142618 Возвращает *this
```

<a id="sym-1973052"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142622 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 142622–142626

```
142624 Записывает в pNext значение pNext_
142625 Возвращает *this
```

<a id="sym-1973053"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142628 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 142628–142632

```
142630 Записывает в pNext значение pNext_
142631 Возвращает std::move( *this )
```

<a id="sym-1973054"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShading

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142634 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShading(Bool32 tileShading_)
```

Границы Ctags · строки 142634–142638

```
142636 Записывает в tileShading значение tileShading_
142637 Возвращает *this
```

<a id="sym-1973055"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShading

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142640 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShading(Bool32 tileShading_)
```

Границы Ctags · строки 142640–142644

```
142642 Записывает в tileShading значение tileShading_
142643 Возвращает std::move( *this )
```

<a id="sym-1973056"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingFragmentStage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142646 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingFragmentStage(Bool32 tileShadingFragmentStage_)
```

Границы Ctags · строки 142646–142650

```
142648 Записывает в tileShadingFragmentStage значение tileShadingFragmentStage_
142649 Возвращает *this
```

<a id="sym-1973057"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingFragmentStage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142652 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingFragmentStage(Bool32 tileShadingFragmentStage_)
```

Границы Ctags · строки 142652–142656

```
142654 Записывает в tileShadingFragmentStage значение tileShadingFragmentStage_
142655 Возвращает std::move( *this )
```

<a id="sym-1973058"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingColorAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142658 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingColorAttachments(Bool32 tileShadingColorAttachments_)
```

Границы Ctags · строки 142658–142662

```
142660 Записывает в tileShadingColorAttachments значение tileShadingColorAttachments_
142661 Возвращает *this
```

<a id="sym-1973059"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingColorAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142664 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingColorAttachments(Bool32 tileShadingColorAttachments_)
```

Границы Ctags · строки 142664–142669

```
142667 Записывает в tileShadingColorAttachments значение tileShadingColorAttachments_
142668 Возвращает std::move( *this )
```

<a id="sym-1973060"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingDepthAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142671 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingDepthAttachments(Bool32 tileShadingDepthAttachments_)
```

Границы Ctags · строки 142671–142675

```
142673 Записывает в tileShadingDepthAttachments значение tileShadingDepthAttachments_
142674 Возвращает *this
```

<a id="sym-1973061"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingDepthAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142677 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingDepthAttachments(Bool32 tileShadingDepthAttachments_)
```

Границы Ctags · строки 142677–142682

```
142680 Записывает в tileShadingDepthAttachments значение tileShadingDepthAttachments_
142681 Возвращает std::move( *this )
```

<a id="sym-1973062"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingStencilAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142684 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingStencilAttachments(Bool32 tileShadingStencilAttachments_)
```

Границы Ctags · строки 142684–142689

```
142687 Записывает в tileShadingStencilAttachments значение tileShadingStencilAttachments_
142688 Возвращает *this
```

<a id="sym-1973063"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingStencilAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142691 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingStencilAttachments(Bool32 tileShadingStencilAttachments_)
```

Границы Ctags · строки 142691–142696

```
142694 Записывает в tileShadingStencilAttachments значение tileShadingStencilAttachments_
142695 Возвращает std::move( *this )
```

<a id="sym-1973064"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingInputAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142698 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingInputAttachments(Bool32 tileShadingInputAttachments_)
```

Границы Ctags · строки 142698–142702

```
142700 Записывает в tileShadingInputAttachments значение tileShadingInputAttachments_
142701 Возвращает *this
```

<a id="sym-1973065"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingInputAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142704 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingInputAttachments(Bool32 tileShadingInputAttachments_)
```

Границы Ctags · строки 142704–142709

```
142707 Записывает в tileShadingInputAttachments значение tileShadingInputAttachments_
142708 Возвращает std::move( *this )
```

<a id="sym-1973066"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingSampledAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142711 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingSampledAttachments(Bool32 tileShadingSampledAttachments_)
```

Границы Ctags · строки 142711–142716

```
142714 Записывает в tileShadingSampledAttachments значение tileShadingSampledAttachments_
142715 Возвращает *this
```

<a id="sym-1973067"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingSampledAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142718 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingSampledAttachments(Bool32 tileShadingSampledAttachments_)
```

Границы Ctags · строки 142718–142723

```
142721 Записывает в tileShadingSampledAttachments значение tileShadingSampledAttachments_
142722 Возвращает std::move( *this )
```

<a id="sym-1973068"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingPerTileDraw

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142725 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingPerTileDraw(Bool32 tileShadingPerTileDraw_)
```

Границы Ctags · строки 142725–142729

```
142727 Записывает в tileShadingPerTileDraw значение tileShadingPerTileDraw_
142728 Возвращает *this
```

<a id="sym-1973069"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingPerTileDraw

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142731 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingPerTileDraw(Bool32 tileShadingPerTileDraw_)
```

Границы Ctags · строки 142731–142735

```
142733 Записывает в tileShadingPerTileDraw значение tileShadingPerTileDraw_
142734 Возвращает std::move( *this )
```

<a id="sym-1973070"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingPerTileDispatch

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142737 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingPerTileDispatch(Bool32 tileShadingPerTileDispatch_)
```

Границы Ctags · строки 142737–142741

```
142739 Записывает в tileShadingPerTileDispatch значение tileShadingPerTileDispatch_
142740 Возвращает *this
```

<a id="sym-1973071"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingPerTileDispatch

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142743 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingPerTileDispatch(Bool32 tileShadingPerTileDispatch_)
```

Границы Ctags · строки 142743–142747

```
142745 Записывает в tileShadingPerTileDispatch значение tileShadingPerTileDispatch_
142746 Возвращает std::move( *this )
```

<a id="sym-1973072"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingDispatchTile

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142749 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingDispatchTile(Bool32 tileShadingDispatchTile_)
```

Границы Ctags · строки 142749–142753

```
142751 Записывает в tileShadingDispatchTile значение tileShadingDispatchTile_
142752 Возвращает *this
```

<a id="sym-1973073"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingDispatchTile

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142755 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingDispatchTile(Bool32 tileShadingDispatchTile_)
```

Границы Ctags · строки 142755–142759

```
142757 Записывает в tileShadingDispatchTile значение tileShadingDispatchTile_
142758 Возвращает std::move( *this )
```

<a id="sym-1973074"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingApron

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142761 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingApron(Bool32 tileShadingApron_)
```

Границы Ctags · строки 142761–142765

```
142763 Записывает в tileShadingApron значение tileShadingApron_
142764 Возвращает *this
```

<a id="sym-1973075"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingApron

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142767 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingApron(Bool32 tileShadingApron_)
```

Границы Ctags · строки 142767–142771

```
142769 Записывает в tileShadingApron значение tileShadingApron_
142770 Возвращает std::move( *this )
```

<a id="sym-1973076"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingAnisotropicApron

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142773 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingAnisotropicApron(Bool32 tileShadingAnisotropicApron_)
```

Границы Ctags · строки 142773–142777

```
142775 Записывает в tileShadingAnisotropicApron значение tileShadingAnisotropicApron_
142776 Возвращает *this
```

<a id="sym-1973077"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingAnisotropicApron

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142779 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingAnisotropicApron(Bool32 tileShadingAnisotropicApron_)
```

Границы Ctags · строки 142779–142784

```
142782 Записывает в tileShadingAnisotropicApron значение tileShadingAnisotropicApron_
142783 Возвращает std::move( *this )
```

<a id="sym-1973078"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingAtomicOps

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142786 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingAtomicOps(Bool32 tileShadingAtomicOps_)
```

Границы Ctags · строки 142786–142790

```
142788 Записывает в tileShadingAtomicOps значение tileShadingAtomicOps_
142789 Возвращает *this
```

<a id="sym-1973079"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingAtomicOps

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142792 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingAtomicOps(Bool32 tileShadingAtomicOps_)
```

Границы Ctags · строки 142792–142796

```
142794 Записывает в tileShadingAtomicOps значение tileShadingAtomicOps_
142795 Возвращает std::move( *this )
```

<a id="sym-1973080"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingImageProcessing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142798 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingImageProcessing(Bool32 tileShadingImageProcessing_)
```

Границы Ctags · строки 142798–142802

```
142800 Записывает в tileShadingImageProcessing значение tileShadingImageProcessing_
142801 Возвращает *this
```

<a id="sym-1973081"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingImageProcessing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142804 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTileShadingFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::setTileShadingImageProcessing(Bool32 tileShadingImageProcessing_)
```

Границы Ctags · строки 142804–142808

```
142806 Записывает в tileShadingImageProcessing значение tileShadingImageProcessing_
142807 Возвращает std::move( *this )
```

<a id="sym-1973082"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator VkPhysicalDeviceTileShadingFeaturesQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142811 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator VkPhysicalDeviceTileShadingFeaturesQCOM const&() const
```

Границы Ctags · строки 142811–142814

```
142813 Возвращает *reinterpret_cast<const VkPhysicalDeviceTileShadingFeaturesQCOM *>( this )
```

<a id="sym-1973083"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator VkPhysicalDeviceTileShadingFeaturesQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142816 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator VkPhysicalDeviceTileShadingFeaturesQCOM&()
```

Границы Ctags · строки 142816–142819

```
142818 Возвращает *reinterpret_cast<VkPhysicalDeviceTileShadingFeaturesQCOM *>( this )
```

<a id="sym-1973084"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator VkPhysicalDeviceTileShadingFeaturesQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142821 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator VkPhysicalDeviceTileShadingFeaturesQCOM const*() const
```

Границы Ctags · строки 142821–142824

```
142823 Возвращает reinterpret_cast<const VkPhysicalDeviceTileShadingFeaturesQCOM *>( this )
```

<a id="sym-1973085"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator VkPhysicalDeviceTileShadingFeaturesQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142826 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator VkPhysicalDeviceTileShadingFeaturesQCOM*()
```

Границы Ctags · строки 142826–142829

```
142828 Возвращает reinterpret_cast<VkPhysicalDeviceTileShadingFeaturesQCOM *>( this )
```

<a id="sym-1973086"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142848 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, tileShading, tileShadingFragmentStage, tileShadingColorAttachments, tileShadingDepthAttachments, tileShadingStencilAttachments, tileShadingInputAttachments, tileShadingSampledAttachments, tileShadingPerTileDraw, tileShadingPerTileDispatch, tileShadingDispatchTile, tileShadingApron, tileShadingAnisotropicApron, tileShadingAtomicOps, tileShadingImageProcessing . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142848–142866

```
142850 Возвращает std::tie( sType, pNext, tileShading, tileShadingFragmentStage, tileShadingColorAttachments, tileShadingDepthAttachments, tileShadingStencilAttachments, tileShadingInputAttachments, tileShadingSampledAttachments, tileShadingPerTileDraw, tileShadingPerTileDispatch, tileShadingDispatchTile, tileShadingApron, tileShadingAnisotropicApron, tileShadingAtomicOps, tileShadingImageProcessing )
```

<a id="sym-1973087"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142870 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator <=>(PhysicalDeviceTileShadingFeaturesQCOM const &) const
```

Явное объявление · строки 142870–142870

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973088"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142872 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator ==(PhysicalDeviceTileShadingFeaturesQCOM const & rhs) const
```

AST · строки 142872–142886

```
142874 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
142875   Возвращает this->reflect() == rhs.reflect()
142876   Ветка препроцессора — # else
142877     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( tileShading == rhs.tileShading ) && ( tileShadingFragmentStage == rhs.tileShadingFragmentStage ) && ( tileShadingColorAttachments == rhs.tileShadingColorAttachments ) && ( tileShadingDepthAttachments == rhs.tileShadingDepthAttachments ) && ( tileShadingStencilAttachments == rhs.tileShadingStencilAttachments ) && ( tileShadingInputAttachments == rhs.tileShadingInputAttachments ) && ( tileShadingSampledAttachments == rhs.tileShadingSampledAttachments ) && ( tileShadingPerTileDraw == rhs.tileShadingPerTileDraw ) && ( tileShadingPerTileDispatch == rhs.tileShadingPerTileDispatch ) && ( tileShadingDispatchTile == rhs.tileShadingDispatchTile ) && ( tileShadingApron == rhs.tileShadingApron ) && ( tileShadingAnisotropicApron == rhs.tileShadingAnisotropicApron ) && ( tileShadingAtomicOps == rhs.tileShadingAtomicOps ) && ( tileShadingImageProcessing == rhs.tileShadingImageProcessing )
```

<a id="sym-1973089"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142888 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM::operator !=(PhysicalDeviceTileShadingFeaturesQCOM const & rhs) const
```

AST · строки 142888–142891

```
142890 Возвращает !operator==( rhs )
```

<a id="sym-1973090"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::PhysicalDeviceTileShadingPropertiesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142937 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::PhysicalDeviceTileShadingPropertiesQCOM(uint32_t maxApronSize_={},Bool32 preferNonCoherent_={},Extent2D tileGranularity_={},Extent2D maxTileShadingRate_={},void * pNext_=nullptr)
```

Границы Ctags · строки 142937–142948

```
142947 Пустое тело функции.
```

<a id="sym-1973091"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::PhysicalDeviceTileShadingPropertiesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142950 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::PhysicalDeviceTileShadingPropertiesQCOM(PhysicalDeviceTileShadingPropertiesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973092"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::PhysicalDeviceTileShadingPropertiesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142952 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::PhysicalDeviceTileShadingPropertiesQCOM(VkPhysicalDeviceTileShadingPropertiesQCOM const & rhs)
```

AST · строки 142952–142955

```
142953 Инициализирует — : PhysicalDeviceTileShadingPropertiesQCOM( *reinterpret_cast<PhysicalDeviceTileShadingPropertiesQCOM const *>( &rhs ) )
142954 Пустое тело функции.
```

<a id="sym-1973093"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142957 · prototype

```
PhysicalDeviceTileShadingPropertiesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator =(PhysicalDeviceTileShadingPropertiesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973094"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142960 · function

```
PhysicalDeviceTileShadingPropertiesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator =(VkPhysicalDeviceTileShadingPropertiesQCOM const & rhs)
```

Границы Ctags · строки 142960–142964

```
142962 Записывает в *this значение *reinterpret_cast<PhysicalDeviceTileShadingPropertiesQCOM const *>( &rhs )
142963 Возвращает *this
```

<a id="sym-1973095"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator VkPhysicalDeviceTileShadingPropertiesQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142966 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator VkPhysicalDeviceTileShadingPropertiesQCOM const&() const
```

Границы Ctags · строки 142966–142969

```
142968 Возвращает *reinterpret_cast<const VkPhysicalDeviceTileShadingPropertiesQCOM *>( this )
```

<a id="sym-1973096"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator VkPhysicalDeviceTileShadingPropertiesQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142971 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator VkPhysicalDeviceTileShadingPropertiesQCOM&()
```

Границы Ctags · строки 142971–142974

```
142973 Возвращает *reinterpret_cast<VkPhysicalDeviceTileShadingPropertiesQCOM *>( this )
```

<a id="sym-1973097"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator VkPhysicalDeviceTileShadingPropertiesQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142976 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator VkPhysicalDeviceTileShadingPropertiesQCOM const*() const
```

Границы Ctags · строки 142976–142979

```
142978 Возвращает reinterpret_cast<const VkPhysicalDeviceTileShadingPropertiesQCOM *>( this )
```

<a id="sym-1973098"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator VkPhysicalDeviceTileShadingPropertiesQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142981 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator VkPhysicalDeviceTileShadingPropertiesQCOM*()
```

Границы Ctags · строки 142981–142984

```
142983 Возвращает reinterpret_cast<VkPhysicalDeviceTileShadingPropertiesQCOM *>( this )
```

<a id="sym-1973099"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142987 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,Bool32 const &,Extent2D const &,Extent2D const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxApronSize, preferNonCoherent, tileGranularity, maxTileShadingRate . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 142987–142990

```
142989 Возвращает std::tie( sType, pNext, maxApronSize, preferNonCoherent, tileGranularity, maxTileShadingRate )
```

<a id="sym-1973100"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142994 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator <=>(PhysicalDeviceTileShadingPropertiesQCOM const &) const
```

Явное объявление · строки 142994–142994

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973101"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 142996 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator ==(PhysicalDeviceTileShadingPropertiesQCOM const & rhs) const
```

AST · строки 142996–143004

```
142998 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
142999   Возвращает this->reflect() == rhs.reflect()
143000   Ветка препроцессора — # else
143001     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( maxApronSize == rhs.maxApronSize ) && ( preferNonCoherent == rhs.preferNonCoherent ) && ( tileGranularity == rhs.tileGranularity ) && ( maxTileShadingRate == rhs.maxTileShadingRate )
```

<a id="sym-1973102"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143006 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM::operator !=(PhysicalDeviceTileShadingPropertiesQCOM const & rhs) const
```

AST · строки 143006–143009

```
143008 Возвращает !operator==( rhs )
```

<a id="sym-1973103"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::PhysicalDeviceTimelineSemaphoreFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143045 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::PhysicalDeviceTimelineSemaphoreFeatures(Bool32 timelineSemaphore_={},void * pNext_=nullptr)
```

Границы Ctags · строки 143045–143049

```
143048 Пустое тело функции.
```

<a id="sym-1973104"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::PhysicalDeviceTimelineSemaphoreFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143051 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::PhysicalDeviceTimelineSemaphoreFeatures(PhysicalDeviceTimelineSemaphoreFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973105"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::PhysicalDeviceTimelineSemaphoreFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143053 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::PhysicalDeviceTimelineSemaphoreFeatures(VkPhysicalDeviceTimelineSemaphoreFeatures const & rhs)
```

AST · строки 143053–143056

```
143054 Инициализирует — : PhysicalDeviceTimelineSemaphoreFeatures( *reinterpret_cast<PhysicalDeviceTimelineSemaphoreFeatures const *>( &rhs ) )
143055 Пустое тело функции.
```

<a id="sym-1973106"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143058 · prototype

```
PhysicalDeviceTimelineSemaphoreFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator =(PhysicalDeviceTimelineSemaphoreFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973107"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143061 · function

```
PhysicalDeviceTimelineSemaphoreFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator =(VkPhysicalDeviceTimelineSemaphoreFeatures const & rhs)
```

Границы Ctags · строки 143061–143065

```
143063 Записывает в *this значение *reinterpret_cast<PhysicalDeviceTimelineSemaphoreFeatures const *>( &rhs )
143064 Возвращает *this
```

<a id="sym-1973108"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143068 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTimelineSemaphoreFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 143068–143072

```
143070 Записывает в pNext значение pNext_
143071 Возвращает *this
```

<a id="sym-1973109"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143074 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTimelineSemaphoreFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 143074–143078

```
143076 Записывает в pNext значение pNext_
143077 Возвращает std::move( *this )
```

<a id="sym-1973110"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::setTimelineSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143080 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTimelineSemaphoreFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::setTimelineSemaphore(Bool32 timelineSemaphore_)
```

Границы Ctags · строки 143080–143084

```
143082 Записывает в timelineSemaphore значение timelineSemaphore_
143083 Возвращает *this
```

<a id="sym-1973111"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::setTimelineSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143086 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTimelineSemaphoreFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::setTimelineSemaphore(Bool32 timelineSemaphore_)
```

Границы Ctags · строки 143086–143090

```
143088 Записывает в timelineSemaphore значение timelineSemaphore_
143089 Возвращает std::move( *this )
```

<a id="sym-1973112"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator VkPhysicalDeviceTimelineSemaphoreFeatures const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143093 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator VkPhysicalDeviceTimelineSemaphoreFeatures const&() const
```

Границы Ctags · строки 143093–143096

```
143095 Возвращает *reinterpret_cast<const VkPhysicalDeviceTimelineSemaphoreFeatures *>( this )
```

<a id="sym-1973113"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator VkPhysicalDeviceTimelineSemaphoreFeatures&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143098 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator VkPhysicalDeviceTimelineSemaphoreFeatures&()
```

Границы Ctags · строки 143098–143101

```
143100 Возвращает *reinterpret_cast<VkPhysicalDeviceTimelineSemaphoreFeatures *>( this )
```

<a id="sym-1973114"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator VkPhysicalDeviceTimelineSemaphoreFeatures const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143103 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator VkPhysicalDeviceTimelineSemaphoreFeatures const*() const
```

Границы Ctags · строки 143103–143106

```
143105 Возвращает reinterpret_cast<const VkPhysicalDeviceTimelineSemaphoreFeatures *>( this )
```

<a id="sym-1973115"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator VkPhysicalDeviceTimelineSemaphoreFeatures*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143108 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator VkPhysicalDeviceTimelineSemaphoreFeatures*()
```

Границы Ctags · строки 143108–143111

```
143110 Возвращает reinterpret_cast<VkPhysicalDeviceTimelineSemaphoreFeatures *>( this )
```

<a id="sym-1973116"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143114 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, timelineSemaphore . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 143114–143117

```
143116 Возвращает std::tie( sType, pNext, timelineSemaphore )
```

<a id="sym-1973117"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143121 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator <=>(PhysicalDeviceTimelineSemaphoreFeatures const &) const
```

Явное объявление · строки 143121–143121

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973118"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143123 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator ==(PhysicalDeviceTimelineSemaphoreFeatures const & rhs) const
```

AST · строки 143123–143130

```
143125 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
143126   Возвращает this->reflect() == rhs.reflect()
143127   Ветка препроцессора — # else
143128     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( timelineSemaphore == rhs.timelineSemaphore )
```

<a id="sym-1973119"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143132 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures::operator !=(PhysicalDeviceTimelineSemaphoreFeatures const & rhs) const
```

AST · строки 143132–143135

```
143134 Возвращает !operator==( rhs )
```

<a id="sym-1973120"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::PhysicalDeviceTimelineSemaphoreProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143170 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::PhysicalDeviceTimelineSemaphoreProperties(uint64_t maxTimelineSemaphoreValueDifference_={},void * pNext_=nullptr)
```

Границы Ctags · строки 143170–143175

```
143174 Пустое тело функции.
```

<a id="sym-1973121"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::PhysicalDeviceTimelineSemaphoreProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143177 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::PhysicalDeviceTimelineSemaphoreProperties(PhysicalDeviceTimelineSemaphoreProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973122"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::PhysicalDeviceTimelineSemaphoreProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143179 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::PhysicalDeviceTimelineSemaphoreProperties(VkPhysicalDeviceTimelineSemaphoreProperties const & rhs)
```

AST · строки 143179–143182

```
143180 Инициализирует — : PhysicalDeviceTimelineSemaphoreProperties( *reinterpret_cast<PhysicalDeviceTimelineSemaphoreProperties const *>( &rhs ) )
143181 Пустое тело функции.
```

<a id="sym-1973123"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143184 · prototype

```
PhysicalDeviceTimelineSemaphoreProperties & VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator =(PhysicalDeviceTimelineSemaphoreProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973124"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143187 · function

```
PhysicalDeviceTimelineSemaphoreProperties & VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator =(VkPhysicalDeviceTimelineSemaphoreProperties const & rhs)
```

Границы Ctags · строки 143187–143191

```
143189 Записывает в *this значение *reinterpret_cast<PhysicalDeviceTimelineSemaphoreProperties const *>( &rhs )
143190 Возвращает *this
```

<a id="sym-1973125"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator VkPhysicalDeviceTimelineSemaphoreProperties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143193 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator VkPhysicalDeviceTimelineSemaphoreProperties const&() const
```

Границы Ctags · строки 143193–143196

```
143195 Возвращает *reinterpret_cast<const VkPhysicalDeviceTimelineSemaphoreProperties *>( this )
```

<a id="sym-1973126"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator VkPhysicalDeviceTimelineSemaphoreProperties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143198 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator VkPhysicalDeviceTimelineSemaphoreProperties&()
```

Границы Ctags · строки 143198–143201

```
143200 Возвращает *reinterpret_cast<VkPhysicalDeviceTimelineSemaphoreProperties *>( this )
```

<a id="sym-1973127"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator VkPhysicalDeviceTimelineSemaphoreProperties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143203 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator VkPhysicalDeviceTimelineSemaphoreProperties const*() const
```

Границы Ctags · строки 143203–143206

```
143205 Возвращает reinterpret_cast<const VkPhysicalDeviceTimelineSemaphoreProperties *>( this )
```

<a id="sym-1973128"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator VkPhysicalDeviceTimelineSemaphoreProperties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143208 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator VkPhysicalDeviceTimelineSemaphoreProperties*()
```

Границы Ctags · строки 143208–143211

```
143210 Возвращает reinterpret_cast<VkPhysicalDeviceTimelineSemaphoreProperties *>( this )
```

<a id="sym-1973129"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143214 · function

```
std::tuple<StructureType const &,void * const &,uint64_t const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxTimelineSemaphoreValueDifference . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 143214–143217

```
143216 Возвращает std::tie( sType, pNext, maxTimelineSemaphoreValueDifference )
```

<a id="sym-1973130"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143221 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator <=>(PhysicalDeviceTimelineSemaphoreProperties const &) const
```

Явное объявление · строки 143221–143221

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973131"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143223 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator ==(PhysicalDeviceTimelineSemaphoreProperties const & rhs) const
```

AST · строки 143223–143230

```
143225 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
143226   Возвращает this->reflect() == rhs.reflect()
143227   Ветка препроцессора — # else
143228     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( maxTimelineSemaphoreValueDifference == rhs.maxTimelineSemaphoreValueDifference )
```

<a id="sym-1973132"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143232 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties::operator !=(PhysicalDeviceTimelineSemaphoreProperties const & rhs) const
```

AST · строки 143232–143235

```
143234 Возвращает !operator==( rhs )
```

<a id="sym-1973133"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::PhysicalDeviceToolProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143269 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::PhysicalDeviceToolProperties(std::array<char,VK_MAX_EXTENSION_NAME_SIZE> const & name_={},std::array<char,VK_MAX_EXTENSION_NAME_SIZE> const & version_={},ToolPurposeFlags purposes_={},std::array<char,VK_MAX_DESCRIPTION_SIZE> const & description_={},std::array<char,VK_MAX_EXTENSION_NAME_SIZE> const & layer_={},void * pNext_=nullptr)
```

Границы Ctags · строки 143269–143282

```
143281 Пустое тело функции.
```

<a id="sym-1973134"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::PhysicalDeviceToolProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143284 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::PhysicalDeviceToolProperties(PhysicalDeviceToolProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973135"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::PhysicalDeviceToolProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143286 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::PhysicalDeviceToolProperties(VkPhysicalDeviceToolProperties const & rhs)
```

AST · строки 143286–143289

```
143287 Инициализирует — : PhysicalDeviceToolProperties( *reinterpret_cast<PhysicalDeviceToolProperties const *>( &rhs ) )
143288 Пустое тело функции.
```

<a id="sym-1973136"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143291 · prototype

```
PhysicalDeviceToolProperties & VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator =(PhysicalDeviceToolProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973137"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143294 · function

```
PhysicalDeviceToolProperties & VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator =(VkPhysicalDeviceToolProperties const & rhs)
```

Границы Ctags · строки 143294–143298

```
143296 Записывает в *this значение *reinterpret_cast<PhysicalDeviceToolProperties const *>( &rhs )
143297 Возвращает *this
```

<a id="sym-1973138"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator VkPhysicalDeviceToolProperties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143300 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator VkPhysicalDeviceToolProperties const&() const
```

Границы Ctags · строки 143300–143303

```
143302 Возвращает *reinterpret_cast<const VkPhysicalDeviceToolProperties *>( this )
```

<a id="sym-1973139"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator VkPhysicalDeviceToolProperties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143305 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator VkPhysicalDeviceToolProperties&()
```

Границы Ctags · строки 143305–143308

```
143307 Возвращает *reinterpret_cast<VkPhysicalDeviceToolProperties *>( this )
```

<a id="sym-1973140"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator VkPhysicalDeviceToolProperties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143310 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator VkPhysicalDeviceToolProperties const*() const
```

Границы Ctags · строки 143310–143313

```
143312 Возвращает reinterpret_cast<const VkPhysicalDeviceToolProperties *>( this )
```

<a id="sym-1973141"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator VkPhysicalDeviceToolProperties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143315 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator VkPhysicalDeviceToolProperties*()
```

Границы Ctags · строки 143315–143318

```
143317 Возвращает reinterpret_cast<VkPhysicalDeviceToolProperties *>( this )
```

<a id="sym-1973142"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143328 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, name, version, purposes, description, layer . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143328–143331

```
143330 Возвращает std::tie( sType, pNext, name, version, purposes, description, layer )
```

<a id="sym-1973143"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143335 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator <=>(PhysicalDeviceToolProperties const & rhs) const
```

AST · строки 143335–143353

```
143337 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
143338   Возвращает cmp
143339 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
143340   Возвращает cmp
143341 Если ( auto cmp = strcmp( name, rhs.name ); cmp != 0 )
143342   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
143343 Если ( auto cmp = strcmp( version, rhs.version ); cmp != 0 )
143344   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
143345 Если ( auto cmp = purposes <=> rhs.purposes; cmp != 0 )
143346   Возвращает cmp
143347 Если ( auto cmp = strcmp( description, rhs.description ); cmp != 0 )
143348   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
143349 Если ( auto cmp = strcmp( layer, rhs.layer ); cmp != 0 )
143350   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
143352 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1973144"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143356 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator ==(PhysicalDeviceToolProperties const & rhs) const
```

AST · строки 143356–143360

```
143358 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( strcmp( name, rhs.name ) == 0 ) && ( strcmp( version, rhs.version ) == 0 ) && ( purposes == rhs.purposes ) && ( strcmp( description, rhs.description ) == 0 ) && ( strcmp( layer, rhs.layer ) == 0 )
```

<a id="sym-1973145"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143362 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties::operator !=(PhysicalDeviceToolProperties const & rhs) const
```

AST · строки 143362–143365

```
143364 Возвращает !operator==( rhs )
```

<a id="sym-1973146"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::PhysicalDeviceTransformFeedbackFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143404 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::PhysicalDeviceTransformFeedbackFeaturesEXT(Bool32 transformFeedback_={},Bool32 geometryStreams_={},void * pNext_=nullptr)
```

AST · строки 143404–143409

```
143405 Инициализирует — : pNext{ pNext_ } , transformFeedback{ transformFeedback_ } , geometryStreams{ geometryStreams_ }
143408 Пустое тело функции.
```

<a id="sym-1973147"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::PhysicalDeviceTransformFeedbackFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143411 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::PhysicalDeviceTransformFeedbackFeaturesEXT(PhysicalDeviceTransformFeedbackFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973148"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::PhysicalDeviceTransformFeedbackFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143413 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::PhysicalDeviceTransformFeedbackFeaturesEXT(VkPhysicalDeviceTransformFeedbackFeaturesEXT const & rhs)
```

AST · строки 143413–143416

```
143414 Инициализирует — : PhysicalDeviceTransformFeedbackFeaturesEXT( *reinterpret_cast<PhysicalDeviceTransformFeedbackFeaturesEXT const *>( &rhs ) )
143415 Пустое тело функции.
```

<a id="sym-1973149"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143418 · prototype

```
PhysicalDeviceTransformFeedbackFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator =(PhysicalDeviceTransformFeedbackFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973150"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143421 · function

```
PhysicalDeviceTransformFeedbackFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator =(VkPhysicalDeviceTransformFeedbackFeaturesEXT const & rhs)
```

Границы Ctags · строки 143421–143425

```
143423 Записывает в *this значение *reinterpret_cast<PhysicalDeviceTransformFeedbackFeaturesEXT const *>( &rhs )
143424 Возвращает *this
```

<a id="sym-1973151"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143428 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTransformFeedbackFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 143428–143432

```
143430 Записывает в pNext значение pNext_
143431 Возвращает *this
```

<a id="sym-1973152"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143434 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTransformFeedbackFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 143434–143438

```
143436 Записывает в pNext значение pNext_
143437 Возвращает std::move( *this )
```

<a id="sym-1973153"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::setTransformFeedback

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143440 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTransformFeedbackFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::setTransformFeedback(Bool32 transformFeedback_)
```

Границы Ctags · строки 143440–143444

```
143442 Записывает в transformFeedback значение transformFeedback_
143443 Возвращает *this
```

<a id="sym-1973154"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::setTransformFeedback

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143446 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTransformFeedbackFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::setTransformFeedback(Bool32 transformFeedback_)
```

Границы Ctags · строки 143446–143450

```
143448 Записывает в transformFeedback значение transformFeedback_
143449 Возвращает std::move( *this )
```

<a id="sym-1973155"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::setGeometryStreams

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143452 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTransformFeedbackFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::setGeometryStreams(Bool32 geometryStreams_)
```

Границы Ctags · строки 143452–143456

```
143454 Записывает в geometryStreams значение geometryStreams_
143455 Возвращает *this
```

<a id="sym-1973156"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::setGeometryStreams

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143458 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceTransformFeedbackFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::setGeometryStreams(Bool32 geometryStreams_)
```

Границы Ctags · строки 143458–143462

```
143460 Записывает в geometryStreams значение geometryStreams_
143461 Возвращает std::move( *this )
```

<a id="sym-1973157"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator VkPhysicalDeviceTransformFeedbackFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143465 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator VkPhysicalDeviceTransformFeedbackFeaturesEXT const&() const
```

Границы Ctags · строки 143465–143468

```
143467 Возвращает *reinterpret_cast<const VkPhysicalDeviceTransformFeedbackFeaturesEXT *>( this )
```

<a id="sym-1973158"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator VkPhysicalDeviceTransformFeedbackFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143470 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator VkPhysicalDeviceTransformFeedbackFeaturesEXT&()
```

Границы Ctags · строки 143470–143473

```
143472 Возвращает *reinterpret_cast<VkPhysicalDeviceTransformFeedbackFeaturesEXT *>( this )
```

<a id="sym-1973159"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator VkPhysicalDeviceTransformFeedbackFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143475 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator VkPhysicalDeviceTransformFeedbackFeaturesEXT const*() const
```

Границы Ctags · строки 143475–143478

```
143477 Возвращает reinterpret_cast<const VkPhysicalDeviceTransformFeedbackFeaturesEXT *>( this )
```

<a id="sym-1973160"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator VkPhysicalDeviceTransformFeedbackFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143480 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator VkPhysicalDeviceTransformFeedbackFeaturesEXT*()
```

Границы Ctags · строки 143480–143483

```
143482 Возвращает reinterpret_cast<VkPhysicalDeviceTransformFeedbackFeaturesEXT *>( this )
```

<a id="sym-1973161"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143486 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, transformFeedback, geometryStreams . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 143486–143489

```
143488 Возвращает std::tie( sType, pNext, transformFeedback, geometryStreams )
```

<a id="sym-1973162"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143493 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator <=>(PhysicalDeviceTransformFeedbackFeaturesEXT const &) const
```

Явное объявление · строки 143493–143493

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973163"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143495 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator ==(PhysicalDeviceTransformFeedbackFeaturesEXT const & rhs) const
```

AST · строки 143495–143502

```
143497 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
143498   Возвращает this->reflect() == rhs.reflect()
143499   Ветка препроцессора — # else
143500     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( transformFeedback == rhs.transformFeedback ) && ( geometryStreams == rhs.geometryStreams )
```

<a id="sym-1973164"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143504 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT::operator !=(PhysicalDeviceTransformFeedbackFeaturesEXT const & rhs) const
```

AST · строки 143504–143507

```
143506 Возвращает !operator==( rhs )
```

<a id="sym-1973165"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::PhysicalDeviceTransformFeedbackPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143541 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::PhysicalDeviceTransformFeedbackPropertiesEXT(uint32_t maxTransformFeedbackStreams_={},uint32_t maxTransformFeedbackBuffers_={},DeviceSize maxTransformFeedbackBufferSize_={},uint32_t maxTransformFeedbackStreamDataSize_={},uint32_t maxTransformFeedbackBufferDataSize_={},uint32_t maxTransformFeedbackBufferDataStride_={},Bool32 transformFeedbackQueries_={},Bool32 transformFeedbackStreamsLinesTriangles_={},Bool32 transformFeedbackRasterizationStreamSelect_={},Bool32 transformFeedbackDraw_={},void * pNext_=nullptr)
```

Границы Ctags · строки 143541–143564

```
143563 Пустое тело функции.
```

<a id="sym-1973166"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::PhysicalDeviceTransformFeedbackPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143566 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::PhysicalDeviceTransformFeedbackPropertiesEXT(PhysicalDeviceTransformFeedbackPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973167"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::PhysicalDeviceTransformFeedbackPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143568 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::PhysicalDeviceTransformFeedbackPropertiesEXT(VkPhysicalDeviceTransformFeedbackPropertiesEXT const & rhs)
```

AST · строки 143568–143571

```
143569 Инициализирует — : PhysicalDeviceTransformFeedbackPropertiesEXT( *reinterpret_cast<PhysicalDeviceTransformFeedbackPropertiesEXT const *>( &rhs ) )
143570 Пустое тело функции.
```

<a id="sym-1973168"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143573 · prototype

```
PhysicalDeviceTransformFeedbackPropertiesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator =(PhysicalDeviceTransformFeedbackPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973169"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143576 · function

```
PhysicalDeviceTransformFeedbackPropertiesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator =(VkPhysicalDeviceTransformFeedbackPropertiesEXT const & rhs)
```

Границы Ctags · строки 143576–143580

```
143578 Записывает в *this значение *reinterpret_cast<PhysicalDeviceTransformFeedbackPropertiesEXT const *>( &rhs )
143579 Возвращает *this
```

<a id="sym-1973170"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator VkPhysicalDeviceTransformFeedbackPropertiesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143582 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator VkPhysicalDeviceTransformFeedbackPropertiesEXT const&() const
```

Границы Ctags · строки 143582–143585

```
143584 Возвращает *reinterpret_cast<const VkPhysicalDeviceTransformFeedbackPropertiesEXT *>( this )
```

<a id="sym-1973171"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator VkPhysicalDeviceTransformFeedbackPropertiesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143587 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator VkPhysicalDeviceTransformFeedbackPropertiesEXT&()
```

Границы Ctags · строки 143587–143590

```
143589 Возвращает *reinterpret_cast<VkPhysicalDeviceTransformFeedbackPropertiesEXT *>( this )
```

<a id="sym-1973172"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator VkPhysicalDeviceTransformFeedbackPropertiesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143592 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator VkPhysicalDeviceTransformFeedbackPropertiesEXT const*() const
```

Границы Ctags · строки 143592–143595

```
143594 Возвращает reinterpret_cast<const VkPhysicalDeviceTransformFeedbackPropertiesEXT *>( this )
```

<a id="sym-1973173"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator VkPhysicalDeviceTransformFeedbackPropertiesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143597 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator VkPhysicalDeviceTransformFeedbackPropertiesEXT*()
```

Границы Ctags · строки 143597–143600

```
143599 Возвращает reinterpret_cast<VkPhysicalDeviceTransformFeedbackPropertiesEXT *>( this )
```

<a id="sym-1973174"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143615 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxTransformFeedbackStreams, maxTransformFeedbackBuffers, maxTransformFeedbackBufferSize, maxTransformFeedbackStreamDataSize, maxTransformFeedbackBufferDataSize, maxTransformFeedbackBufferDataStride, transformFeedbackQueries, transformFeedbackStreamsLinesTriangles, transformFeedbackRasterizationStreamSelect, transformFeedbackDraw . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143615–143629

```
143617 Возвращает std::tie( sType, pNext, maxTransformFeedbackStreams, maxTransformFeedbackBuffers, maxTransformFeedbackBufferSize, maxTransformFeedbackStreamDataSize, maxTransformFeedbackBufferDataSize, maxTransformFeedbackBufferDataStride, transformFeedbackQueries, transformFeedbackStreamsLinesTriangles, transformFeedbackRasterizationStreamSelect, transformFeedbackDraw )
```

<a id="sym-1973175"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143633 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator <=>(PhysicalDeviceTransformFeedbackPropertiesEXT const &) const
```

Явное объявление · строки 143633–143633

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973176"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143635 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator ==(PhysicalDeviceTransformFeedbackPropertiesEXT const & rhs) const
```

AST · строки 143635–143650

```
143637 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
143638   Возвращает this->reflect() == rhs.reflect()
143639   Ветка препроцессора — # else
143640     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( maxTransformFeedbackStreams == rhs.maxTransformFeedbackStreams ) && ( maxTransformFeedbackBuffers == rhs.maxTransformFeedbackBuffers ) && ( maxTransformFeedbackBufferSize == rhs.maxTransformFeedbackBufferSize ) && ( maxTransformFeedbackStreamDataSize == rhs.maxTransformFeedbackStreamDataSize ) && ( maxTransformFeedbackBufferDataSize == rhs.maxTransformFeedbackBufferDataSize ) && ( maxTransformFeedbackBufferDataStride == rhs.maxTransformFeedbackBufferDataStride ) && ( transformFeedbackQueries == rhs.transformFeedbackQueries ) && ( transformFeedbackStreamsLinesTriangles == rhs.transformFeedbackStreamsLinesTriangles ) && ( transformFeedbackRasterizationStreamSelect == rhs.transformFeedbackRasterizationStreamSelect ) && ( transformFeedbackDraw == rhs.transformFeedbackDraw )
```

<a id="sym-1973177"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143652 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT::operator !=(PhysicalDeviceTransformFeedbackPropertiesEXT const & rhs) const
```

AST · строки 143652–143655

```
143654 Возвращает !operator==( rhs )
```

<a id="sym-1973178"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143697 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR(Bool32 unifiedImageLayouts_={},Bool32 unifiedImageLayoutsVideo_={},void * pNext_=nullptr)
```

Границы Ctags · строки 143697–143704

```
143703 Пустое тело функции.
```

<a id="sym-1973179"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143706 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR(PhysicalDeviceUnifiedImageLayoutsFeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973180"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143708 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR(VkPhysicalDeviceUnifiedImageLayoutsFeaturesKHR const & rhs)
```

AST · строки 143708–143711

```
143709 Инициализирует — : PhysicalDeviceUnifiedImageLayoutsFeaturesKHR( *reinterpret_cast<PhysicalDeviceUnifiedImageLayoutsFeaturesKHR const *>( &rhs ) )
143710 Пустое тело функции.
```

<a id="sym-1973181"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143713 · prototype

```
PhysicalDeviceUnifiedImageLayoutsFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator =(PhysicalDeviceUnifiedImageLayoutsFeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973182"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143716 · function

```
PhysicalDeviceUnifiedImageLayoutsFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator =(VkPhysicalDeviceUnifiedImageLayoutsFeaturesKHR const & rhs)
```

Границы Ctags · строки 143716–143720

```
143718 Записывает в *this значение *reinterpret_cast<PhysicalDeviceUnifiedImageLayoutsFeaturesKHR const *>( &rhs )
143719 Возвращает *this
```

<a id="sym-1973183"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143723 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceUnifiedImageLayoutsFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 143723–143727

```
143725 Записывает в pNext значение pNext_
143726 Возвращает *this
```

<a id="sym-1973184"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143729 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceUnifiedImageLayoutsFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 143729–143733

```
143731 Записывает в pNext значение pNext_
143732 Возвращает std::move( *this )
```

<a id="sym-1973185"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::setUnifiedImageLayouts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143735 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceUnifiedImageLayoutsFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::setUnifiedImageLayouts(Bool32 unifiedImageLayouts_)
```

Границы Ctags · строки 143735–143739

```
143737 Записывает в unifiedImageLayouts значение unifiedImageLayouts_
143738 Возвращает *this
```

<a id="sym-1973186"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::setUnifiedImageLayouts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143741 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceUnifiedImageLayoutsFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::setUnifiedImageLayouts(Bool32 unifiedImageLayouts_)
```

Границы Ctags · строки 143741–143745

```
143743 Записывает в unifiedImageLayouts значение unifiedImageLayouts_
143744 Возвращает std::move( *this )
```

<a id="sym-1973187"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::setUnifiedImageLayoutsVideo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143747 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceUnifiedImageLayoutsFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::setUnifiedImageLayoutsVideo(Bool32 unifiedImageLayoutsVideo_)
```

Границы Ctags · строки 143747–143751

```
143749 Записывает в unifiedImageLayoutsVideo значение unifiedImageLayoutsVideo_
143750 Возвращает *this
```

<a id="sym-1973188"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::setUnifiedImageLayoutsVideo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143753 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceUnifiedImageLayoutsFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::setUnifiedImageLayoutsVideo(Bool32 unifiedImageLayoutsVideo_)
```

Границы Ctags · строки 143753–143758

```
143756 Записывает в unifiedImageLayoutsVideo значение unifiedImageLayoutsVideo_
143757 Возвращает std::move( *this )
```

<a id="sym-1973189"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator VkPhysicalDeviceUnifiedImageLayoutsFeaturesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143761 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator VkPhysicalDeviceUnifiedImageLayoutsFeaturesKHR const&() const
```

Границы Ctags · строки 143761–143764

```
143763 Возвращает *reinterpret_cast<const VkPhysicalDeviceUnifiedImageLayoutsFeaturesKHR *>( this )
```

<a id="sym-1973190"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator VkPhysicalDeviceUnifiedImageLayoutsFeaturesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143766 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator VkPhysicalDeviceUnifiedImageLayoutsFeaturesKHR&()
```

Границы Ctags · строки 143766–143769

```
143768 Возвращает *reinterpret_cast<VkPhysicalDeviceUnifiedImageLayoutsFeaturesKHR *>( this )
```

<a id="sym-1973191"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator VkPhysicalDeviceUnifiedImageLayoutsFeaturesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143771 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator VkPhysicalDeviceUnifiedImageLayoutsFeaturesKHR const*() const
```

Границы Ctags · строки 143771–143774

```
143773 Возвращает reinterpret_cast<const VkPhysicalDeviceUnifiedImageLayoutsFeaturesKHR *>( this )
```

<a id="sym-1973192"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator VkPhysicalDeviceUnifiedImageLayoutsFeaturesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143776 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator VkPhysicalDeviceUnifiedImageLayoutsFeaturesKHR*()
```

Границы Ctags · строки 143776–143779

```
143778 Возвращает reinterpret_cast<VkPhysicalDeviceUnifiedImageLayoutsFeaturesKHR *>( this )
```

<a id="sym-1973193"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143782 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, unifiedImageLayouts, unifiedImageLayoutsVideo . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 143782–143785

```
143784 Возвращает std::tie( sType, pNext, unifiedImageLayouts, unifiedImageLayoutsVideo )
```

<a id="sym-1973194"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143789 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator <=>(PhysicalDeviceUnifiedImageLayoutsFeaturesKHR const &) const
```

Явное объявление · строки 143789–143789

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973195"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143791 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator ==(PhysicalDeviceUnifiedImageLayoutsFeaturesKHR const & rhs) const
```

AST · строки 143791–143799

```
143793 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
143794   Возвращает this->reflect() == rhs.reflect()
143795   Ветка препроцессора — # else
143796     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( unifiedImageLayouts == rhs.unifiedImageLayouts ) && ( unifiedImageLayoutsVideo == rhs.unifiedImageLayoutsVideo )
```

<a id="sym-1973196"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143801 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR::operator !=(PhysicalDeviceUnifiedImageLayoutsFeaturesKHR const & rhs) const
```

AST · строки 143801–143804

```
143803 Возвращает !operator==( rhs )
```

<a id="sym-1973197"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::PhysicalDeviceUniformBufferStandardLayoutFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143838 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::PhysicalDeviceUniformBufferStandardLayoutFeatures(Bool32 uniformBufferStandardLayout_={},void * pNext_=nullptr)
```

Границы Ctags · строки 143838–143843

```
143842 Пустое тело функции.
```

<a id="sym-1973198"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::PhysicalDeviceUniformBufferStandardLayoutFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143846 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::PhysicalDeviceUniformBufferStandardLayoutFeatures(PhysicalDeviceUniformBufferStandardLayoutFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973199"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::PhysicalDeviceUniformBufferStandardLayoutFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143848 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::PhysicalDeviceUniformBufferStandardLayoutFeatures(VkPhysicalDeviceUniformBufferStandardLayoutFeatures const & rhs)
```

AST · строки 143848–143851

```
143849 Инициализирует — : PhysicalDeviceUniformBufferStandardLayoutFeatures( *reinterpret_cast<PhysicalDeviceUniformBufferStandardLayoutFeatures const *>( &rhs ) )
143850 Пустое тело функции.
```

<a id="sym-1973200"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143854 · prototype

```
PhysicalDeviceUniformBufferStandardLayoutFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator =(PhysicalDeviceUniformBufferStandardLayoutFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973201"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143857 · function

```
PhysicalDeviceUniformBufferStandardLayoutFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator =(VkPhysicalDeviceUniformBufferStandardLayoutFeatures const & rhs)
```

Границы Ctags · строки 143857–143861

```
143859 Записывает в *this значение *reinterpret_cast<PhysicalDeviceUniformBufferStandardLayoutFeatures const *>( &rhs )
143860 Возвращает *this
```

<a id="sym-1973202"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143864 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceUniformBufferStandardLayoutFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 143864–143868

```
143866 Записывает в pNext значение pNext_
143867 Возвращает *this
```

<a id="sym-1973203"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143870 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceUniformBufferStandardLayoutFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 143870–143874

```
143872 Записывает в pNext значение pNext_
143873 Возвращает std::move( *this )
```

<a id="sym-1973204"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::setUniformBufferStandardLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143876 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceUniformBufferStandardLayoutFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::setUniformBufferStandardLayout(Bool32 uniformBufferStandardLayout_)
```

Границы Ctags · строки 143876–143881

```
143879 Записывает в uniformBufferStandardLayout значение uniformBufferStandardLayout_
143880 Возвращает *this
```

<a id="sym-1973205"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::setUniformBufferStandardLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143883 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceUniformBufferStandardLayoutFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::setUniformBufferStandardLayout(Bool32 uniformBufferStandardLayout_)
```

Границы Ctags · строки 143883–143888

```
143886 Записывает в uniformBufferStandardLayout значение uniformBufferStandardLayout_
143887 Возвращает std::move( *this )
```

<a id="sym-1973206"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator VkPhysicalDeviceUniformBufferStandardLayoutFeatures const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143891 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator VkPhysicalDeviceUniformBufferStandardLayoutFeatures const&() const
```

Границы Ctags · строки 143891–143894

```
143893 Возвращает *reinterpret_cast<const VkPhysicalDeviceUniformBufferStandardLayoutFeatures *>( this )
```

<a id="sym-1973207"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator VkPhysicalDeviceUniformBufferStandardLayoutFeatures&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143896 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator VkPhysicalDeviceUniformBufferStandardLayoutFeatures&()
```

Границы Ctags · строки 143896–143899

```
143898 Возвращает *reinterpret_cast<VkPhysicalDeviceUniformBufferStandardLayoutFeatures *>( this )
```

<a id="sym-1973208"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator VkPhysicalDeviceUniformBufferStandardLayoutFeatures const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143901 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator VkPhysicalDeviceUniformBufferStandardLayoutFeatures const*() const
```

Границы Ctags · строки 143901–143904

```
143903 Возвращает reinterpret_cast<const VkPhysicalDeviceUniformBufferStandardLayoutFeatures *>( this )
```

<a id="sym-1973209"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator VkPhysicalDeviceUniformBufferStandardLayoutFeatures*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143906 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator VkPhysicalDeviceUniformBufferStandardLayoutFeatures*()
```

Границы Ctags · строки 143906–143909

```
143908 Возвращает reinterpret_cast<VkPhysicalDeviceUniformBufferStandardLayoutFeatures *>( this )
```

<a id="sym-1973210"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143912 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, uniformBufferStandardLayout . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 143912–143915

```
143914 Возвращает std::tie( sType, pNext, uniformBufferStandardLayout )
```

<a id="sym-1973211"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143919 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator <=>(PhysicalDeviceUniformBufferStandardLayoutFeatures const &) const
```

Явное объявление · строки 143919–143919

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973212"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143921 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator ==(PhysicalDeviceUniformBufferStandardLayoutFeatures const & rhs) const
```

AST · строки 143921–143928

```
143923 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
143924   Возвращает this->reflect() == rhs.reflect()
143925   Ветка препроцессора — # else
143926     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( uniformBufferStandardLayout == rhs.uniformBufferStandardLayout )
```

<a id="sym-1973213"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143930 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures::operator !=(PhysicalDeviceUniformBufferStandardLayoutFeatures const & rhs) const
```

AST · строки 143930–143933

```
143932 Возвращает !operator==( rhs )
```

<a id="sym-1973214"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::PhysicalDeviceVariablePointersFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143968 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::PhysicalDeviceVariablePointersFeatures(Bool32 variablePointersStorageBuffer_={},Bool32 variablePointers_={},void * pNext_=nullptr)
```

Границы Ctags · строки 143968–143975

```
143974 Пустое тело функции.
```

<a id="sym-1973215"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::PhysicalDeviceVariablePointersFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143977 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::PhysicalDeviceVariablePointersFeatures(PhysicalDeviceVariablePointersFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973216"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::PhysicalDeviceVariablePointersFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143979 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::PhysicalDeviceVariablePointersFeatures(VkPhysicalDeviceVariablePointersFeatures const & rhs)
```

AST · строки 143979–143982

```
143980 Инициализирует — : PhysicalDeviceVariablePointersFeatures( *reinterpret_cast<PhysicalDeviceVariablePointersFeatures const *>( &rhs ) )
143981 Пустое тело функции.
```

<a id="sym-1973217"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143984 · prototype

```
PhysicalDeviceVariablePointersFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator =(PhysicalDeviceVariablePointersFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973218"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143987 · function

```
PhysicalDeviceVariablePointersFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator =(VkPhysicalDeviceVariablePointersFeatures const & rhs)
```

Границы Ctags · строки 143987–143991

```
143989 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVariablePointersFeatures const *>( &rhs )
143990 Возвращает *this
```

<a id="sym-1973219"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 143994 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVariablePointersFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 143994–143998

```
143996 Записывает в pNext значение pNext_
143997 Возвращает *this
```

<a id="sym-1973220"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144000 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVariablePointersFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 144000–144004

```
144002 Записывает в pNext значение pNext_
144003 Возвращает std::move( *this )
```

<a id="sym-1973221"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::setVariablePointersStorageBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144006 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVariablePointersFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::setVariablePointersStorageBuffer(Bool32 variablePointersStorageBuffer_)
```

Границы Ctags · строки 144006–144011

```
144009 Записывает в variablePointersStorageBuffer значение variablePointersStorageBuffer_
144010 Возвращает *this
```

<a id="sym-1973222"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::setVariablePointersStorageBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144013 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVariablePointersFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::setVariablePointersStorageBuffer(Bool32 variablePointersStorageBuffer_)
```

Границы Ctags · строки 144013–144018

```
144016 Записывает в variablePointersStorageBuffer значение variablePointersStorageBuffer_
144017 Возвращает std::move( *this )
```

<a id="sym-1973223"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::setVariablePointers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144020 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVariablePointersFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::setVariablePointers(Bool32 variablePointers_)
```

Границы Ctags · строки 144020–144024

```
144022 Записывает в variablePointers значение variablePointers_
144023 Возвращает *this
```

<a id="sym-1973224"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::setVariablePointers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144026 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVariablePointersFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::setVariablePointers(Bool32 variablePointers_)
```

Границы Ctags · строки 144026–144030

```
144028 Записывает в variablePointers значение variablePointers_
144029 Возвращает std::move( *this )
```

<a id="sym-1973225"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator VkPhysicalDeviceVariablePointersFeatures const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144033 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator VkPhysicalDeviceVariablePointersFeatures const&() const
```

Границы Ctags · строки 144033–144036

```
144035 Возвращает *reinterpret_cast<const VkPhysicalDeviceVariablePointersFeatures *>( this )
```

<a id="sym-1973226"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator VkPhysicalDeviceVariablePointersFeatures&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144038 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator VkPhysicalDeviceVariablePointersFeatures&()
```

Границы Ctags · строки 144038–144041

```
144040 Возвращает *reinterpret_cast<VkPhysicalDeviceVariablePointersFeatures *>( this )
```

<a id="sym-1973227"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator VkPhysicalDeviceVariablePointersFeatures const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144043 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator VkPhysicalDeviceVariablePointersFeatures const*() const
```

Границы Ctags · строки 144043–144046

```
144045 Возвращает reinterpret_cast<const VkPhysicalDeviceVariablePointersFeatures *>( this )
```

<a id="sym-1973228"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator VkPhysicalDeviceVariablePointersFeatures*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144048 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator VkPhysicalDeviceVariablePointersFeatures*()
```

Границы Ctags · строки 144048–144051

```
144050 Возвращает reinterpret_cast<VkPhysicalDeviceVariablePointersFeatures *>( this )
```

<a id="sym-1973229"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144054 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, variablePointersStorageBuffer, variablePointers . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144054–144057

```
144056 Возвращает std::tie( sType, pNext, variablePointersStorageBuffer, variablePointers )
```

<a id="sym-1973230"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144061 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator <=>(PhysicalDeviceVariablePointersFeatures const &) const
```

Явное объявление · строки 144061–144061

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973231"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144063 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator ==(PhysicalDeviceVariablePointersFeatures const & rhs) const
```

AST · строки 144063–144071

```
144065 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
144066   Возвращает this->reflect() == rhs.reflect()
144067   Ветка препроцессора — # else
144068     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( variablePointersStorageBuffer == rhs.variablePointersStorageBuffer ) && ( variablePointers == rhs.variablePointers )
```

<a id="sym-1973232"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144073 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures::operator !=(PhysicalDeviceVariablePointersFeatures const & rhs) const
```

AST · строки 144073–144076

```
144075 Возвращает !operator==( rhs )
```

<a id="sym-1973233"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::PhysicalDeviceVertexAttributeDivisorFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144114 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::PhysicalDeviceVertexAttributeDivisorFeatures(Bool32 vertexAttributeInstanceRateDivisor_={},Bool32 vertexAttributeInstanceRateZeroDivisor_={},void * pNext_=nullptr)
```

Границы Ctags · строки 144114–144121

```
144120 Пустое тело функции.
```

<a id="sym-1973234"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::PhysicalDeviceVertexAttributeDivisorFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144123 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::PhysicalDeviceVertexAttributeDivisorFeatures(PhysicalDeviceVertexAttributeDivisorFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973235"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::PhysicalDeviceVertexAttributeDivisorFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144125 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::PhysicalDeviceVertexAttributeDivisorFeatures(VkPhysicalDeviceVertexAttributeDivisorFeatures const & rhs)
```

AST · строки 144125–144128

```
144126 Инициализирует — : PhysicalDeviceVertexAttributeDivisorFeatures( *reinterpret_cast<PhysicalDeviceVertexAttributeDivisorFeatures const *>( &rhs ) )
144127 Пустое тело функции.
```

<a id="sym-1973236"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144130 · prototype

```
PhysicalDeviceVertexAttributeDivisorFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator =(PhysicalDeviceVertexAttributeDivisorFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973237"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144133 · function

```
PhysicalDeviceVertexAttributeDivisorFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator =(VkPhysicalDeviceVertexAttributeDivisorFeatures const & rhs)
```

Границы Ctags · строки 144133–144137

```
144135 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVertexAttributeDivisorFeatures const *>( &rhs )
144136 Возвращает *this
```

<a id="sym-1973238"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144140 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVertexAttributeDivisorFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 144140–144144

```
144142 Записывает в pNext значение pNext_
144143 Возвращает *this
```

<a id="sym-1973239"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144146 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVertexAttributeDivisorFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 144146–144150

```
144148 Записывает в pNext значение pNext_
144149 Возвращает std::move( *this )
```

<a id="sym-1973240"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::setVertexAttributeInstanceRateDivisor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144152 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVertexAttributeDivisorFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::setVertexAttributeInstanceRateDivisor(Bool32 vertexAttributeInstanceRateDivisor_)
```

Границы Ctags · строки 144152–144157

```
144155 Записывает в vertexAttributeInstanceRateDivisor значение vertexAttributeInstanceRateDivisor_
144156 Возвращает *this
```

<a id="sym-1973241"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::setVertexAttributeInstanceRateDivisor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144160 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVertexAttributeDivisorFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::setVertexAttributeInstanceRateDivisor(Bool32 vertexAttributeInstanceRateDivisor_)
```

AST · строки 144160–144165

```
144163 Записывает в vertexAttributeInstanceRateDivisor значение vertexAttributeInstanceRateDivisor_
144164 Возвращает std::move( *this )
```

<a id="sym-1973242"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::setVertexAttributeInstanceRateZeroDivisor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144168 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVertexAttributeDivisorFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::setVertexAttributeInstanceRateZeroDivisor(Bool32 vertexAttributeInstanceRateZeroDivisor_)
```

AST · строки 144168–144173

```
144171 Записывает в vertexAttributeInstanceRateZeroDivisor значение vertexAttributeInstanceRateZeroDivisor_
144172 Возвращает *this
```

<a id="sym-1973243"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::setVertexAttributeInstanceRateZeroDivisor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144176 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVertexAttributeDivisorFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::setVertexAttributeInstanceRateZeroDivisor(Bool32 vertexAttributeInstanceRateZeroDivisor_)
```

AST · строки 144176–144181

```
144179 Записывает в vertexAttributeInstanceRateZeroDivisor значение vertexAttributeInstanceRateZeroDivisor_
144180 Возвращает std::move( *this )
```

<a id="sym-1973244"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator VkPhysicalDeviceVertexAttributeDivisorFeatures const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144184 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator VkPhysicalDeviceVertexAttributeDivisorFeatures const&() const
```

Границы Ctags · строки 144184–144187

```
144186 Возвращает *reinterpret_cast<const VkPhysicalDeviceVertexAttributeDivisorFeatures *>( this )
```

<a id="sym-1973245"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator VkPhysicalDeviceVertexAttributeDivisorFeatures&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144189 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator VkPhysicalDeviceVertexAttributeDivisorFeatures&()
```

Границы Ctags · строки 144189–144192

```
144191 Возвращает *reinterpret_cast<VkPhysicalDeviceVertexAttributeDivisorFeatures *>( this )
```

<a id="sym-1973246"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator VkPhysicalDeviceVertexAttributeDivisorFeatures const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144194 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator VkPhysicalDeviceVertexAttributeDivisorFeatures const*() const
```

Границы Ctags · строки 144194–144197

```
144196 Возвращает reinterpret_cast<const VkPhysicalDeviceVertexAttributeDivisorFeatures *>( this )
```

<a id="sym-1973247"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator VkPhysicalDeviceVertexAttributeDivisorFeatures*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144199 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator VkPhysicalDeviceVertexAttributeDivisorFeatures*()
```

Границы Ctags · строки 144199–144202

```
144201 Возвращает reinterpret_cast<VkPhysicalDeviceVertexAttributeDivisorFeatures *>( this )
```

<a id="sym-1973248"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144205 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, vertexAttributeInstanceRateDivisor, vertexAttributeInstanceRateZeroDivisor . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144205–144208

```
144207 Возвращает std::tie( sType, pNext, vertexAttributeInstanceRateDivisor, vertexAttributeInstanceRateZeroDivisor )
```

<a id="sym-1973249"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144212 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator <=>(PhysicalDeviceVertexAttributeDivisorFeatures const &) const
```

Явное объявление · строки 144212–144212

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973250"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144214 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator ==(PhysicalDeviceVertexAttributeDivisorFeatures const & rhs) const
```

AST · строки 144214–144222

```
144216 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
144217   Возвращает this->reflect() == rhs.reflect()
144218   Ветка препроцессора — # else
144219     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( vertexAttributeInstanceRateDivisor == rhs.vertexAttributeInstanceRateDivisor ) && ( vertexAttributeInstanceRateZeroDivisor == rhs.vertexAttributeInstanceRateZeroDivisor )
```

<a id="sym-1973251"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144224 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures::operator !=(PhysicalDeviceVertexAttributeDivisorFeatures const & rhs) const
```

AST · строки 144224–144227

```
144226 Возвращает !operator==( rhs )
```

<a id="sym-1973252"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::PhysicalDeviceVertexAttributeDivisorProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144264 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::PhysicalDeviceVertexAttributeDivisorProperties(uint32_t maxVertexAttribDivisor_={},Bool32 supportsNonZeroFirstInstance_={},void * pNext_=nullptr)
```

Границы Ctags · строки 144264–144271

```
144270 Пустое тело функции.
```

<a id="sym-1973253"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::PhysicalDeviceVertexAttributeDivisorProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144274 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::PhysicalDeviceVertexAttributeDivisorProperties(PhysicalDeviceVertexAttributeDivisorProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973254"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::PhysicalDeviceVertexAttributeDivisorProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144276 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::PhysicalDeviceVertexAttributeDivisorProperties(VkPhysicalDeviceVertexAttributeDivisorProperties const & rhs)
```

AST · строки 144276–144279

```
144277 Инициализирует — : PhysicalDeviceVertexAttributeDivisorProperties( *reinterpret_cast<PhysicalDeviceVertexAttributeDivisorProperties const *>( &rhs ) )
144278 Пустое тело функции.
```

<a id="sym-1973255"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144281 · prototype

```
PhysicalDeviceVertexAttributeDivisorProperties & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator =(PhysicalDeviceVertexAttributeDivisorProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973256"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144284 · function

```
PhysicalDeviceVertexAttributeDivisorProperties & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator =(VkPhysicalDeviceVertexAttributeDivisorProperties const & rhs)
```

Границы Ctags · строки 144284–144288

```
144286 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVertexAttributeDivisorProperties const *>( &rhs )
144287 Возвращает *this
```

<a id="sym-1973257"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator VkPhysicalDeviceVertexAttributeDivisorProperties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144290 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator VkPhysicalDeviceVertexAttributeDivisorProperties const&() const
```

Границы Ctags · строки 144290–144293

```
144292 Возвращает *reinterpret_cast<const VkPhysicalDeviceVertexAttributeDivisorProperties *>( this )
```

<a id="sym-1973258"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator VkPhysicalDeviceVertexAttributeDivisorProperties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144295 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator VkPhysicalDeviceVertexAttributeDivisorProperties&()
```

Границы Ctags · строки 144295–144298

```
144297 Возвращает *reinterpret_cast<VkPhysicalDeviceVertexAttributeDivisorProperties *>( this )
```

<a id="sym-1973259"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator VkPhysicalDeviceVertexAttributeDivisorProperties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144300 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator VkPhysicalDeviceVertexAttributeDivisorProperties const*() const
```

Границы Ctags · строки 144300–144303

```
144302 Возвращает reinterpret_cast<const VkPhysicalDeviceVertexAttributeDivisorProperties *>( this )
```

<a id="sym-1973260"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator VkPhysicalDeviceVertexAttributeDivisorProperties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144305 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator VkPhysicalDeviceVertexAttributeDivisorProperties*()
```

Границы Ctags · строки 144305–144308

```
144307 Возвращает reinterpret_cast<VkPhysicalDeviceVertexAttributeDivisorProperties *>( this )
```

<a id="sym-1973261"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144311 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxVertexAttribDivisor, supportsNonZeroFirstInstance . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144311–144314

```
144313 Возвращает std::tie( sType, pNext, maxVertexAttribDivisor, supportsNonZeroFirstInstance )
```

<a id="sym-1973262"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144318 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator <=>(PhysicalDeviceVertexAttributeDivisorProperties const &) const
```

Явное объявление · строки 144318–144318

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973263"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144320 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator ==(PhysicalDeviceVertexAttributeDivisorProperties const & rhs) const
```

AST · строки 144320–144328

```
144322 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
144323   Возвращает this->reflect() == rhs.reflect()
144324   Ветка препроцессора — # else
144325     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( maxVertexAttribDivisor == rhs.maxVertexAttribDivisor ) && ( supportsNonZeroFirstInstance == rhs.supportsNonZeroFirstInstance )
```

<a id="sym-1973264"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144330 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties::operator !=(PhysicalDeviceVertexAttributeDivisorProperties const & rhs) const
```

AST · строки 144330–144333

```
144332 Возвращает !operator==( rhs )
```

<a id="sym-1973265"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::PhysicalDeviceVertexAttributeDivisorPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144369 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::PhysicalDeviceVertexAttributeDivisorPropertiesEXT(uint32_t maxVertexAttribDivisor_={},void * pNext_=nullptr)
```

Границы Ctags · строки 144369–144373

```
144372 Пустое тело функции.
```

<a id="sym-1973266"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::PhysicalDeviceVertexAttributeDivisorPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144376 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::PhysicalDeviceVertexAttributeDivisorPropertiesEXT(PhysicalDeviceVertexAttributeDivisorPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973267"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::PhysicalDeviceVertexAttributeDivisorPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144378 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::PhysicalDeviceVertexAttributeDivisorPropertiesEXT(VkPhysicalDeviceVertexAttributeDivisorPropertiesEXT const & rhs)
```

AST · строки 144378–144381

```
144379 Инициализирует — : PhysicalDeviceVertexAttributeDivisorPropertiesEXT( *reinterpret_cast<PhysicalDeviceVertexAttributeDivisorPropertiesEXT const *>( &rhs ) )
144380 Пустое тело функции.
```

<a id="sym-1973268"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144384 · prototype

```
PhysicalDeviceVertexAttributeDivisorPropertiesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator =(PhysicalDeviceVertexAttributeDivisorPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973269"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144387 · function

```
PhysicalDeviceVertexAttributeDivisorPropertiesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator =(VkPhysicalDeviceVertexAttributeDivisorPropertiesEXT const & rhs)
```

Границы Ctags · строки 144387–144391

```
144389 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVertexAttributeDivisorPropertiesEXT const *>( &rhs )
144390 Возвращает *this
```

<a id="sym-1973270"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator VkPhysicalDeviceVertexAttributeDivisorPropertiesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144393 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator VkPhysicalDeviceVertexAttributeDivisorPropertiesEXT const&() const
```

Границы Ctags · строки 144393–144396

```
144395 Возвращает *reinterpret_cast<const VkPhysicalDeviceVertexAttributeDivisorPropertiesEXT *>( this )
```

<a id="sym-1973271"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator VkPhysicalDeviceVertexAttributeDivisorPropertiesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144398 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator VkPhysicalDeviceVertexAttributeDivisorPropertiesEXT&()
```

Границы Ctags · строки 144398–144401

```
144400 Возвращает *reinterpret_cast<VkPhysicalDeviceVertexAttributeDivisorPropertiesEXT *>( this )
```

<a id="sym-1973272"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator VkPhysicalDeviceVertexAttributeDivisorPropertiesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144403 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator VkPhysicalDeviceVertexAttributeDivisorPropertiesEXT const*() const
```

Границы Ctags · строки 144403–144406

```
144405 Возвращает reinterpret_cast<const VkPhysicalDeviceVertexAttributeDivisorPropertiesEXT *>( this )
```

<a id="sym-1973273"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator VkPhysicalDeviceVertexAttributeDivisorPropertiesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144408 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator VkPhysicalDeviceVertexAttributeDivisorPropertiesEXT*()
```

Границы Ctags · строки 144408–144411

```
144410 Возвращает reinterpret_cast<VkPhysicalDeviceVertexAttributeDivisorPropertiesEXT *>( this )
```

<a id="sym-1973274"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144414 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, maxVertexAttribDivisor . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144414–144417

```
144416 Возвращает std::tie( sType, pNext, maxVertexAttribDivisor )
```

<a id="sym-1973275"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144421 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator <=>(PhysicalDeviceVertexAttributeDivisorPropertiesEXT const &) const
```

Явное объявление · строки 144421–144421

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973276"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144423 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator ==(PhysicalDeviceVertexAttributeDivisorPropertiesEXT const & rhs) const
```

AST · строки 144423–144430

```
144425 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
144426   Возвращает this->reflect() == rhs.reflect()
144427   Ветка препроцессора — # else
144428     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( maxVertexAttribDivisor == rhs.maxVertexAttribDivisor )
```

<a id="sym-1973277"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144432 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT::operator !=(PhysicalDeviceVertexAttributeDivisorPropertiesEXT const & rhs) const
```

AST · строки 144432–144435

```
144434 Возвращает !operator==( rhs )
```

<a id="sym-1973278"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144468 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT(Bool32 vertexAttributeRobustness_={},void * pNext_=nullptr)
```

Границы Ctags · строки 144468–144473

```
144472 Пустое тело функции.
```

<a id="sym-1973279"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144476 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT(PhysicalDeviceVertexAttributeRobustnessFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973280"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144478 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT(VkPhysicalDeviceVertexAttributeRobustnessFeaturesEXT const & rhs)
```

AST · строки 144478–144481

```
144479 Инициализирует — : PhysicalDeviceVertexAttributeRobustnessFeaturesEXT( *reinterpret_cast<PhysicalDeviceVertexAttributeRobustnessFeaturesEXT const *>( &rhs ) )
144480 Пустое тело функции.
```

<a id="sym-1973281"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144484 · prototype

```
PhysicalDeviceVertexAttributeRobustnessFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator =(PhysicalDeviceVertexAttributeRobustnessFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973282"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144487 · function

```
PhysicalDeviceVertexAttributeRobustnessFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator =(VkPhysicalDeviceVertexAttributeRobustnessFeaturesEXT const & rhs)
```

Границы Ctags · строки 144487–144491

```
144489 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVertexAttributeRobustnessFeaturesEXT const *>( &rhs )
144490 Возвращает *this
```

<a id="sym-1973283"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144494 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVertexAttributeRobustnessFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 144494–144498

```
144496 Записывает в pNext значение pNext_
144497 Возвращает *this
```

<a id="sym-1973284"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144500 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVertexAttributeRobustnessFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 144500–144504

```
144502 Записывает в pNext значение pNext_
144503 Возвращает std::move( *this )
```

<a id="sym-1973285"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::setVertexAttributeRobustness

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144506 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVertexAttributeRobustnessFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::setVertexAttributeRobustness(Bool32 vertexAttributeRobustness_)
```

Границы Ctags · строки 144506–144511

```
144509 Записывает в vertexAttributeRobustness значение vertexAttributeRobustness_
144510 Возвращает *this
```

<a id="sym-1973286"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::setVertexAttributeRobustness

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144513 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVertexAttributeRobustnessFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::setVertexAttributeRobustness(Bool32 vertexAttributeRobustness_)
```

Границы Ctags · строки 144513–144518

```
144516 Записывает в vertexAttributeRobustness значение vertexAttributeRobustness_
144517 Возвращает std::move( *this )
```

<a id="sym-1973287"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator VkPhysicalDeviceVertexAttributeRobustnessFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144521 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator VkPhysicalDeviceVertexAttributeRobustnessFeaturesEXT const&() const
```

Границы Ctags · строки 144521–144524

```
144523 Возвращает *reinterpret_cast<const VkPhysicalDeviceVertexAttributeRobustnessFeaturesEXT *>( this )
```

<a id="sym-1973288"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator VkPhysicalDeviceVertexAttributeRobustnessFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144526 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator VkPhysicalDeviceVertexAttributeRobustnessFeaturesEXT&()
```

Границы Ctags · строки 144526–144529

```
144528 Возвращает *reinterpret_cast<VkPhysicalDeviceVertexAttributeRobustnessFeaturesEXT *>( this )
```

<a id="sym-1973289"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator VkPhysicalDeviceVertexAttributeRobustnessFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144531 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator VkPhysicalDeviceVertexAttributeRobustnessFeaturesEXT const*() const
```

Границы Ctags · строки 144531–144534

```
144533 Возвращает reinterpret_cast<const VkPhysicalDeviceVertexAttributeRobustnessFeaturesEXT *>( this )
```

<a id="sym-1973290"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator VkPhysicalDeviceVertexAttributeRobustnessFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144536 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator VkPhysicalDeviceVertexAttributeRobustnessFeaturesEXT*()
```

Границы Ctags · строки 144536–144539

```
144538 Возвращает reinterpret_cast<VkPhysicalDeviceVertexAttributeRobustnessFeaturesEXT *>( this )
```

<a id="sym-1973291"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144542 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, vertexAttributeRobustness . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144542–144545

```
144544 Возвращает std::tie( sType, pNext, vertexAttributeRobustness )
```

<a id="sym-1973292"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144549 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator <=>(PhysicalDeviceVertexAttributeRobustnessFeaturesEXT const &) const
```

Явное объявление · строки 144549–144549

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973293"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144551 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator ==(PhysicalDeviceVertexAttributeRobustnessFeaturesEXT const & rhs) const
```

AST · строки 144551–144558

```
144553 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
144554   Возвращает this->reflect() == rhs.reflect()
144555   Ветка препроцессора — # else
144556     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( vertexAttributeRobustness == rhs.vertexAttributeRobustness )
```

<a id="sym-1973294"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144560 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT::operator !=(PhysicalDeviceVertexAttributeRobustnessFeaturesEXT const & rhs) const
```

AST · строки 144560–144563

```
144562 Возвращает !operator==( rhs )
```

<a id="sym-1973295"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::PhysicalDeviceVertexInputDynamicStateFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144596 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::PhysicalDeviceVertexInputDynamicStateFeaturesEXT(Bool32 vertexInputDynamicState_={},void * pNext_=nullptr)
```

Границы Ctags · строки 144596–144600

```
144599 Пустое тело функции.
```

<a id="sym-1973296"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::PhysicalDeviceVertexInputDynamicStateFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144603 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::PhysicalDeviceVertexInputDynamicStateFeaturesEXT(PhysicalDeviceVertexInputDynamicStateFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973297"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::PhysicalDeviceVertexInputDynamicStateFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144605 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::PhysicalDeviceVertexInputDynamicStateFeaturesEXT(VkPhysicalDeviceVertexInputDynamicStateFeaturesEXT const & rhs)
```

AST · строки 144605–144608

```
144606 Инициализирует — : PhysicalDeviceVertexInputDynamicStateFeaturesEXT( *reinterpret_cast<PhysicalDeviceVertexInputDynamicStateFeaturesEXT const *>( &rhs ) )
144607 Пустое тело функции.
```

<a id="sym-1973298"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144610 · prototype

```
PhysicalDeviceVertexInputDynamicStateFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator =(PhysicalDeviceVertexInputDynamicStateFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973299"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144613 · function

```
PhysicalDeviceVertexInputDynamicStateFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator =(VkPhysicalDeviceVertexInputDynamicStateFeaturesEXT const & rhs)
```

Границы Ctags · строки 144613–144617

```
144615 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVertexInputDynamicStateFeaturesEXT const *>( &rhs )
144616 Возвращает *this
```

<a id="sym-1973300"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144620 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVertexInputDynamicStateFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 144620–144624

```
144622 Записывает в pNext значение pNext_
144623 Возвращает *this
```

<a id="sym-1973301"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144626 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVertexInputDynamicStateFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 144626–144630

```
144628 Записывает в pNext значение pNext_
144629 Возвращает std::move( *this )
```

<a id="sym-1973302"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::setVertexInputDynamicState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144632 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVertexInputDynamicStateFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::setVertexInputDynamicState(Bool32 vertexInputDynamicState_)
```

Границы Ctags · строки 144632–144637

```
144635 Записывает в vertexInputDynamicState значение vertexInputDynamicState_
144636 Возвращает *this
```

<a id="sym-1973303"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::setVertexInputDynamicState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144639 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVertexInputDynamicStateFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::setVertexInputDynamicState(Bool32 vertexInputDynamicState_)
```

Границы Ctags · строки 144639–144644

```
144642 Записывает в vertexInputDynamicState значение vertexInputDynamicState_
144643 Возвращает std::move( *this )
```

<a id="sym-1973304"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator VkPhysicalDeviceVertexInputDynamicStateFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144647 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator VkPhysicalDeviceVertexInputDynamicStateFeaturesEXT const&() const
```

Границы Ctags · строки 144647–144650

```
144649 Возвращает *reinterpret_cast<const VkPhysicalDeviceVertexInputDynamicStateFeaturesEXT *>( this )
```

<a id="sym-1973305"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator VkPhysicalDeviceVertexInputDynamicStateFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144652 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator VkPhysicalDeviceVertexInputDynamicStateFeaturesEXT&()
```

Границы Ctags · строки 144652–144655

```
144654 Возвращает *reinterpret_cast<VkPhysicalDeviceVertexInputDynamicStateFeaturesEXT *>( this )
```

<a id="sym-1973306"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator VkPhysicalDeviceVertexInputDynamicStateFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144657 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator VkPhysicalDeviceVertexInputDynamicStateFeaturesEXT const*() const
```

Границы Ctags · строки 144657–144660

```
144659 Возвращает reinterpret_cast<const VkPhysicalDeviceVertexInputDynamicStateFeaturesEXT *>( this )
```

<a id="sym-1973307"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator VkPhysicalDeviceVertexInputDynamicStateFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144662 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator VkPhysicalDeviceVertexInputDynamicStateFeaturesEXT*()
```

Границы Ctags · строки 144662–144665

```
144664 Возвращает reinterpret_cast<VkPhysicalDeviceVertexInputDynamicStateFeaturesEXT *>( this )
```

<a id="sym-1973308"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144668 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, vertexInputDynamicState . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144668–144671

```
144670 Возвращает std::tie( sType, pNext, vertexInputDynamicState )
```

<a id="sym-1973309"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144675 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator <=>(PhysicalDeviceVertexInputDynamicStateFeaturesEXT const &) const
```

Явное объявление · строки 144675–144675

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973310"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144677 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator ==(PhysicalDeviceVertexInputDynamicStateFeaturesEXT const & rhs) const
```

AST · строки 144677–144684

```
144679 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
144680   Возвращает this->reflect() == rhs.reflect()
144681   Ветка препроцессора — # else
144682     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( vertexInputDynamicState == rhs.vertexInputDynamicState )
```

<a id="sym-1973311"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144686 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT::operator !=(PhysicalDeviceVertexInputDynamicStateFeaturesEXT const & rhs) const
```

AST · строки 144686–144689

```
144688 Возвращает !operator==( rhs )
```

<a id="sym-1973312"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::PhysicalDeviceVideoDecodeVP9FeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144722 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::PhysicalDeviceVideoDecodeVP9FeaturesKHR(Bool32 videoDecodeVP9_={},void * pNext_=nullptr)
```

Границы Ctags · строки 144722–144726

```
144725 Пустое тело функции.
```

<a id="sym-1973313"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::PhysicalDeviceVideoDecodeVP9FeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144728 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::PhysicalDeviceVideoDecodeVP9FeaturesKHR(PhysicalDeviceVideoDecodeVP9FeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973314"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::PhysicalDeviceVideoDecodeVP9FeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144730 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::PhysicalDeviceVideoDecodeVP9FeaturesKHR(VkPhysicalDeviceVideoDecodeVP9FeaturesKHR const & rhs)
```

AST · строки 144730–144733

```
144731 Инициализирует — : PhysicalDeviceVideoDecodeVP9FeaturesKHR( *reinterpret_cast<PhysicalDeviceVideoDecodeVP9FeaturesKHR const *>( &rhs ) )
144732 Пустое тело функции.
```

<a id="sym-1973315"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144735 · prototype

```
PhysicalDeviceVideoDecodeVP9FeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator =(PhysicalDeviceVideoDecodeVP9FeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973316"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144738 · function

```
PhysicalDeviceVideoDecodeVP9FeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator =(VkPhysicalDeviceVideoDecodeVP9FeaturesKHR const & rhs)
```

Границы Ctags · строки 144738–144742

```
144740 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVideoDecodeVP9FeaturesKHR const *>( &rhs )
144741 Возвращает *this
```

<a id="sym-1973317"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144745 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoDecodeVP9FeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 144745–144749

```
144747 Записывает в pNext значение pNext_
144748 Возвращает *this
```

<a id="sym-1973318"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144751 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoDecodeVP9FeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 144751–144755

```
144753 Записывает в pNext значение pNext_
144754 Возвращает std::move( *this )
```

<a id="sym-1973319"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::setVideoDecodeVP9

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144757 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoDecodeVP9FeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::setVideoDecodeVP9(Bool32 videoDecodeVP9_)
```

Границы Ctags · строки 144757–144761

```
144759 Записывает в videoDecodeVP9 значение videoDecodeVP9_
144760 Возвращает *this
```

<a id="sym-1973320"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::setVideoDecodeVP9

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144763 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoDecodeVP9FeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::setVideoDecodeVP9(Bool32 videoDecodeVP9_)
```

Границы Ctags · строки 144763–144767

```
144765 Записывает в videoDecodeVP9 значение videoDecodeVP9_
144766 Возвращает std::move( *this )
```

<a id="sym-1973321"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator VkPhysicalDeviceVideoDecodeVP9FeaturesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144770 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator VkPhysicalDeviceVideoDecodeVP9FeaturesKHR const&() const
```

Границы Ctags · строки 144770–144773

```
144772 Возвращает *reinterpret_cast<const VkPhysicalDeviceVideoDecodeVP9FeaturesKHR *>( this )
```

<a id="sym-1973322"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator VkPhysicalDeviceVideoDecodeVP9FeaturesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144775 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator VkPhysicalDeviceVideoDecodeVP9FeaturesKHR&()
```

Границы Ctags · строки 144775–144778

```
144777 Возвращает *reinterpret_cast<VkPhysicalDeviceVideoDecodeVP9FeaturesKHR *>( this )
```

<a id="sym-1973323"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator VkPhysicalDeviceVideoDecodeVP9FeaturesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144780 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator VkPhysicalDeviceVideoDecodeVP9FeaturesKHR const*() const
```

Границы Ctags · строки 144780–144783

```
144782 Возвращает reinterpret_cast<const VkPhysicalDeviceVideoDecodeVP9FeaturesKHR *>( this )
```

<a id="sym-1973324"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator VkPhysicalDeviceVideoDecodeVP9FeaturesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144785 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator VkPhysicalDeviceVideoDecodeVP9FeaturesKHR*()
```

Границы Ctags · строки 144785–144788

```
144787 Возвращает reinterpret_cast<VkPhysicalDeviceVideoDecodeVP9FeaturesKHR *>( this )
```

<a id="sym-1973325"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144791 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, videoDecodeVP9 . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144791–144794

```
144793 Возвращает std::tie( sType, pNext, videoDecodeVP9 )
```

<a id="sym-1973326"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144798 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator <=>(PhysicalDeviceVideoDecodeVP9FeaturesKHR const &) const
```

Явное объявление · строки 144798–144798

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973327"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144800 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator ==(PhysicalDeviceVideoDecodeVP9FeaturesKHR const & rhs) const
```

AST · строки 144800–144807

```
144802 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
144803   Возвращает this->reflect() == rhs.reflect()
144804   Ветка препроцессора — # else
144805     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( videoDecodeVP9 == rhs.videoDecodeVP9 )
```

<a id="sym-1973328"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144809 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR::operator !=(PhysicalDeviceVideoDecodeVP9FeaturesKHR const & rhs) const
```

AST · строки 144809–144812

```
144811 Возвращает !operator==( rhs )
```

<a id="sym-1973329"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::PhysicalDeviceVideoEncodeAV1FeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144845 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::PhysicalDeviceVideoEncodeAV1FeaturesKHR(Bool32 videoEncodeAV1_={},void * pNext_=nullptr)
```

Границы Ctags · строки 144845–144849

```
144848 Пустое тело функции.
```

<a id="sym-1973330"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::PhysicalDeviceVideoEncodeAV1FeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144851 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::PhysicalDeviceVideoEncodeAV1FeaturesKHR(PhysicalDeviceVideoEncodeAV1FeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973331"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::PhysicalDeviceVideoEncodeAV1FeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144853 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::PhysicalDeviceVideoEncodeAV1FeaturesKHR(VkPhysicalDeviceVideoEncodeAV1FeaturesKHR const & rhs)
```

AST · строки 144853–144856

```
144854 Инициализирует — : PhysicalDeviceVideoEncodeAV1FeaturesKHR( *reinterpret_cast<PhysicalDeviceVideoEncodeAV1FeaturesKHR const *>( &rhs ) )
144855 Пустое тело функции.
```

<a id="sym-1973332"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144858 · prototype

```
PhysicalDeviceVideoEncodeAV1FeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator =(PhysicalDeviceVideoEncodeAV1FeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973333"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144861 · function

```
PhysicalDeviceVideoEncodeAV1FeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator =(VkPhysicalDeviceVideoEncodeAV1FeaturesKHR const & rhs)
```

Границы Ctags · строки 144861–144865

```
144863 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVideoEncodeAV1FeaturesKHR const *>( &rhs )
144864 Возвращает *this
```

<a id="sym-1973334"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144868 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeAV1FeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 144868–144872

```
144870 Записывает в pNext значение pNext_
144871 Возвращает *this
```

<a id="sym-1973335"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144874 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeAV1FeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 144874–144878

```
144876 Записывает в pNext значение pNext_
144877 Возвращает std::move( *this )
```

<a id="sym-1973336"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::setVideoEncodeAV1

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144880 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeAV1FeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::setVideoEncodeAV1(Bool32 videoEncodeAV1_)
```

Границы Ctags · строки 144880–144884

```
144882 Записывает в videoEncodeAV1 значение videoEncodeAV1_
144883 Возвращает *this
```

<a id="sym-1973337"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::setVideoEncodeAV1

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144886 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeAV1FeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::setVideoEncodeAV1(Bool32 videoEncodeAV1_)
```

Границы Ctags · строки 144886–144890

```
144888 Записывает в videoEncodeAV1 значение videoEncodeAV1_
144889 Возвращает std::move( *this )
```

<a id="sym-1973338"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator VkPhysicalDeviceVideoEncodeAV1FeaturesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144893 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator VkPhysicalDeviceVideoEncodeAV1FeaturesKHR const&() const
```

Границы Ctags · строки 144893–144896

```
144895 Возвращает *reinterpret_cast<const VkPhysicalDeviceVideoEncodeAV1FeaturesKHR *>( this )
```

<a id="sym-1973339"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator VkPhysicalDeviceVideoEncodeAV1FeaturesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144898 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator VkPhysicalDeviceVideoEncodeAV1FeaturesKHR&()
```

Границы Ctags · строки 144898–144901

```
144900 Возвращает *reinterpret_cast<VkPhysicalDeviceVideoEncodeAV1FeaturesKHR *>( this )
```

<a id="sym-1973340"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator VkPhysicalDeviceVideoEncodeAV1FeaturesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144903 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator VkPhysicalDeviceVideoEncodeAV1FeaturesKHR const*() const
```

Границы Ctags · строки 144903–144906

```
144905 Возвращает reinterpret_cast<const VkPhysicalDeviceVideoEncodeAV1FeaturesKHR *>( this )
```

<a id="sym-1973341"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator VkPhysicalDeviceVideoEncodeAV1FeaturesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144908 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator VkPhysicalDeviceVideoEncodeAV1FeaturesKHR*()
```

Границы Ctags · строки 144908–144911

```
144910 Возвращает reinterpret_cast<VkPhysicalDeviceVideoEncodeAV1FeaturesKHR *>( this )
```

<a id="sym-1973342"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144914 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, videoEncodeAV1 . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144914–144917

```
144916 Возвращает std::tie( sType, pNext, videoEncodeAV1 )
```

<a id="sym-1973343"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144921 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator <=>(PhysicalDeviceVideoEncodeAV1FeaturesKHR const &) const
```

Явное объявление · строки 144921–144921

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973344"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144923 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator ==(PhysicalDeviceVideoEncodeAV1FeaturesKHR const & rhs) const
```

AST · строки 144923–144930

```
144925 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
144926   Возвращает this->reflect() == rhs.reflect()
144927   Ветка препроцессора — # else
144928     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( videoEncodeAV1 == rhs.videoEncodeAV1 )
```

<a id="sym-1973345"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144932 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR::operator !=(PhysicalDeviceVideoEncodeAV1FeaturesKHR const & rhs) const
```

AST · строки 144932–144935

```
144934 Возвращает !operator==( rhs )
```

<a id="sym-1973346"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144968 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR(Bool32 videoEncodeIntraRefresh_={},void * pNext_=nullptr)
```

Границы Ctags · строки 144968–144972

```
144971 Пустое тело функции.
```

<a id="sym-1973347"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144975 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR(PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973348"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144977 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR(VkPhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR const & rhs)
```

AST · строки 144977–144980

```
144978 Инициализирует — : PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR( *reinterpret_cast<PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR const *>( &rhs ) )
144979 Пустое тело функции.
```

<a id="sym-1973349"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144982 · prototype

```
PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator =(PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973350"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144985 · function

```
PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator =(VkPhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR const & rhs)
```

Границы Ctags · строки 144985–144989

```
144987 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR const *>( &rhs )
144988 Возвращает *this
```

<a id="sym-1973351"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144992 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 144992–144996

```
144994 Записывает в pNext значение pNext_
144995 Возвращает *this
```

<a id="sym-1973352"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 144998 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 144998–145002

```
145000 Записывает в pNext значение pNext_
145001 Возвращает std::move( *this )
```

<a id="sym-1973353"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::setVideoEncodeIntraRefresh

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145004 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::setVideoEncodeIntraRefresh(Bool32 videoEncodeIntraRefresh_)
```

Границы Ctags · строки 145004–145009

```
145007 Записывает в videoEncodeIntraRefresh значение videoEncodeIntraRefresh_
145008 Возвращает *this
```

<a id="sym-1973354"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::setVideoEncodeIntraRefresh

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145011 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::setVideoEncodeIntraRefresh(Bool32 videoEncodeIntraRefresh_)
```

Границы Ctags · строки 145011–145016

```
145014 Записывает в videoEncodeIntraRefresh значение videoEncodeIntraRefresh_
145015 Возвращает std::move( *this )
```

<a id="sym-1973355"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator VkPhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145019 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator VkPhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR const&() const
```

Границы Ctags · строки 145019–145022

```
145021 Возвращает *reinterpret_cast<const VkPhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR *>( this )
```

<a id="sym-1973356"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator VkPhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145024 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator VkPhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR&()
```

Границы Ctags · строки 145024–145027

```
145026 Возвращает *reinterpret_cast<VkPhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR *>( this )
```

<a id="sym-1973357"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator VkPhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145029 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator VkPhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR const*() const
```

Границы Ctags · строки 145029–145032

```
145031 Возвращает reinterpret_cast<const VkPhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR *>( this )
```

<a id="sym-1973358"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator VkPhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145034 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator VkPhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR*()
```

Границы Ctags · строки 145034–145037

```
145036 Возвращает reinterpret_cast<VkPhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR *>( this )
```

<a id="sym-1973359"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145040 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, videoEncodeIntraRefresh . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 145040–145043

```
145042 Возвращает std::tie( sType, pNext, videoEncodeIntraRefresh )
```

<a id="sym-1973360"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145047 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator <=>(PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR const &) const
```

Явное объявление · строки 145047–145047

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973361"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145049 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator ==(PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR const & rhs) const
```

AST · строки 145049–145056

```
145051 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
145052   Возвращает this->reflect() == rhs.reflect()
145053   Ветка препроцессора — # else
145054     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( videoEncodeIntraRefresh == rhs.videoEncodeIntraRefresh )
```

<a id="sym-1973362"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145058 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR::operator !=(PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR const & rhs) const
```

AST · строки 145058–145061

```
145060 Возвращает !operator==( rhs )
```

<a id="sym-1973363"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::VideoProfileInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145093 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::VideoProfileInfoKHR(VideoCodecOperationFlagBitsKHR videoCodecOperation_=VideoCodecOperationFlagBitsKHR::eNone,VideoChromaSubsamplingFlagsKHR chromaSubsampling_={},VideoComponentBitDepthFlagsKHR lumaBitDepth_={},VideoComponentBitDepthFlagsKHR chromaBitDepth_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 145093–145104

```
145103 Пустое тело функции.
```

<a id="sym-1973364"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::VideoProfileInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145106 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::VideoProfileInfoKHR(VideoProfileInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973365"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::VideoProfileInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145108 · function

```
VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::VideoProfileInfoKHR(VkVideoProfileInfoKHR const & rhs)
```

AST · строки 145108–145110

```
145108 Инициализирует — : VideoProfileInfoKHR( *reinterpret_cast<VideoProfileInfoKHR const *>( &rhs ) )
145109 Пустое тело функции.
```

<a id="sym-1973366"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145112 · prototype

```
VideoProfileInfoKHR & VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator =(VideoProfileInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973367"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145115 · function

```
VideoProfileInfoKHR & VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator =(VkVideoProfileInfoKHR const & rhs)
```

Границы Ctags · строки 145115–145119

```
145117 Записывает в *this значение *reinterpret_cast<VideoProfileInfoKHR const *>( &rhs )
145118 Возвращает *this
```

<a id="sym-1973368"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145122 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoProfileInfoKHR & VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 145122–145126

```
145124 Записывает в pNext значение pNext_
145125 Возвращает *this
```

<a id="sym-1973369"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145128 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoProfileInfoKHR && VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 145128–145132

```
145130 Записывает в pNext значение pNext_
145131 Возвращает std::move( *this )
```

<a id="sym-1973370"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setVideoCodecOperation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145134 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoProfileInfoKHR & VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setVideoCodecOperation(VideoCodecOperationFlagBitsKHR videoCodecOperation_)
```

Границы Ctags · строки 145134–145138

```
145136 Записывает в videoCodecOperation значение videoCodecOperation_
145137 Возвращает *this
```

<a id="sym-1973371"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setVideoCodecOperation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145140 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoProfileInfoKHR && VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setVideoCodecOperation(VideoCodecOperationFlagBitsKHR videoCodecOperation_)
```

Границы Ctags · строки 145140–145144

```
145142 Записывает в videoCodecOperation значение videoCodecOperation_
145143 Возвращает std::move( *this )
```

<a id="sym-1973372"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setChromaSubsampling

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145146 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoProfileInfoKHR & VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setChromaSubsampling(VideoChromaSubsamplingFlagsKHR chromaSubsampling_)
```

Границы Ctags · строки 145146–145150

```
145148 Записывает в chromaSubsampling значение chromaSubsampling_
145149 Возвращает *this
```

<a id="sym-1973373"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setChromaSubsampling

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145152 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoProfileInfoKHR && VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setChromaSubsampling(VideoChromaSubsamplingFlagsKHR chromaSubsampling_)
```

Границы Ctags · строки 145152–145156

```
145154 Записывает в chromaSubsampling значение chromaSubsampling_
145155 Возвращает std::move( *this )
```

<a id="sym-1973374"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setLumaBitDepth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145158 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoProfileInfoKHR & VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setLumaBitDepth(VideoComponentBitDepthFlagsKHR lumaBitDepth_)
```

Границы Ctags · строки 145158–145162

```
145160 Записывает в lumaBitDepth значение lumaBitDepth_
145161 Возвращает *this
```

<a id="sym-1973375"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setLumaBitDepth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145164 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoProfileInfoKHR && VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setLumaBitDepth(VideoComponentBitDepthFlagsKHR lumaBitDepth_)
```

Границы Ctags · строки 145164–145168

```
145166 Записывает в lumaBitDepth значение lumaBitDepth_
145167 Возвращает std::move( *this )
```

<a id="sym-1973376"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setChromaBitDepth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145170 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoProfileInfoKHR & VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setChromaBitDepth(VideoComponentBitDepthFlagsKHR chromaBitDepth_)
```

Границы Ctags · строки 145170–145174

```
145172 Записывает в chromaBitDepth значение chromaBitDepth_
145173 Возвращает *this
```

<a id="sym-1973377"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setChromaBitDepth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145176 · function

```
VULKAN_HPP_CONSTEXPR_14 VideoProfileInfoKHR && VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::setChromaBitDepth(VideoComponentBitDepthFlagsKHR chromaBitDepth_)
```

Границы Ctags · строки 145176–145180

```
145178 Записывает в chromaBitDepth значение chromaBitDepth_
145179 Возвращает std::move( *this )
```

<a id="sym-1973378"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator VkVideoProfileInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145183 · function

```
VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator VkVideoProfileInfoKHR const&() const
```

Границы Ctags · строки 145183–145186

```
145185 Возвращает *reinterpret_cast<const VkVideoProfileInfoKHR *>( this )
```

<a id="sym-1973379"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator VkVideoProfileInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145188 · function

```
VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator VkVideoProfileInfoKHR&()
```

Границы Ctags · строки 145188–145191

```
145190 Возвращает *reinterpret_cast<VkVideoProfileInfoKHR *>( this )
```

<a id="sym-1973380"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator VkVideoProfileInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145193 · function

```
VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator VkVideoProfileInfoKHR const*() const
```

Границы Ctags · строки 145193–145196

```
145195 Возвращает reinterpret_cast<const VkVideoProfileInfoKHR *>( this )
```

<a id="sym-1973381"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator VkVideoProfileInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145198 · function

```
VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator VkVideoProfileInfoKHR*()
```

Границы Ctags · строки 145198–145201

```
145200 Возвращает reinterpret_cast<VkVideoProfileInfoKHR *>( this )
```

<a id="sym-1973382"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145210 · function

```
std::tuple<StructureType const &,const void * const &,VideoCodecOperationFlagBitsKHR const &,VideoChromaSubsamplingFlagsKHR const &,VideoComponentBitDepthFlagsKHR const &,VideoComponentBitDepthFlagsKHR const &> VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, videoCodecOperation, chromaSubsampling, lumaBitDepth, chromaBitDepth . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145210–145213

```
145212 Возвращает std::tie( sType, pNext, videoCodecOperation, chromaSubsampling, lumaBitDepth, chromaBitDepth )
```

<a id="sym-1973383"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145217 · prototype

```
auto VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator <=>(VideoProfileInfoKHR const &) const
```

Явное объявление · строки 145217–145217

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973384"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145219 · function

```
bool VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator ==(VideoProfileInfoKHR const & rhs) const
```

AST · строки 145219–145227

```
145221 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
145222   Возвращает this->reflect() == rhs.reflect()
145223   Ветка препроцессора — # else
145224     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( videoCodecOperation == rhs.videoCodecOperation ) && ( chromaSubsampling == rhs.chromaSubsampling ) && ( lumaBitDepth == rhs.lumaBitDepth ) && ( chromaBitDepth == rhs.chromaBitDepth )
```

<a id="sym-1973385"></a>

## VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145229 · function

```
bool VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR::operator !=(VideoProfileInfoKHR const & rhs) const
```

AST · строки 145229–145232

```
145231 Возвращает !operator==( rhs )
```

<a id="sym-1973386"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::PhysicalDeviceVideoEncodeQualityLevelInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145268 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::PhysicalDeviceVideoEncodeQualityLevelInfoKHR(const VideoProfileInfoKHR * pVideoProfile_={},uint32_t qualityLevel_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 145268–145275

```
145274 Пустое тело функции.
```

<a id="sym-1973387"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::PhysicalDeviceVideoEncodeQualityLevelInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145277 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::PhysicalDeviceVideoEncodeQualityLevelInfoKHR(PhysicalDeviceVideoEncodeQualityLevelInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973388"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::PhysicalDeviceVideoEncodeQualityLevelInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145279 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::PhysicalDeviceVideoEncodeQualityLevelInfoKHR(VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR const & rhs)
```

AST · строки 145279–145282

```
145280 Инициализирует — : PhysicalDeviceVideoEncodeQualityLevelInfoKHR( *reinterpret_cast<PhysicalDeviceVideoEncodeQualityLevelInfoKHR const *>( &rhs ) )
145281 Пустое тело функции.
```

<a id="sym-1973389"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145284 · prototype

```
PhysicalDeviceVideoEncodeQualityLevelInfoKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator =(PhysicalDeviceVideoEncodeQualityLevelInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973390"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145287 · function

```
PhysicalDeviceVideoEncodeQualityLevelInfoKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator =(VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR const & rhs)
```

Границы Ctags · строки 145287–145291

```
145289 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVideoEncodeQualityLevelInfoKHR const *>( &rhs )
145290 Возвращает *this
```

<a id="sym-1973391"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145294 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeQualityLevelInfoKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 145294–145298

```
145296 Записывает в pNext значение pNext_
145297 Возвращает *this
```

<a id="sym-1973392"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145300 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeQualityLevelInfoKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 145300–145304

```
145302 Записывает в pNext значение pNext_
145303 Возвращает std::move( *this )
```

<a id="sym-1973393"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::setPVideoProfile

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145306 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeQualityLevelInfoKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::setPVideoProfile(const VideoProfileInfoKHR * pVideoProfile_)
```

Границы Ctags · строки 145306–145310

```
145308 Записывает в pVideoProfile значение pVideoProfile_
145309 Возвращает *this
```

<a id="sym-1973394"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::setPVideoProfile

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145312 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeQualityLevelInfoKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::setPVideoProfile(const VideoProfileInfoKHR * pVideoProfile_)
```

Границы Ctags · строки 145312–145317

```
145315 Записывает в pVideoProfile значение pVideoProfile_
145316 Возвращает std::move( *this )
```

<a id="sym-1973395"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::setQualityLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145319 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeQualityLevelInfoKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::setQualityLevel(uint32_t qualityLevel_)
```

Границы Ctags · строки 145319–145323

```
145321 Записывает в qualityLevel значение qualityLevel_
145322 Возвращает *this
```

<a id="sym-1973396"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::setQualityLevel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145325 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeQualityLevelInfoKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::setQualityLevel(uint32_t qualityLevel_)
```

Границы Ctags · строки 145325–145329

```
145327 Записывает в qualityLevel значение qualityLevel_
145328 Возвращает std::move( *this )
```

<a id="sym-1973397"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145332 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR const&() const
```

Границы Ctags · строки 145332–145335

```
145334 Возвращает *reinterpret_cast<const VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR *>( this )
```

<a id="sym-1973398"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145337 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR&()
```

Границы Ctags · строки 145337–145340

```
145339 Возвращает *reinterpret_cast<VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR *>( this )
```

<a id="sym-1973399"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145342 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR const*() const
```

Границы Ctags · строки 145342–145345

```
145344 Возвращает reinterpret_cast<const VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR *>( this )
```

<a id="sym-1973400"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145347 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR*()
```

Границы Ctags · строки 145347–145350

```
145349 Возвращает reinterpret_cast<VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR *>( this )
```

<a id="sym-1973401"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145353 · function

```
std::tuple<StructureType const &,const void * const &,const VideoProfileInfoKHR * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pVideoProfile, qualityLevel . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 145353–145356

```
145355 Возвращает std::tie( sType, pNext, pVideoProfile, qualityLevel )
```

<a id="sym-1973402"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145360 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator <=>(PhysicalDeviceVideoEncodeQualityLevelInfoKHR const &) const
```

Явное объявление · строки 145360–145360

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973403"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145362 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator ==(PhysicalDeviceVideoEncodeQualityLevelInfoKHR const & rhs) const
```

AST · строки 145362–145369

```
145364 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
145365   Возвращает this->reflect() == rhs.reflect()
145366   Ветка препроцессора — # else
145367     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pVideoProfile == rhs.pVideoProfile ) && ( qualityLevel == rhs.qualityLevel )
```

<a id="sym-1973404"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145371 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR::operator !=(PhysicalDeviceVideoEncodeQualityLevelInfoKHR const & rhs) const
```

AST · строки 145371–145374

```
145373 Возвращает !operator==( rhs )
```

<a id="sym-1973405"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145408 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR(Bool32 videoEncodeQuantizationMap_={},void * pNext_=nullptr)
```

Границы Ctags · строки 145408–145413

```
145412 Пустое тело функции.
```

<a id="sym-1973406"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145416 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR(PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973407"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145418 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR(VkPhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR const & rhs)
```

AST · строки 145418–145421

```
145419 Инициализирует — : PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR( *reinterpret_cast<PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR const *>( &rhs ) )
145420 Пустое тело функции.
```

<a id="sym-1973408"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145424 · prototype

```
PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator =(PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973409"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145427 · function

```
PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator =(VkPhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR const & rhs)
```

Границы Ctags · строки 145427–145431

```
145429 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR const *>( &rhs )
145430 Возвращает *this
```

<a id="sym-1973410"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145434 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 145434–145438

```
145436 Записывает в pNext значение pNext_
145437 Возвращает *this
```

<a id="sym-1973411"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145440 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 145440–145444

```
145442 Записывает в pNext значение pNext_
145443 Возвращает std::move( *this )
```

<a id="sym-1973412"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::setVideoEncodeQuantizationMap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145446 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::setVideoEncodeQuantizationMap(Bool32 videoEncodeQuantizationMap_)
```

Границы Ctags · строки 145446–145451

```
145449 Записывает в videoEncodeQuantizationMap значение videoEncodeQuantizationMap_
145450 Возвращает *this
```

<a id="sym-1973413"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::setVideoEncodeQuantizationMap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145453 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::setVideoEncodeQuantizationMap(Bool32 videoEncodeQuantizationMap_)
```

Границы Ctags · строки 145453–145458

```
145456 Записывает в videoEncodeQuantizationMap значение videoEncodeQuantizationMap_
145457 Возвращает std::move( *this )
```

<a id="sym-1973414"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator VkPhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145461 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator VkPhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR const&() const
```

Границы Ctags · строки 145461–145464

```
145463 Возвращает *reinterpret_cast<const VkPhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR *>( this )
```

<a id="sym-1973415"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator VkPhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145466 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator VkPhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR&()
```

Границы Ctags · строки 145466–145469

```
145468 Возвращает *reinterpret_cast<VkPhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR *>( this )
```

<a id="sym-1973416"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator VkPhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145471 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator VkPhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR const*() const
```

Границы Ctags · строки 145471–145474

```
145473 Возвращает reinterpret_cast<const VkPhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR *>( this )
```

<a id="sym-1973417"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator VkPhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145476 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator VkPhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR*()
```

Границы Ctags · строки 145476–145479

```
145478 Возвращает reinterpret_cast<VkPhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR *>( this )
```

<a id="sym-1973418"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145482 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, videoEncodeQuantizationMap . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 145482–145485

```
145484 Возвращает std::tie( sType, pNext, videoEncodeQuantizationMap )
```

<a id="sym-1973419"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145489 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator <=>(PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR const &) const
```

Явное объявление · строки 145489–145489

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973420"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145491 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator ==(PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR const & rhs) const
```

AST · строки 145491–145498

```
145493 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
145494   Возвращает this->reflect() == rhs.reflect()
145495   Ветка препроцессора — # else
145496     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( videoEncodeQuantizationMap == rhs.videoEncodeQuantizationMap )
```

<a id="sym-1973421"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145500 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR::operator !=(PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR const & rhs) const
```

AST · строки 145500–145503

```
145502 Возвращает !operator==( rhs )
```

<a id="sym-1973422"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145536 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE(Bool32 videoEncodeRgbConversion_={},void * pNext_=nullptr)
```

Границы Ctags · строки 145536–145541

```
145540 Пустое тело функции.
```

<a id="sym-1973423"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145544 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE(PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973424"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145546 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE(VkPhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE const & rhs)
```

AST · строки 145546–145549

```
145547 Инициализирует — : PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE( *reinterpret_cast<PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE const *>( &rhs ) )
145548 Пустое тело функции.
```

<a id="sym-1973425"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145552 · prototype

```
PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator =(PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973426"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145555 · function

```
PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator =(VkPhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE const & rhs)
```

Границы Ctags · строки 145555–145559

```
145557 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE const *>( &rhs )
145558 Возвращает *this
```

<a id="sym-1973427"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145562 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::setPNext(void * pNext_)
```

Границы Ctags · строки 145562–145566

```
145564 Записывает в pNext значение pNext_
145565 Возвращает *this
```

<a id="sym-1973428"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145568 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::setPNext(void * pNext_)
```

Границы Ctags · строки 145568–145572

```
145570 Записывает в pNext значение pNext_
145571 Возвращает std::move( *this )
```

<a id="sym-1973429"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::setVideoEncodeRgbConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145574 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::setVideoEncodeRgbConversion(Bool32 videoEncodeRgbConversion_)
```

Границы Ctags · строки 145574–145579

```
145577 Записывает в videoEncodeRgbConversion значение videoEncodeRgbConversion_
145578 Возвращает *this
```

<a id="sym-1973430"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::setVideoEncodeRgbConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145581 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::setVideoEncodeRgbConversion(Bool32 videoEncodeRgbConversion_)
```

Границы Ctags · строки 145581–145586

```
145584 Записывает в videoEncodeRgbConversion значение videoEncodeRgbConversion_
145585 Возвращает std::move( *this )
```

<a id="sym-1973431"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator VkPhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145589 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator VkPhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE const&() const
```

Границы Ctags · строки 145589–145592

```
145591 Возвращает *reinterpret_cast<const VkPhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE *>( this )
```

<a id="sym-1973432"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator VkPhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145594 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator VkPhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE&()
```

Границы Ctags · строки 145594–145597

```
145596 Возвращает *reinterpret_cast<VkPhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE *>( this )
```

<a id="sym-1973433"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator VkPhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145599 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator VkPhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE const*() const
```

Границы Ctags · строки 145599–145602

```
145601 Возвращает reinterpret_cast<const VkPhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE *>( this )
```

<a id="sym-1973434"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator VkPhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145604 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator VkPhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE*()
```

Границы Ctags · строки 145604–145607

```
145606 Возвращает reinterpret_cast<VkPhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE *>( this )
```

<a id="sym-1973435"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145610 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, videoEncodeRgbConversion . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 145610–145613

```
145612 Возвращает std::tie( sType, pNext, videoEncodeRgbConversion )
```

<a id="sym-1973436"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145617 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator <=>(PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE const &) const
```

Явное объявление · строки 145617–145617

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973437"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145619 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator ==(PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE const & rhs) const
```

AST · строки 145619–145626

```
145621 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
145622   Возвращает this->reflect() == rhs.reflect()
145623   Ветка препроцессора — # else
145624     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( videoEncodeRgbConversion == rhs.videoEncodeRgbConversion )
```

<a id="sym-1973438"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145628 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE::operator !=(PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE const & rhs) const
```

AST · строки 145628–145631

```
145630 Возвращает !operator==( rhs )
```

<a id="sym-1973439"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::PhysicalDeviceVideoFormatInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145664 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::PhysicalDeviceVideoFormatInfoKHR(ImageUsageFlags imageUsage_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 145664–145668

```
145667 Пустое тело функции.
```

<a id="sym-1973440"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::PhysicalDeviceVideoFormatInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145670 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::PhysicalDeviceVideoFormatInfoKHR(PhysicalDeviceVideoFormatInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973441"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::PhysicalDeviceVideoFormatInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145672 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::PhysicalDeviceVideoFormatInfoKHR(VkPhysicalDeviceVideoFormatInfoKHR const & rhs)
```

AST · строки 145672–145675

```
145673 Инициализирует — : PhysicalDeviceVideoFormatInfoKHR( *reinterpret_cast<PhysicalDeviceVideoFormatInfoKHR const *>( &rhs ) )
145674 Пустое тело функции.
```

<a id="sym-1973442"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145677 · prototype

```
PhysicalDeviceVideoFormatInfoKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator =(PhysicalDeviceVideoFormatInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973443"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145680 · function

```
PhysicalDeviceVideoFormatInfoKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator =(VkPhysicalDeviceVideoFormatInfoKHR const & rhs)
```

Границы Ctags · строки 145680–145684

```
145682 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVideoFormatInfoKHR const *>( &rhs )
145683 Возвращает *this
```

<a id="sym-1973444"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145687 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoFormatInfoKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 145687–145691

```
145689 Записывает в pNext значение pNext_
145690 Возвращает *this
```

<a id="sym-1973445"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145693 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoFormatInfoKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 145693–145697

```
145695 Записывает в pNext значение pNext_
145696 Возвращает std::move( *this )
```

<a id="sym-1973446"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::setImageUsage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145699 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoFormatInfoKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::setImageUsage(ImageUsageFlags imageUsage_)
```

Границы Ctags · строки 145699–145703

```
145701 Записывает в imageUsage значение imageUsage_
145702 Возвращает *this
```

<a id="sym-1973447"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::setImageUsage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145705 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoFormatInfoKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::setImageUsage(ImageUsageFlags imageUsage_)
```

Границы Ctags · строки 145705–145709

```
145707 Записывает в imageUsage значение imageUsage_
145708 Возвращает std::move( *this )
```

<a id="sym-1973448"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator VkPhysicalDeviceVideoFormatInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145712 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator VkPhysicalDeviceVideoFormatInfoKHR const&() const
```

Границы Ctags · строки 145712–145715

```
145714 Возвращает *reinterpret_cast<const VkPhysicalDeviceVideoFormatInfoKHR *>( this )
```

<a id="sym-1973449"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator VkPhysicalDeviceVideoFormatInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145717 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator VkPhysicalDeviceVideoFormatInfoKHR&()
```

Границы Ctags · строки 145717–145720

```
145719 Возвращает *reinterpret_cast<VkPhysicalDeviceVideoFormatInfoKHR *>( this )
```

<a id="sym-1973450"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator VkPhysicalDeviceVideoFormatInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145722 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator VkPhysicalDeviceVideoFormatInfoKHR const*() const
```

Границы Ctags · строки 145722–145725

```
145724 Возвращает reinterpret_cast<const VkPhysicalDeviceVideoFormatInfoKHR *>( this )
```

<a id="sym-1973451"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator VkPhysicalDeviceVideoFormatInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145727 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator VkPhysicalDeviceVideoFormatInfoKHR*()
```

Границы Ctags · строки 145727–145730

```
145729 Возвращает reinterpret_cast<VkPhysicalDeviceVideoFormatInfoKHR *>( this )
```

<a id="sym-1973452"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145733 · function

```
std::tuple<StructureType const &,const void * const &,ImageUsageFlags const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, imageUsage . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 145733–145736

```
145735 Возвращает std::tie( sType, pNext, imageUsage )
```

<a id="sym-1973453"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145740 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator <=>(PhysicalDeviceVideoFormatInfoKHR const &) const
```

Явное объявление · строки 145740–145740

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973454"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145742 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator ==(PhysicalDeviceVideoFormatInfoKHR const & rhs) const
```

AST · строки 145742–145749

```
145744 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
145745   Возвращает this->reflect() == rhs.reflect()
145746   Ветка препроцессора — # else
145747     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( imageUsage == rhs.imageUsage )
```

<a id="sym-1973455"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145751 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR::operator !=(PhysicalDeviceVideoFormatInfoKHR const & rhs) const
```

AST · строки 145751–145754

```
145753 Возвращает !operator==( rhs )
```

<a id="sym-1973456"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::PhysicalDeviceVideoMaintenance1FeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145787 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::PhysicalDeviceVideoMaintenance1FeaturesKHR(Bool32 videoMaintenance1_={},void * pNext_=nullptr)
```

Границы Ctags · строки 145787–145791

```
145790 Пустое тело функции.
```

<a id="sym-1973457"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::PhysicalDeviceVideoMaintenance1FeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145793 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::PhysicalDeviceVideoMaintenance1FeaturesKHR(PhysicalDeviceVideoMaintenance1FeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973458"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::PhysicalDeviceVideoMaintenance1FeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145795 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::PhysicalDeviceVideoMaintenance1FeaturesKHR(VkPhysicalDeviceVideoMaintenance1FeaturesKHR const & rhs)
```

AST · строки 145795–145798

```
145796 Инициализирует — : PhysicalDeviceVideoMaintenance1FeaturesKHR( *reinterpret_cast<PhysicalDeviceVideoMaintenance1FeaturesKHR const *>( &rhs ) )
145797 Пустое тело функции.
```

<a id="sym-1973459"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145800 · prototype

```
PhysicalDeviceVideoMaintenance1FeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator =(PhysicalDeviceVideoMaintenance1FeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973460"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145803 · function

```
PhysicalDeviceVideoMaintenance1FeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator =(VkPhysicalDeviceVideoMaintenance1FeaturesKHR const & rhs)
```

Границы Ctags · строки 145803–145807

```
145805 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVideoMaintenance1FeaturesKHR const *>( &rhs )
145806 Возвращает *this
```

<a id="sym-1973461"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145810 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoMaintenance1FeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 145810–145814

```
145812 Записывает в pNext значение pNext_
145813 Возвращает *this
```

<a id="sym-1973462"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145816 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoMaintenance1FeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 145816–145820

```
145818 Записывает в pNext значение pNext_
145819 Возвращает std::move( *this )
```

<a id="sym-1973463"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::setVideoMaintenance1

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145822 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoMaintenance1FeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::setVideoMaintenance1(Bool32 videoMaintenance1_)
```

Границы Ctags · строки 145822–145826

```
145824 Записывает в videoMaintenance1 значение videoMaintenance1_
145825 Возвращает *this
```

<a id="sym-1973464"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::setVideoMaintenance1

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145828 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoMaintenance1FeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::setVideoMaintenance1(Bool32 videoMaintenance1_)
```

Границы Ctags · строки 145828–145832

```
145830 Записывает в videoMaintenance1 значение videoMaintenance1_
145831 Возвращает std::move( *this )
```

<a id="sym-1973465"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator VkPhysicalDeviceVideoMaintenance1FeaturesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145835 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator VkPhysicalDeviceVideoMaintenance1FeaturesKHR const&() const
```

Границы Ctags · строки 145835–145838

```
145837 Возвращает *reinterpret_cast<const VkPhysicalDeviceVideoMaintenance1FeaturesKHR *>( this )
```

<a id="sym-1973466"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator VkPhysicalDeviceVideoMaintenance1FeaturesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145840 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator VkPhysicalDeviceVideoMaintenance1FeaturesKHR&()
```

Границы Ctags · строки 145840–145843

```
145842 Возвращает *reinterpret_cast<VkPhysicalDeviceVideoMaintenance1FeaturesKHR *>( this )
```

<a id="sym-1973467"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator VkPhysicalDeviceVideoMaintenance1FeaturesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145845 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator VkPhysicalDeviceVideoMaintenance1FeaturesKHR const*() const
```

Границы Ctags · строки 145845–145848

```
145847 Возвращает reinterpret_cast<const VkPhysicalDeviceVideoMaintenance1FeaturesKHR *>( this )
```

<a id="sym-1973468"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator VkPhysicalDeviceVideoMaintenance1FeaturesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145850 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator VkPhysicalDeviceVideoMaintenance1FeaturesKHR*()
```

Границы Ctags · строки 145850–145853

```
145852 Возвращает reinterpret_cast<VkPhysicalDeviceVideoMaintenance1FeaturesKHR *>( this )
```

<a id="sym-1973469"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145856 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, videoMaintenance1 . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 145856–145859

```
145858 Возвращает std::tie( sType, pNext, videoMaintenance1 )
```

<a id="sym-1973470"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145863 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator <=>(PhysicalDeviceVideoMaintenance1FeaturesKHR const &) const
```

Явное объявление · строки 145863–145863

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973471"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145865 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator ==(PhysicalDeviceVideoMaintenance1FeaturesKHR const & rhs) const
```

AST · строки 145865–145872

```
145867 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
145868   Возвращает this->reflect() == rhs.reflect()
145869   Ветка препроцессора — # else
145870     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( videoMaintenance1 == rhs.videoMaintenance1 )
```

<a id="sym-1973472"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145874 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR::operator !=(PhysicalDeviceVideoMaintenance1FeaturesKHR const & rhs) const
```

AST · строки 145874–145877

```
145876 Возвращает !operator==( rhs )
```

<a id="sym-1973473"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::PhysicalDeviceVideoMaintenance2FeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145910 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::PhysicalDeviceVideoMaintenance2FeaturesKHR(Bool32 videoMaintenance2_={},void * pNext_=nullptr)
```

Границы Ctags · строки 145910–145914

```
145913 Пустое тело функции.
```

<a id="sym-1973474"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::PhysicalDeviceVideoMaintenance2FeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145916 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::PhysicalDeviceVideoMaintenance2FeaturesKHR(PhysicalDeviceVideoMaintenance2FeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973475"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::PhysicalDeviceVideoMaintenance2FeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145918 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::PhysicalDeviceVideoMaintenance2FeaturesKHR(VkPhysicalDeviceVideoMaintenance2FeaturesKHR const & rhs)
```

AST · строки 145918–145921

```
145919 Инициализирует — : PhysicalDeviceVideoMaintenance2FeaturesKHR( *reinterpret_cast<PhysicalDeviceVideoMaintenance2FeaturesKHR const *>( &rhs ) )
145920 Пустое тело функции.
```

<a id="sym-1973476"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145923 · prototype

```
PhysicalDeviceVideoMaintenance2FeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator =(PhysicalDeviceVideoMaintenance2FeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973477"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145926 · function

```
PhysicalDeviceVideoMaintenance2FeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator =(VkPhysicalDeviceVideoMaintenance2FeaturesKHR const & rhs)
```

Границы Ctags · строки 145926–145930

```
145928 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVideoMaintenance2FeaturesKHR const *>( &rhs )
145929 Возвращает *this
```

<a id="sym-1973478"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145933 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoMaintenance2FeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 145933–145937

```
145935 Записывает в pNext значение pNext_
145936 Возвращает *this
```

<a id="sym-1973479"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145939 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoMaintenance2FeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 145939–145943

```
145941 Записывает в pNext значение pNext_
145942 Возвращает std::move( *this )
```

<a id="sym-1973480"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::setVideoMaintenance2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145945 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoMaintenance2FeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::setVideoMaintenance2(Bool32 videoMaintenance2_)
```

Границы Ctags · строки 145945–145949

```
145947 Записывает в videoMaintenance2 значение videoMaintenance2_
145948 Возвращает *this
```

<a id="sym-1973481"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::setVideoMaintenance2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145951 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVideoMaintenance2FeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::setVideoMaintenance2(Bool32 videoMaintenance2_)
```

Границы Ctags · строки 145951–145955

```
145953 Записывает в videoMaintenance2 значение videoMaintenance2_
145954 Возвращает std::move( *this )
```

<a id="sym-1973482"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator VkPhysicalDeviceVideoMaintenance2FeaturesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145958 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator VkPhysicalDeviceVideoMaintenance2FeaturesKHR const&() const
```

Границы Ctags · строки 145958–145961

```
145960 Возвращает *reinterpret_cast<const VkPhysicalDeviceVideoMaintenance2FeaturesKHR *>( this )
```

<a id="sym-1973483"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator VkPhysicalDeviceVideoMaintenance2FeaturesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145963 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator VkPhysicalDeviceVideoMaintenance2FeaturesKHR&()
```

Границы Ctags · строки 145963–145966

```
145965 Возвращает *reinterpret_cast<VkPhysicalDeviceVideoMaintenance2FeaturesKHR *>( this )
```

<a id="sym-1973484"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator VkPhysicalDeviceVideoMaintenance2FeaturesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145968 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator VkPhysicalDeviceVideoMaintenance2FeaturesKHR const*() const
```

Границы Ctags · строки 145968–145971

```
145970 Возвращает reinterpret_cast<const VkPhysicalDeviceVideoMaintenance2FeaturesKHR *>( this )
```

<a id="sym-1973485"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator VkPhysicalDeviceVideoMaintenance2FeaturesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145973 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator VkPhysicalDeviceVideoMaintenance2FeaturesKHR*()
```

Границы Ctags · строки 145973–145976

```
145975 Возвращает reinterpret_cast<VkPhysicalDeviceVideoMaintenance2FeaturesKHR *>( this )
```

<a id="sym-1973486"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145979 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, videoMaintenance2 . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 145979–145982

```
145981 Возвращает std::tie( sType, pNext, videoMaintenance2 )
```

<a id="sym-1973487"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145986 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator <=>(PhysicalDeviceVideoMaintenance2FeaturesKHR const &) const
```

Явное объявление · строки 145986–145986

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973488"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145988 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator ==(PhysicalDeviceVideoMaintenance2FeaturesKHR const & rhs) const
```

AST · строки 145988–145995

```
145990 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
145991   Возвращает this->reflect() == rhs.reflect()
145992   Ветка препроцессора — # else
145993     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( videoMaintenance2 == rhs.videoMaintenance2 )
```

<a id="sym-1973489"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 145997 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR::operator !=(PhysicalDeviceVideoMaintenance2FeaturesKHR const & rhs) const
```

AST · строки 145997–146000

```
145999 Возвращает !operator==( rhs )
```

<a id="sym-1973490"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::PhysicalDeviceVulkan11Features

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146033 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::PhysicalDeviceVulkan11Features(Bool32 storageBuffer16BitAccess_={},Bool32 uniformAndStorageBuffer16BitAccess_={},Bool32 storagePushConstant16_={},Bool32 storageInputOutput16_={},Bool32 multiview_={},Bool32 multiviewGeometryShader_={},Bool32 multiviewTessellationShader_={},Bool32 variablePointersStorageBuffer_={},Bool32 variablePointers_={},Bool32 protectedMemory_={},Bool32 samplerYcbcrConversion_={},Bool32 shaderDrawParameters_={},void * pNext_=nullptr)
```

Границы Ctags · строки 146033–146060

```
146059 Пустое тело функции.
```

<a id="sym-1973491"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::PhysicalDeviceVulkan11Features

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146062 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::PhysicalDeviceVulkan11Features(PhysicalDeviceVulkan11Features const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973492"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::PhysicalDeviceVulkan11Features

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146064 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::PhysicalDeviceVulkan11Features(VkPhysicalDeviceVulkan11Features const & rhs)
```

AST · строки 146064–146067

```
146065 Инициализирует — : PhysicalDeviceVulkan11Features( *reinterpret_cast<PhysicalDeviceVulkan11Features const *>( &rhs ) )
146066 Пустое тело функции.
```

<a id="sym-1973493"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146069 · prototype

```
PhysicalDeviceVulkan11Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator =(PhysicalDeviceVulkan11Features const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973494"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146072 · function

```
PhysicalDeviceVulkan11Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator =(VkPhysicalDeviceVulkan11Features const & rhs)
```

Границы Ctags · строки 146072–146076

```
146074 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVulkan11Features const *>( &rhs )
146075 Возвращает *this
```

<a id="sym-1973495"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146079 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setPNext(void * pNext_)
```

Границы Ctags · строки 146079–146083

```
146081 Записывает в pNext значение pNext_
146082 Возвращает *this
```

<a id="sym-1973496"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146085 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setPNext(void * pNext_)
```

Границы Ctags · строки 146085–146089

```
146087 Записывает в pNext значение pNext_
146088 Возвращает std::move( *this )
```

<a id="sym-1973497"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setStorageBuffer16BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146091 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setStorageBuffer16BitAccess(Bool32 storageBuffer16BitAccess_)
```

Границы Ctags · строки 146091–146095

```
146093 Записывает в storageBuffer16BitAccess значение storageBuffer16BitAccess_
146094 Возвращает *this
```

<a id="sym-1973498"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setStorageBuffer16BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146097 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setStorageBuffer16BitAccess(Bool32 storageBuffer16BitAccess_)
```

Границы Ctags · строки 146097–146101

```
146099 Записывает в storageBuffer16BitAccess значение storageBuffer16BitAccess_
146100 Возвращает std::move( *this )
```

<a id="sym-1973499"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setUniformAndStorageBuffer16BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146103 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setUniformAndStorageBuffer16BitAccess(Bool32 uniformAndStorageBuffer16BitAccess_)
```

Границы Ctags · строки 146103–146108

```
146106 Записывает в uniformAndStorageBuffer16BitAccess значение uniformAndStorageBuffer16BitAccess_
146107 Возвращает *this
```

<a id="sym-1973500"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setUniformAndStorageBuffer16BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146110 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setUniformAndStorageBuffer16BitAccess(Bool32 uniformAndStorageBuffer16BitAccess_)
```

Границы Ctags · строки 146110–146115

```
146113 Записывает в uniformAndStorageBuffer16BitAccess значение uniformAndStorageBuffer16BitAccess_
146114 Возвращает std::move( *this )
```

<a id="sym-1973501"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setStoragePushConstant16

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146117 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setStoragePushConstant16(Bool32 storagePushConstant16_)
```

Границы Ctags · строки 146117–146121

```
146119 Записывает в storagePushConstant16 значение storagePushConstant16_
146120 Возвращает *this
```

<a id="sym-1973502"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setStoragePushConstant16

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146123 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setStoragePushConstant16(Bool32 storagePushConstant16_)
```

Границы Ctags · строки 146123–146127

```
146125 Записывает в storagePushConstant16 значение storagePushConstant16_
146126 Возвращает std::move( *this )
```

<a id="sym-1973503"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setStorageInputOutput16

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146129 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setStorageInputOutput16(Bool32 storageInputOutput16_)
```

Границы Ctags · строки 146129–146133

```
146131 Записывает в storageInputOutput16 значение storageInputOutput16_
146132 Возвращает *this
```

<a id="sym-1973504"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setStorageInputOutput16

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146135 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setStorageInputOutput16(Bool32 storageInputOutput16_)
```

Границы Ctags · строки 146135–146139

```
146137 Записывает в storageInputOutput16 значение storageInputOutput16_
146138 Возвращает std::move( *this )
```

<a id="sym-1973505"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setMultiview

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146141 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setMultiview(Bool32 multiview_)
```

Границы Ctags · строки 146141–146145

```
146143 Записывает в multiview значение multiview_
146144 Возвращает *this
```

<a id="sym-1973506"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setMultiview

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146147 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setMultiview(Bool32 multiview_)
```

Границы Ctags · строки 146147–146151

```
146149 Записывает в multiview значение multiview_
146150 Возвращает std::move( *this )
```

<a id="sym-1973507"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setMultiviewGeometryShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146153 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setMultiviewGeometryShader(Bool32 multiviewGeometryShader_)
```

Границы Ctags · строки 146153–146157

```
146155 Записывает в multiviewGeometryShader значение multiviewGeometryShader_
146156 Возвращает *this
```

<a id="sym-1973508"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setMultiviewGeometryShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146159 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setMultiviewGeometryShader(Bool32 multiviewGeometryShader_)
```

Границы Ctags · строки 146159–146163

```
146161 Записывает в multiviewGeometryShader значение multiviewGeometryShader_
146162 Возвращает std::move( *this )
```

<a id="sym-1973509"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setMultiviewTessellationShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146165 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setMultiviewTessellationShader(Bool32 multiviewTessellationShader_)
```

Границы Ctags · строки 146165–146169

```
146167 Записывает в multiviewTessellationShader значение multiviewTessellationShader_
146168 Возвращает *this
```

<a id="sym-1973510"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setMultiviewTessellationShader

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146171 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setMultiviewTessellationShader(Bool32 multiviewTessellationShader_)
```

Границы Ctags · строки 146171–146175

```
146173 Записывает в multiviewTessellationShader значение multiviewTessellationShader_
146174 Возвращает std::move( *this )
```

<a id="sym-1973511"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setVariablePointersStorageBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146177 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setVariablePointersStorageBuffer(Bool32 variablePointersStorageBuffer_)
```

Границы Ctags · строки 146177–146181

```
146179 Записывает в variablePointersStorageBuffer значение variablePointersStorageBuffer_
146180 Возвращает *this
```

<a id="sym-1973512"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setVariablePointersStorageBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146183 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setVariablePointersStorageBuffer(Bool32 variablePointersStorageBuffer_)
```

Границы Ctags · строки 146183–146187

```
146185 Записывает в variablePointersStorageBuffer значение variablePointersStorageBuffer_
146186 Возвращает std::move( *this )
```

<a id="sym-1973513"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setVariablePointers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146189 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setVariablePointers(Bool32 variablePointers_)
```

Границы Ctags · строки 146189–146193

```
146191 Записывает в variablePointers значение variablePointers_
146192 Возвращает *this
```

<a id="sym-1973514"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setVariablePointers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146195 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setVariablePointers(Bool32 variablePointers_)
```

Границы Ctags · строки 146195–146199

```
146197 Записывает в variablePointers значение variablePointers_
146198 Возвращает std::move( *this )
```

<a id="sym-1973515"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setProtectedMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146201 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setProtectedMemory(Bool32 protectedMemory_)
```

Границы Ctags · строки 146201–146205

```
146203 Записывает в protectedMemory значение protectedMemory_
146204 Возвращает *this
```

<a id="sym-1973516"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setProtectedMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146207 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setProtectedMemory(Bool32 protectedMemory_)
```

Границы Ctags · строки 146207–146211

```
146209 Записывает в protectedMemory значение protectedMemory_
146210 Возвращает std::move( *this )
```

<a id="sym-1973517"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setSamplerYcbcrConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146213 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setSamplerYcbcrConversion(Bool32 samplerYcbcrConversion_)
```

Границы Ctags · строки 146213–146217

```
146215 Записывает в samplerYcbcrConversion значение samplerYcbcrConversion_
146216 Возвращает *this
```

<a id="sym-1973518"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setSamplerYcbcrConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146219 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setSamplerYcbcrConversion(Bool32 samplerYcbcrConversion_)
```

Границы Ctags · строки 146219–146223

```
146221 Записывает в samplerYcbcrConversion значение samplerYcbcrConversion_
146222 Возвращает std::move( *this )
```

<a id="sym-1973519"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setShaderDrawParameters

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146225 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setShaderDrawParameters(Bool32 shaderDrawParameters_)
```

Границы Ctags · строки 146225–146229

```
146227 Записывает в shaderDrawParameters значение shaderDrawParameters_
146228 Возвращает *this
```

<a id="sym-1973520"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setShaderDrawParameters

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146231 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan11Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::setShaderDrawParameters(Bool32 shaderDrawParameters_)
```

Границы Ctags · строки 146231–146235

```
146233 Записывает в shaderDrawParameters значение shaderDrawParameters_
146234 Возвращает std::move( *this )
```

<a id="sym-1973521"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator VkPhysicalDeviceVulkan11Features const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146238 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator VkPhysicalDeviceVulkan11Features const&() const
```

Границы Ctags · строки 146238–146241

```
146240 Возвращает *reinterpret_cast<const VkPhysicalDeviceVulkan11Features *>( this )
```

<a id="sym-1973522"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator VkPhysicalDeviceVulkan11Features&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146243 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator VkPhysicalDeviceVulkan11Features&()
```

Границы Ctags · строки 146243–146246

```
146245 Возвращает *reinterpret_cast<VkPhysicalDeviceVulkan11Features *>( this )
```

<a id="sym-1973523"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator VkPhysicalDeviceVulkan11Features const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146248 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator VkPhysicalDeviceVulkan11Features const*() const
```

Границы Ctags · строки 146248–146251

```
146250 Возвращает reinterpret_cast<const VkPhysicalDeviceVulkan11Features *>( this )
```

<a id="sym-1973524"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator VkPhysicalDeviceVulkan11Features*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146253 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator VkPhysicalDeviceVulkan11Features*()
```

Границы Ctags · строки 146253–146256

```
146255 Возвращает reinterpret_cast<VkPhysicalDeviceVulkan11Features *>( this )
```

<a id="sym-1973525"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146273 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, storageBuffer16BitAccess, uniformAndStorageBuffer16BitAccess, storagePushConstant16, storageInputOutput16, multiview, multiviewGeometryShader, multiviewTessellationShader, variablePointersStorageBuffer, variablePointers, protectedMemory, samplerYcbcrConversion, shaderDrawParameters . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146273–146289

```
146275 Возвращает std::tie( sType, pNext, storageBuffer16BitAccess, uniformAndStorageBuffer16BitAccess, storagePushConstant16, storageInputOutput16, multiview, multiviewGeometryShader, multiviewTessellationShader, variablePointersStorageBuffer, variablePointers, protectedMemory, samplerYcbcrConversion, shaderDrawParameters )
```

<a id="sym-1973526"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146293 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator <=>(PhysicalDeviceVulkan11Features const &) const
```

Явное объявление · строки 146293–146293

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973527"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146295 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator ==(PhysicalDeviceVulkan11Features const & rhs) const
```

AST · строки 146295–146308

```
146297 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
146298   Возвращает this->reflect() == rhs.reflect()
146299   Ветка препроцессора — # else
146300     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( storageBuffer16BitAccess == rhs.storageBuffer16BitAccess ) && ( uniformAndStorageBuffer16BitAccess == rhs.uniformAndStorageBuffer16BitAccess ) && ( storagePushConstant16 == rhs.storagePushConstant16 ) && ( storageInputOutput16 == rhs.storageInputOutput16 ) && ( multiview == rhs.multiview ) && ( multiviewGeometryShader == rhs.multiviewGeometryShader ) && ( multiviewTessellationShader == rhs.multiviewTessellationShader ) && ( variablePointersStorageBuffer == rhs.variablePointersStorageBuffer ) && ( variablePointers == rhs.variablePointers ) && ( protectedMemory == rhs.protectedMemory ) && ( samplerYcbcrConversion == rhs.samplerYcbcrConversion ) && ( shaderDrawParameters == rhs.shaderDrawParameters )
```

<a id="sym-1973528"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146310 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features::operator !=(PhysicalDeviceVulkan11Features const & rhs) const
```

AST · строки 146310–146313

```
146312 Возвращает !operator==( rhs )
```

<a id="sym-1973529"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::PhysicalDeviceVulkan11Properties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146357 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::PhysicalDeviceVulkan11Properties(std::array<uint8_t,VK_UUID_SIZE> const & deviceUUID_={},std::array<uint8_t,VK_UUID_SIZE> const & driverUUID_={},std::array<uint8_t,VK_LUID_SIZE> const & deviceLUID_={},uint32_t deviceNodeMask_={},Bool32 deviceLUIDValid_={},uint32_t subgroupSize_={},ShaderStageFlags subgroupSupportedStages_={},SubgroupFeatureFlags subgroupSupportedOperations_={},Bool32 subgroupQuadOperationsInAllStages_={},PointClippingBehavior pointClippingBehavior_=PointClippingBehavior::eAllClipPlanes,uint32_t maxMultiviewViewCount_={},uint32_t maxMultiviewInstanceIndex_={},Bool32 protectedNoFault_={},uint32_t maxPerSetDescriptors_={},DeviceSize maxMemoryAllocationSize_={},void * pNext_=nullptr)
```

Границы Ctags · строки 146357–146390

```
146389 Пустое тело функции.
```

<a id="sym-1973530"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::PhysicalDeviceVulkan11Properties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146392 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::PhysicalDeviceVulkan11Properties(PhysicalDeviceVulkan11Properties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973531"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::PhysicalDeviceVulkan11Properties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146394 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::PhysicalDeviceVulkan11Properties(VkPhysicalDeviceVulkan11Properties const & rhs)
```

AST · строки 146394–146397

```
146395 Инициализирует — : PhysicalDeviceVulkan11Properties( *reinterpret_cast<PhysicalDeviceVulkan11Properties const *>( &rhs ) )
146396 Пустое тело функции.
```

<a id="sym-1973532"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146399 · prototype

```
PhysicalDeviceVulkan11Properties & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator =(PhysicalDeviceVulkan11Properties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973533"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146402 · function

```
PhysicalDeviceVulkan11Properties & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator =(VkPhysicalDeviceVulkan11Properties const & rhs)
```

Границы Ctags · строки 146402–146406

```
146404 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVulkan11Properties const *>( &rhs )
146405 Возвращает *this
```

<a id="sym-1973534"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator VkPhysicalDeviceVulkan11Properties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146408 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator VkPhysicalDeviceVulkan11Properties const&() const
```

Границы Ctags · строки 146408–146411

```
146410 Возвращает *reinterpret_cast<const VkPhysicalDeviceVulkan11Properties *>( this )
```

<a id="sym-1973535"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator VkPhysicalDeviceVulkan11Properties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146413 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator VkPhysicalDeviceVulkan11Properties&()
```

Границы Ctags · строки 146413–146416

```
146415 Возвращает *reinterpret_cast<VkPhysicalDeviceVulkan11Properties *>( this )
```

<a id="sym-1973536"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator VkPhysicalDeviceVulkan11Properties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146418 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator VkPhysicalDeviceVulkan11Properties const*() const
```

Границы Ctags · строки 146418–146421

```
146420 Возвращает reinterpret_cast<const VkPhysicalDeviceVulkan11Properties *>( this )
```

<a id="sym-1973537"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator VkPhysicalDeviceVulkan11Properties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146423 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator VkPhysicalDeviceVulkan11Properties*()
```

Границы Ctags · строки 146423–146426

```
146425 Возвращает reinterpret_cast<VkPhysicalDeviceVulkan11Properties *>( this )
```

<a id="sym-1973538"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146446 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, deviceUUID, driverUUID, deviceLUID, deviceNodeMask, deviceLUIDValid, subgroupSize, subgroupSupportedStages, subgroupSupportedOperations, subgroupQuadOperationsInAllStages, pointClippingBehavior, maxMultiviewViewCount, maxMultiviewInstanceIndex, protectedNoFault, maxPerSetDescriptors, maxMemoryAllocationSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146446–146465

```
146448 Возвращает std::tie( sType, pNext, deviceUUID, driverUUID, deviceLUID, deviceNodeMask, deviceLUIDValid, subgroupSize, subgroupSupportedStages, subgroupSupportedOperations, subgroupQuadOperationsInAllStages, pointClippingBehavior, maxMultiviewViewCount, maxMultiviewInstanceIndex, protectedNoFault, maxPerSetDescriptors, maxMemoryAllocationSize )
```

<a id="sym-1973539"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146469 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator <=>(PhysicalDeviceVulkan11Properties const &) const
```

Явное объявление · строки 146469–146469

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973540"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146471 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator ==(PhysicalDeviceVulkan11Properties const & rhs) const
```

AST · строки 146471–146485

```
146473 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
146474   Возвращает this->reflect() == rhs.reflect()
146475   Ветка препроцессора — # else
146476     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( deviceUUID == rhs.deviceUUID ) && ( driverUUID == rhs.driverUUID ) && ( deviceLUID == rhs.deviceLUID ) && ( deviceNodeMask == rhs.deviceNodeMask ) && ( deviceLUIDValid == rhs.deviceLUIDValid ) && ( subgroupSize == rhs.subgroupSize ) && ( subgroupSupportedStages == rhs.subgroupSupportedStages ) && ( subgroupSupportedOperations == rhs.subgroupSupportedOperations ) && ( subgroupQuadOperationsInAllStages == rhs.subgroupQuadOperationsInAllStages ) && ( pointClippingBehavior == rhs.pointClippingBehavior ) && ( maxMultiviewViewCount == rhs.maxMultiviewViewCount ) && ( maxMultiviewInstanceIndex == rhs.maxMultiviewInstanceIndex ) && ( protectedNoFault == rhs.protectedNoFault ) && ( maxPerSetDescriptors == rhs.maxPerSetDescriptors ) && ( maxMemoryAllocationSize == rhs.maxMemoryAllocationSize )
```

<a id="sym-1973541"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146487 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties::operator !=(PhysicalDeviceVulkan11Properties const & rhs) const
```

AST · строки 146487–146490

```
146489 Возвращает !operator==( rhs )
```

<a id="sym-1973542"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::PhysicalDeviceVulkan12Features

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146537 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::PhysicalDeviceVulkan12Features(Bool32 samplerMirrorClampToEdge_={},Bool32 drawIndirectCount_={},Bool32 storageBuffer8BitAccess_={},Bool32 uniformAndStorageBuffer8BitAccess_={},Bool32 storagePushConstant8_={},Bool32 shaderBufferInt64Atomics_={},Bool32 shaderSharedInt64Atomics_={},Bool32 shaderFloat16_={},Bool32 shaderInt8_={},Bool32 descriptorIndexing_={},Bool32 shaderInputAttachmentArrayDynamicIndexing_={},Bool32 shaderUniformTexelBufferArrayDynamicIndexing_={},Bool32 shaderStorageTexelBufferArrayDynamicIndexing_={},Bool32 shaderUniformBufferArrayNonUniformIndexing_={},Bool32 shaderSampledImageArrayNonUniformIndexing_={},Bool32 shaderStorageBufferArrayNonUniformIndexing_={},Bool32 shaderStorageImageArrayNonUniformIndexing_={},Bool32 shaderInputAttachmentArrayNonUniformIndexing_={},Bool32 shaderUniformTexelBufferArrayNonUniformIndexing_={},Bool32 shaderStorageTexelBufferArrayNonUniformIndexing_={},Bool32 descriptorBindingUniformBufferUpdateAfterBind_={},Bool32 descriptorBindingSampledImageUpdateAfterBind_={},Bool32 descriptorBindingStorageImageUpdateAfterBind_={},Bool32 descriptorBindingStorageBufferUpdateAfterBind_={},Bool32 descriptorBindingUniformTexelBufferUpdateAfterBind_={},Bool32 descriptorBindingStorageTexelBufferUpdateAfterBind_={},Bool32 descriptorBindingUpdateUnusedWhilePending_={},Bool32 descriptorBindingPartiallyBound_={},Bool32 descriptorBindingVariableDescriptorCount_={},Bool32 runtimeDescriptorArray_={},Bool32 samplerFilterMinmax_={},Bool32 scalarBlockLayout_={},Bool32 imagelessFramebuffer_={},Bool32 uniformBufferStandardLayout_={},Bool32 shaderSubgroupExtendedTypes_={},Bool32 separateDepthStencilLayouts_={},Bool32 hostQueryReset_={},Bool32 timelineSemaphore_={},Bool32 bufferDeviceAddress_={},Bool32 bufferDeviceAddressCaptureReplay_={},Bool32 bufferDeviceAddressMultiDevice_={},Bool32 vulkanMemoryModel_={},Bool32 vulkanMemoryModelDeviceScope_={},Bool32 vulkanMemoryModelAvailabilityVisibilityChains_={},Bool32 shaderOutputViewportIndex_={},Bool32 shaderOutputLayer_={},Bool32 subgroupBroadcastDynamicId_={},void * pNext_=nullptr)
```

Границы Ctags · строки 146537–146634

```
146633 Пустое тело функции.
```

<a id="sym-1973543"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::PhysicalDeviceVulkan12Features

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146636 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::PhysicalDeviceVulkan12Features(PhysicalDeviceVulkan12Features const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973544"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::PhysicalDeviceVulkan12Features

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146638 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::PhysicalDeviceVulkan12Features(VkPhysicalDeviceVulkan12Features const & rhs)
```

AST · строки 146638–146641

```
146639 Инициализирует — : PhysicalDeviceVulkan12Features( *reinterpret_cast<PhysicalDeviceVulkan12Features const *>( &rhs ) )
146640 Пустое тело функции.
```

<a id="sym-1973545"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146643 · prototype

```
PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator =(PhysicalDeviceVulkan12Features const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973546"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146646 · function

```
PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator =(VkPhysicalDeviceVulkan12Features const & rhs)
```

Границы Ctags · строки 146646–146650

```
146648 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVulkan12Features const *>( &rhs )
146649 Возвращает *this
```

<a id="sym-1973547"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146653 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setPNext(void * pNext_)
```

Границы Ctags · строки 146653–146657

```
146655 Записывает в pNext значение pNext_
146656 Возвращает *this
```

<a id="sym-1973548"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146659 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setPNext(void * pNext_)
```

Границы Ctags · строки 146659–146663

```
146661 Записывает в pNext значение pNext_
146662 Возвращает std::move( *this )
```

<a id="sym-1973549"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setSamplerMirrorClampToEdge

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146665 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setSamplerMirrorClampToEdge(Bool32 samplerMirrorClampToEdge_)
```

Границы Ctags · строки 146665–146669

```
146667 Записывает в samplerMirrorClampToEdge значение samplerMirrorClampToEdge_
146668 Возвращает *this
```

<a id="sym-1973550"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setSamplerMirrorClampToEdge

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146671 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setSamplerMirrorClampToEdge(Bool32 samplerMirrorClampToEdge_)
```

Границы Ctags · строки 146671–146675

```
146673 Записывает в samplerMirrorClampToEdge значение samplerMirrorClampToEdge_
146674 Возвращает std::move( *this )
```

<a id="sym-1973551"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDrawIndirectCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146677 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDrawIndirectCount(Bool32 drawIndirectCount_)
```

Границы Ctags · строки 146677–146681

```
146679 Записывает в drawIndirectCount значение drawIndirectCount_
146680 Возвращает *this
```

<a id="sym-1973552"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDrawIndirectCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146683 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDrawIndirectCount(Bool32 drawIndirectCount_)
```

Границы Ctags · строки 146683–146687

```
146685 Записывает в drawIndirectCount значение drawIndirectCount_
146686 Возвращает std::move( *this )
```

<a id="sym-1973553"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setStorageBuffer8BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146689 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setStorageBuffer8BitAccess(Bool32 storageBuffer8BitAccess_)
```

Границы Ctags · строки 146689–146693

```
146691 Записывает в storageBuffer8BitAccess значение storageBuffer8BitAccess_
146692 Возвращает *this
```

<a id="sym-1973554"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setStorageBuffer8BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146695 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setStorageBuffer8BitAccess(Bool32 storageBuffer8BitAccess_)
```

Границы Ctags · строки 146695–146699

```
146697 Записывает в storageBuffer8BitAccess значение storageBuffer8BitAccess_
146698 Возвращает std::move( *this )
```

<a id="sym-1973555"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setUniformAndStorageBuffer8BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146701 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setUniformAndStorageBuffer8BitAccess(Bool32 uniformAndStorageBuffer8BitAccess_)
```

Границы Ctags · строки 146701–146706

```
146704 Записывает в uniformAndStorageBuffer8BitAccess значение uniformAndStorageBuffer8BitAccess_
146705 Возвращает *this
```

<a id="sym-1973556"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setUniformAndStorageBuffer8BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146708 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setUniformAndStorageBuffer8BitAccess(Bool32 uniformAndStorageBuffer8BitAccess_)
```

Границы Ctags · строки 146708–146713

```
146711 Записывает в uniformAndStorageBuffer8BitAccess значение uniformAndStorageBuffer8BitAccess_
146712 Возвращает std::move( *this )
```

<a id="sym-1973557"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setStoragePushConstant8

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146715 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setStoragePushConstant8(Bool32 storagePushConstant8_)
```

Границы Ctags · строки 146715–146719

```
146717 Записывает в storagePushConstant8 значение storagePushConstant8_
146718 Возвращает *this
```

<a id="sym-1973558"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setStoragePushConstant8

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146721 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setStoragePushConstant8(Bool32 storagePushConstant8_)
```

Границы Ctags · строки 146721–146725

```
146723 Записывает в storagePushConstant8 значение storagePushConstant8_
146724 Возвращает std::move( *this )
```

<a id="sym-1973559"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderBufferInt64Atomics

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146727 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderBufferInt64Atomics(Bool32 shaderBufferInt64Atomics_)
```

Границы Ctags · строки 146727–146731

```
146729 Записывает в shaderBufferInt64Atomics значение shaderBufferInt64Atomics_
146730 Возвращает *this
```

<a id="sym-1973560"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderBufferInt64Atomics

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146733 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderBufferInt64Atomics(Bool32 shaderBufferInt64Atomics_)
```

Границы Ctags · строки 146733–146737

```
146735 Записывает в shaderBufferInt64Atomics значение shaderBufferInt64Atomics_
146736 Возвращает std::move( *this )
```

<a id="sym-1973561"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderSharedInt64Atomics

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146739 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderSharedInt64Atomics(Bool32 shaderSharedInt64Atomics_)
```

Границы Ctags · строки 146739–146743

```
146741 Записывает в shaderSharedInt64Atomics значение shaderSharedInt64Atomics_
146742 Возвращает *this
```

<a id="sym-1973562"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderSharedInt64Atomics

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146745 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderSharedInt64Atomics(Bool32 shaderSharedInt64Atomics_)
```

Границы Ctags · строки 146745–146749

```
146747 Записывает в shaderSharedInt64Atomics значение shaderSharedInt64Atomics_
146748 Возвращает std::move( *this )
```

<a id="sym-1973563"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderFloat16

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146751 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderFloat16(Bool32 shaderFloat16_)
```

Границы Ctags · строки 146751–146755

```
146753 Записывает в shaderFloat16 значение shaderFloat16_
146754 Возвращает *this
```

<a id="sym-1973564"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderFloat16

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146757 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderFloat16(Bool32 shaderFloat16_)
```

Границы Ctags · строки 146757–146761

```
146759 Записывает в shaderFloat16 значение shaderFloat16_
146760 Возвращает std::move( *this )
```

<a id="sym-1973565"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderInt8

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146763 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderInt8(Bool32 shaderInt8_)
```

Границы Ctags · строки 146763–146767

```
146765 Записывает в shaderInt8 значение shaderInt8_
146766 Возвращает *this
```

<a id="sym-1973566"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderInt8

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146769 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderInt8(Bool32 shaderInt8_)
```

Границы Ctags · строки 146769–146773

```
146771 Записывает в shaderInt8 значение shaderInt8_
146772 Возвращает std::move( *this )
```

<a id="sym-1973567"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146775 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorIndexing(Bool32 descriptorIndexing_)
```

Границы Ctags · строки 146775–146779

```
146777 Записывает в descriptorIndexing значение descriptorIndexing_
146778 Возвращает *this
```

<a id="sym-1973568"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146781 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorIndexing(Bool32 descriptorIndexing_)
```

Границы Ctags · строки 146781–146785

```
146783 Записывает в descriptorIndexing значение descriptorIndexing_
146784 Возвращает std::move( *this )
```

<a id="sym-1973569"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderInputAttachmentArrayDynamicIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146787 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderInputAttachmentArrayDynamicIndexing(Bool32 shaderInputAttachmentArrayDynamicIndexing_)
```

Границы Ctags · строки 146787–146792

```
146790 Записывает в shaderInputAttachmentArrayDynamicIndexing значение shaderInputAttachmentArrayDynamicIndexing_
146791 Возвращает *this
```

<a id="sym-1973570"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderInputAttachmentArrayDynamicIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146795 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderInputAttachmentArrayDynamicIndexing(Bool32 shaderInputAttachmentArrayDynamicIndexing_)
```

AST · строки 146795–146800

```
146798 Записывает в shaderInputAttachmentArrayDynamicIndexing значение shaderInputAttachmentArrayDynamicIndexing_
146799 Возвращает std::move( *this )
```

<a id="sym-1973571"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderUniformTexelBufferArrayDynamicIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146803 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderUniformTexelBufferArrayDynamicIndexing(Bool32 shaderUniformTexelBufferArrayDynamicIndexing_)
```

AST · строки 146803–146808

```
146806 Записывает в shaderUniformTexelBufferArrayDynamicIndexing значение shaderUniformTexelBufferArrayDynamicIndexing_
146807 Возвращает *this
```

<a id="sym-1973572"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderUniformTexelBufferArrayDynamicIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146811 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderUniformTexelBufferArrayDynamicIndexing(Bool32 shaderUniformTexelBufferArrayDynamicIndexing_)
```

AST · строки 146811–146816

```
146814 Записывает в shaderUniformTexelBufferArrayDynamicIndexing значение shaderUniformTexelBufferArrayDynamicIndexing_
146815 Возвращает std::move( *this )
```

<a id="sym-1973573"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderStorageTexelBufferArrayDynamicIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146819 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderStorageTexelBufferArrayDynamicIndexing(Bool32 shaderStorageTexelBufferArrayDynamicIndexing_)
```

AST · строки 146819–146824

```
146822 Записывает в shaderStorageTexelBufferArrayDynamicIndexing значение shaderStorageTexelBufferArrayDynamicIndexing_
146823 Возвращает *this
```

<a id="sym-1973574"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderStorageTexelBufferArrayDynamicIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146827 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderStorageTexelBufferArrayDynamicIndexing(Bool32 shaderStorageTexelBufferArrayDynamicIndexing_)
```

AST · строки 146827–146832

```
146830 Записывает в shaderStorageTexelBufferArrayDynamicIndexing значение shaderStorageTexelBufferArrayDynamicIndexing_
146831 Возвращает std::move( *this )
```

<a id="sym-1973575"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderUniformBufferArrayNonUniformIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146835 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderUniformBufferArrayNonUniformIndexing(Bool32 shaderUniformBufferArrayNonUniformIndexing_)
```

AST · строки 146835–146840

```
146838 Записывает в shaderUniformBufferArrayNonUniformIndexing значение shaderUniformBufferArrayNonUniformIndexing_
146839 Возвращает *this
```

<a id="sym-1973576"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderUniformBufferArrayNonUniformIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146843 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderUniformBufferArrayNonUniformIndexing(Bool32 shaderUniformBufferArrayNonUniformIndexing_)
```

AST · строки 146843–146848

```
146846 Записывает в shaderUniformBufferArrayNonUniformIndexing значение shaderUniformBufferArrayNonUniformIndexing_
146847 Возвращает std::move( *this )
```

<a id="sym-1973577"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderSampledImageArrayNonUniformIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146850 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderSampledImageArrayNonUniformIndexing(Bool32 shaderSampledImageArrayNonUniformIndexing_)
```

Границы Ctags · строки 146850–146855

```
146853 Записывает в shaderSampledImageArrayNonUniformIndexing значение shaderSampledImageArrayNonUniformIndexing_
146854 Возвращает *this
```

<a id="sym-1973578"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderSampledImageArrayNonUniformIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146858 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderSampledImageArrayNonUniformIndexing(Bool32 shaderSampledImageArrayNonUniformIndexing_)
```

AST · строки 146858–146863

```
146861 Записывает в shaderSampledImageArrayNonUniformIndexing значение shaderSampledImageArrayNonUniformIndexing_
146862 Возвращает std::move( *this )
```

<a id="sym-1973579"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderStorageBufferArrayNonUniformIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146866 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderStorageBufferArrayNonUniformIndexing(Bool32 shaderStorageBufferArrayNonUniformIndexing_)
```

AST · строки 146866–146871

```
146869 Записывает в shaderStorageBufferArrayNonUniformIndexing значение shaderStorageBufferArrayNonUniformIndexing_
146870 Возвращает *this
```

<a id="sym-1973580"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderStorageBufferArrayNonUniformIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146874 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderStorageBufferArrayNonUniformIndexing(Bool32 shaderStorageBufferArrayNonUniformIndexing_)
```

AST · строки 146874–146879

```
146877 Записывает в shaderStorageBufferArrayNonUniformIndexing значение shaderStorageBufferArrayNonUniformIndexing_
146878 Возвращает std::move( *this )
```

<a id="sym-1973581"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderStorageImageArrayNonUniformIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146881 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderStorageImageArrayNonUniformIndexing(Bool32 shaderStorageImageArrayNonUniformIndexing_)
```

Границы Ctags · строки 146881–146886

```
146884 Записывает в shaderStorageImageArrayNonUniformIndexing значение shaderStorageImageArrayNonUniformIndexing_
146885 Возвращает *this
```

<a id="sym-1973582"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderStorageImageArrayNonUniformIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146889 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderStorageImageArrayNonUniformIndexing(Bool32 shaderStorageImageArrayNonUniformIndexing_)
```

AST · строки 146889–146894

```
146892 Записывает в shaderStorageImageArrayNonUniformIndexing значение shaderStorageImageArrayNonUniformIndexing_
146893 Возвращает std::move( *this )
```

<a id="sym-1973583"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderInputAttachmentArrayNonUniformIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146897 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderInputAttachmentArrayNonUniformIndexing(Bool32 shaderInputAttachmentArrayNonUniformIndexing_)
```

AST · строки 146897–146902

```
146900 Записывает в shaderInputAttachmentArrayNonUniformIndexing значение shaderInputAttachmentArrayNonUniformIndexing_
146901 Возвращает *this
```

<a id="sym-1973584"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderInputAttachmentArrayNonUniformIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146905 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderInputAttachmentArrayNonUniformIndexing(Bool32 shaderInputAttachmentArrayNonUniformIndexing_)
```

AST · строки 146905–146910

```
146908 Записывает в shaderInputAttachmentArrayNonUniformIndexing значение shaderInputAttachmentArrayNonUniformIndexing_
146909 Возвращает std::move( *this )
```

<a id="sym-1973585"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderUniformTexelBufferArrayNonUniformIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146913 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderUniformTexelBufferArrayNonUniformIndexing(Bool32 shaderUniformTexelBufferArrayNonUniformIndexing_)
```

AST · строки 146913–146918

```
146916 Записывает в shaderUniformTexelBufferArrayNonUniformIndexing значение shaderUniformTexelBufferArrayNonUniformIndexing_
146917 Возвращает *this
```

<a id="sym-1973586"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderUniformTexelBufferArrayNonUniformIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146921 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderUniformTexelBufferArrayNonUniformIndexing(Bool32 shaderUniformTexelBufferArrayNonUniformIndexing_)
```

AST · строки 146921–146926

```
146924 Записывает в shaderUniformTexelBufferArrayNonUniformIndexing значение shaderUniformTexelBufferArrayNonUniformIndexing_
146925 Возвращает std::move( *this )
```

<a id="sym-1973587"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderStorageTexelBufferArrayNonUniformIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146929 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderStorageTexelBufferArrayNonUniformIndexing(Bool32 shaderStorageTexelBufferArrayNonUniformIndexing_)
```

AST · строки 146929–146934

```
146932 Записывает в shaderStorageTexelBufferArrayNonUniformIndexing значение shaderStorageTexelBufferArrayNonUniformIndexing_
146933 Возвращает *this
```

<a id="sym-1973588"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderStorageTexelBufferArrayNonUniformIndexing

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146937 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderStorageTexelBufferArrayNonUniformIndexing(Bool32 shaderStorageTexelBufferArrayNonUniformIndexing_)
```

AST · строки 146937–146942

```
146940 Записывает в shaderStorageTexelBufferArrayNonUniformIndexing значение shaderStorageTexelBufferArrayNonUniformIndexing_
146941 Возвращает std::move( *this )
```

<a id="sym-1973589"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingUniformBufferUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146945 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingUniformBufferUpdateAfterBind(Bool32 descriptorBindingUniformBufferUpdateAfterBind_)
```

AST · строки 146945–146950

```
146948 Записывает в descriptorBindingUniformBufferUpdateAfterBind значение descriptorBindingUniformBufferUpdateAfterBind_
146949 Возвращает *this
```

<a id="sym-1973590"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingUniformBufferUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146953 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingUniformBufferUpdateAfterBind(Bool32 descriptorBindingUniformBufferUpdateAfterBind_)
```

AST · строки 146953–146958

```
146956 Записывает в descriptorBindingUniformBufferUpdateAfterBind значение descriptorBindingUniformBufferUpdateAfterBind_
146957 Возвращает std::move( *this )
```

<a id="sym-1973591"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingSampledImageUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146961 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingSampledImageUpdateAfterBind(Bool32 descriptorBindingSampledImageUpdateAfterBind_)
```

AST · строки 146961–146966

```
146964 Записывает в descriptorBindingSampledImageUpdateAfterBind значение descriptorBindingSampledImageUpdateAfterBind_
146965 Возвращает *this
```

<a id="sym-1973592"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingSampledImageUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146969 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingSampledImageUpdateAfterBind(Bool32 descriptorBindingSampledImageUpdateAfterBind_)
```

AST · строки 146969–146974

```
146972 Записывает в descriptorBindingSampledImageUpdateAfterBind значение descriptorBindingSampledImageUpdateAfterBind_
146973 Возвращает std::move( *this )
```

<a id="sym-1973593"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingStorageImageUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146977 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingStorageImageUpdateAfterBind(Bool32 descriptorBindingStorageImageUpdateAfterBind_)
```

AST · строки 146977–146982

```
146980 Записывает в descriptorBindingStorageImageUpdateAfterBind значение descriptorBindingStorageImageUpdateAfterBind_
146981 Возвращает *this
```

<a id="sym-1973594"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingStorageImageUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146985 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingStorageImageUpdateAfterBind(Bool32 descriptorBindingStorageImageUpdateAfterBind_)
```

AST · строки 146985–146990

```
146988 Записывает в descriptorBindingStorageImageUpdateAfterBind значение descriptorBindingStorageImageUpdateAfterBind_
146989 Возвращает std::move( *this )
```

<a id="sym-1973595"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingStorageBufferUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 146993 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingStorageBufferUpdateAfterBind(Bool32 descriptorBindingStorageBufferUpdateAfterBind_)
```

AST · строки 146993–146998

```
146996 Записывает в descriptorBindingStorageBufferUpdateAfterBind значение descriptorBindingStorageBufferUpdateAfterBind_
146997 Возвращает *this
```

<a id="sym-1973596"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingStorageBufferUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147001 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingStorageBufferUpdateAfterBind(Bool32 descriptorBindingStorageBufferUpdateAfterBind_)
```

AST · строки 147001–147006

```
147004 Записывает в descriptorBindingStorageBufferUpdateAfterBind значение descriptorBindingStorageBufferUpdateAfterBind_
147005 Возвращает std::move( *this )
```

<a id="sym-1973597"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingUniformTexelBufferUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147009 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingUniformTexelBufferUpdateAfterBind(Bool32 descriptorBindingUniformTexelBufferUpdateAfterBind_)
```

AST · строки 147009–147014

```
147012 Записывает в descriptorBindingUniformTexelBufferUpdateAfterBind значение descriptorBindingUniformTexelBufferUpdateAfterBind_
147013 Возвращает *this
```

<a id="sym-1973598"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingUniformTexelBufferUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147017 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingUniformTexelBufferUpdateAfterBind(Bool32 descriptorBindingUniformTexelBufferUpdateAfterBind_)
```

AST · строки 147017–147022

```
147020 Записывает в descriptorBindingUniformTexelBufferUpdateAfterBind значение descriptorBindingUniformTexelBufferUpdateAfterBind_
147021 Возвращает std::move( *this )
```

<a id="sym-1973599"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingStorageTexelBufferUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147025 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingStorageTexelBufferUpdateAfterBind(Bool32 descriptorBindingStorageTexelBufferUpdateAfterBind_)
```

AST · строки 147025–147030

```
147028 Записывает в descriptorBindingStorageTexelBufferUpdateAfterBind значение descriptorBindingStorageTexelBufferUpdateAfterBind_
147029 Возвращает *this
```

<a id="sym-1973600"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingStorageTexelBufferUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147033 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingStorageTexelBufferUpdateAfterBind(Bool32 descriptorBindingStorageTexelBufferUpdateAfterBind_)
```

AST · строки 147033–147038

```
147036 Записывает в descriptorBindingStorageTexelBufferUpdateAfterBind значение descriptorBindingStorageTexelBufferUpdateAfterBind_
147037 Возвращает std::move( *this )
```

<a id="sym-1973601"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingUpdateUnusedWhilePending

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147040 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingUpdateUnusedWhilePending(Bool32 descriptorBindingUpdateUnusedWhilePending_)
```

Границы Ctags · строки 147040–147045

```
147043 Записывает в descriptorBindingUpdateUnusedWhilePending значение descriptorBindingUpdateUnusedWhilePending_
147044 Возвращает *this
```

<a id="sym-1973602"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingUpdateUnusedWhilePending

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147048 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingUpdateUnusedWhilePending(Bool32 descriptorBindingUpdateUnusedWhilePending_)
```

AST · строки 147048–147053

```
147051 Записывает в descriptorBindingUpdateUnusedWhilePending значение descriptorBindingUpdateUnusedWhilePending_
147052 Возвращает std::move( *this )
```

<a id="sym-1973603"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingPartiallyBound

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147055 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingPartiallyBound(Bool32 descriptorBindingPartiallyBound_)
```

Границы Ctags · строки 147055–147059

```
147057 Записывает в descriptorBindingPartiallyBound значение descriptorBindingPartiallyBound_
147058 Возвращает *this
```

<a id="sym-1973604"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingPartiallyBound

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147061 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingPartiallyBound(Bool32 descriptorBindingPartiallyBound_)
```

Границы Ctags · строки 147061–147066

```
147064 Записывает в descriptorBindingPartiallyBound значение descriptorBindingPartiallyBound_
147065 Возвращает std::move( *this )
```

<a id="sym-1973605"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingVariableDescriptorCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147068 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingVariableDescriptorCount(Bool32 descriptorBindingVariableDescriptorCount_)
```

Границы Ctags · строки 147068–147073

```
147071 Записывает в descriptorBindingVariableDescriptorCount значение descriptorBindingVariableDescriptorCount_
147072 Возвращает *this
```

<a id="sym-1973606"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingVariableDescriptorCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147075 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setDescriptorBindingVariableDescriptorCount(Bool32 descriptorBindingVariableDescriptorCount_)
```

Границы Ctags · строки 147075–147080

```
147078 Записывает в descriptorBindingVariableDescriptorCount значение descriptorBindingVariableDescriptorCount_
147079 Возвращает std::move( *this )
```

<a id="sym-1973607"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setRuntimeDescriptorArray

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147082 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setRuntimeDescriptorArray(Bool32 runtimeDescriptorArray_)
```

Границы Ctags · строки 147082–147086

```
147084 Записывает в runtimeDescriptorArray значение runtimeDescriptorArray_
147085 Возвращает *this
```

<a id="sym-1973608"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setRuntimeDescriptorArray

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147088 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setRuntimeDescriptorArray(Bool32 runtimeDescriptorArray_)
```

Границы Ctags · строки 147088–147092

```
147090 Записывает в runtimeDescriptorArray значение runtimeDescriptorArray_
147091 Возвращает std::move( *this )
```

<a id="sym-1973609"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setSamplerFilterMinmax

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147094 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setSamplerFilterMinmax(Bool32 samplerFilterMinmax_)
```

Границы Ctags · строки 147094–147098

```
147096 Записывает в samplerFilterMinmax значение samplerFilterMinmax_
147097 Возвращает *this
```

<a id="sym-1973610"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setSamplerFilterMinmax

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147100 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setSamplerFilterMinmax(Bool32 samplerFilterMinmax_)
```

Границы Ctags · строки 147100–147104

```
147102 Записывает в samplerFilterMinmax значение samplerFilterMinmax_
147103 Возвращает std::move( *this )
```

<a id="sym-1973611"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setScalarBlockLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147106 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setScalarBlockLayout(Bool32 scalarBlockLayout_)
```

Границы Ctags · строки 147106–147110

```
147108 Записывает в scalarBlockLayout значение scalarBlockLayout_
147109 Возвращает *this
```

<a id="sym-1973612"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setScalarBlockLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147112 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setScalarBlockLayout(Bool32 scalarBlockLayout_)
```

Границы Ctags · строки 147112–147116

```
147114 Записывает в scalarBlockLayout значение scalarBlockLayout_
147115 Возвращает std::move( *this )
```

<a id="sym-1973613"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setImagelessFramebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147118 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setImagelessFramebuffer(Bool32 imagelessFramebuffer_)
```

Границы Ctags · строки 147118–147122

```
147120 Записывает в imagelessFramebuffer значение imagelessFramebuffer_
147121 Возвращает *this
```

<a id="sym-1973614"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setImagelessFramebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147124 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setImagelessFramebuffer(Bool32 imagelessFramebuffer_)
```

Границы Ctags · строки 147124–147128

```
147126 Записывает в imagelessFramebuffer значение imagelessFramebuffer_
147127 Возвращает std::move( *this )
```

<a id="sym-1973615"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setUniformBufferStandardLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147130 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setUniformBufferStandardLayout(Bool32 uniformBufferStandardLayout_)
```

Границы Ctags · строки 147130–147134

```
147132 Записывает в uniformBufferStandardLayout значение uniformBufferStandardLayout_
147133 Возвращает *this
```

<a id="sym-1973616"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setUniformBufferStandardLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147136 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setUniformBufferStandardLayout(Bool32 uniformBufferStandardLayout_)
```

Границы Ctags · строки 147136–147140

```
147138 Записывает в uniformBufferStandardLayout значение uniformBufferStandardLayout_
147139 Возвращает std::move( *this )
```

<a id="sym-1973617"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderSubgroupExtendedTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147142 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderSubgroupExtendedTypes(Bool32 shaderSubgroupExtendedTypes_)
```

Границы Ctags · строки 147142–147146

```
147144 Записывает в shaderSubgroupExtendedTypes значение shaderSubgroupExtendedTypes_
147145 Возвращает *this
```

<a id="sym-1973618"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderSubgroupExtendedTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147148 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderSubgroupExtendedTypes(Bool32 shaderSubgroupExtendedTypes_)
```

Границы Ctags · строки 147148–147152

```
147150 Записывает в shaderSubgroupExtendedTypes значение shaderSubgroupExtendedTypes_
147151 Возвращает std::move( *this )
```

<a id="sym-1973619"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setSeparateDepthStencilLayouts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147154 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setSeparateDepthStencilLayouts(Bool32 separateDepthStencilLayouts_)
```

Границы Ctags · строки 147154–147158

```
147156 Записывает в separateDepthStencilLayouts значение separateDepthStencilLayouts_
147157 Возвращает *this
```

<a id="sym-1973620"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setSeparateDepthStencilLayouts

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147160 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setSeparateDepthStencilLayouts(Bool32 separateDepthStencilLayouts_)
```

Границы Ctags · строки 147160–147164

```
147162 Записывает в separateDepthStencilLayouts значение separateDepthStencilLayouts_
147163 Возвращает std::move( *this )
```

<a id="sym-1973621"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setHostQueryReset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147166 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setHostQueryReset(Bool32 hostQueryReset_)
```

Границы Ctags · строки 147166–147170

```
147168 Записывает в hostQueryReset значение hostQueryReset_
147169 Возвращает *this
```

<a id="sym-1973622"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setHostQueryReset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147172 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setHostQueryReset(Bool32 hostQueryReset_)
```

Границы Ctags · строки 147172–147176

```
147174 Записывает в hostQueryReset значение hostQueryReset_
147175 Возвращает std::move( *this )
```

<a id="sym-1973623"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setTimelineSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147178 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setTimelineSemaphore(Bool32 timelineSemaphore_)
```

Границы Ctags · строки 147178–147182

```
147180 Записывает в timelineSemaphore значение timelineSemaphore_
147181 Возвращает *this
```

<a id="sym-1973624"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setTimelineSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147184 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setTimelineSemaphore(Bool32 timelineSemaphore_)
```

Границы Ctags · строки 147184–147188

```
147186 Записывает в timelineSemaphore значение timelineSemaphore_
147187 Возвращает std::move( *this )
```

<a id="sym-1973625"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setBufferDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147190 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setBufferDeviceAddress(Bool32 bufferDeviceAddress_)
```

Границы Ctags · строки 147190–147194

```
147192 Записывает в bufferDeviceAddress значение bufferDeviceAddress_
147193 Возвращает *this
```

<a id="sym-1973626"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setBufferDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147196 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setBufferDeviceAddress(Bool32 bufferDeviceAddress_)
```

Границы Ctags · строки 147196–147200

```
147198 Записывает в bufferDeviceAddress значение bufferDeviceAddress_
147199 Возвращает std::move( *this )
```

<a id="sym-1973627"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setBufferDeviceAddressCaptureReplay

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147202 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setBufferDeviceAddressCaptureReplay(Bool32 bufferDeviceAddressCaptureReplay_)
```

Границы Ctags · строки 147202–147207

```
147205 Записывает в bufferDeviceAddressCaptureReplay значение bufferDeviceAddressCaptureReplay_
147206 Возвращает *this
```

<a id="sym-1973628"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setBufferDeviceAddressCaptureReplay

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147209 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setBufferDeviceAddressCaptureReplay(Bool32 bufferDeviceAddressCaptureReplay_)
```

Границы Ctags · строки 147209–147214

```
147212 Записывает в bufferDeviceAddressCaptureReplay значение bufferDeviceAddressCaptureReplay_
147213 Возвращает std::move( *this )
```

<a id="sym-1973629"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setBufferDeviceAddressMultiDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147216 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setBufferDeviceAddressMultiDevice(Bool32 bufferDeviceAddressMultiDevice_)
```

Границы Ctags · строки 147216–147220

```
147218 Записывает в bufferDeviceAddressMultiDevice значение bufferDeviceAddressMultiDevice_
147219 Возвращает *this
```

<a id="sym-1973630"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setBufferDeviceAddressMultiDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147222 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setBufferDeviceAddressMultiDevice(Bool32 bufferDeviceAddressMultiDevice_)
```

Границы Ctags · строки 147222–147226

```
147224 Записывает в bufferDeviceAddressMultiDevice значение bufferDeviceAddressMultiDevice_
147225 Возвращает std::move( *this )
```

<a id="sym-1973631"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setVulkanMemoryModel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147228 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setVulkanMemoryModel(Bool32 vulkanMemoryModel_)
```

Границы Ctags · строки 147228–147232

```
147230 Записывает в vulkanMemoryModel значение vulkanMemoryModel_
147231 Возвращает *this
```

<a id="sym-1973632"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setVulkanMemoryModel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147234 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setVulkanMemoryModel(Bool32 vulkanMemoryModel_)
```

Границы Ctags · строки 147234–147238

```
147236 Записывает в vulkanMemoryModel значение vulkanMemoryModel_
147237 Возвращает std::move( *this )
```

<a id="sym-1973633"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setVulkanMemoryModelDeviceScope

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147240 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setVulkanMemoryModelDeviceScope(Bool32 vulkanMemoryModelDeviceScope_)
```

Границы Ctags · строки 147240–147244

```
147242 Записывает в vulkanMemoryModelDeviceScope значение vulkanMemoryModelDeviceScope_
147243 Возвращает *this
```

<a id="sym-1973634"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setVulkanMemoryModelDeviceScope

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147246 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setVulkanMemoryModelDeviceScope(Bool32 vulkanMemoryModelDeviceScope_)
```

Границы Ctags · строки 147246–147250

```
147248 Записывает в vulkanMemoryModelDeviceScope значение vulkanMemoryModelDeviceScope_
147249 Возвращает std::move( *this )
```

<a id="sym-1973635"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setVulkanMemoryModelAvailabilityVisibilityChains

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147253 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setVulkanMemoryModelAvailabilityVisibilityChains(Bool32 vulkanMemoryModelAvailabilityVisibilityChains_)
```

AST · строки 147253–147258

```
147256 Записывает в vulkanMemoryModelAvailabilityVisibilityChains значение vulkanMemoryModelAvailabilityVisibilityChains_
147257 Возвращает *this
```

<a id="sym-1973636"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setVulkanMemoryModelAvailabilityVisibilityChains

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147261 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setVulkanMemoryModelAvailabilityVisibilityChains(Bool32 vulkanMemoryModelAvailabilityVisibilityChains_)
```

AST · строки 147261–147266

```
147264 Записывает в vulkanMemoryModelAvailabilityVisibilityChains значение vulkanMemoryModelAvailabilityVisibilityChains_
147265 Возвращает std::move( *this )
```

<a id="sym-1973637"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderOutputViewportIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147268 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderOutputViewportIndex(Bool32 shaderOutputViewportIndex_)
```

Границы Ctags · строки 147268–147272

```
147270 Записывает в shaderOutputViewportIndex значение shaderOutputViewportIndex_
147271 Возвращает *this
```

<a id="sym-1973638"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderOutputViewportIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147274 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderOutputViewportIndex(Bool32 shaderOutputViewportIndex_)
```

Границы Ctags · строки 147274–147278

```
147276 Записывает в shaderOutputViewportIndex значение shaderOutputViewportIndex_
147277 Возвращает std::move( *this )
```

<a id="sym-1973639"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderOutputLayer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147280 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderOutputLayer(Bool32 shaderOutputLayer_)
```

Границы Ctags · строки 147280–147284

```
147282 Записывает в shaderOutputLayer значение shaderOutputLayer_
147283 Возвращает *this
```

<a id="sym-1973640"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderOutputLayer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147286 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setShaderOutputLayer(Bool32 shaderOutputLayer_)
```

Границы Ctags · строки 147286–147290

```
147288 Записывает в shaderOutputLayer значение shaderOutputLayer_
147289 Возвращает std::move( *this )
```

<a id="sym-1973641"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setSubgroupBroadcastDynamicId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147292 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setSubgroupBroadcastDynamicId(Bool32 subgroupBroadcastDynamicId_)
```

Границы Ctags · строки 147292–147296

```
147294 Записывает в subgroupBroadcastDynamicId значение subgroupBroadcastDynamicId_
147295 Возвращает *this
```

<a id="sym-1973642"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setSubgroupBroadcastDynamicId

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147298 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan12Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::setSubgroupBroadcastDynamicId(Bool32 subgroupBroadcastDynamicId_)
```

Границы Ctags · строки 147298–147302

```
147300 Записывает в subgroupBroadcastDynamicId значение subgroupBroadcastDynamicId_
147301 Возвращает std::move( *this )
```

<a id="sym-1973643"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator VkPhysicalDeviceVulkan12Features const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147305 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator VkPhysicalDeviceVulkan12Features const&() const
```

Границы Ctags · строки 147305–147308

```
147307 Возвращает *reinterpret_cast<const VkPhysicalDeviceVulkan12Features *>( this )
```

<a id="sym-1973644"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator VkPhysicalDeviceVulkan12Features&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147310 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator VkPhysicalDeviceVulkan12Features&()
```

Границы Ctags · строки 147310–147313

```
147312 Возвращает *reinterpret_cast<VkPhysicalDeviceVulkan12Features *>( this )
```

<a id="sym-1973645"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator VkPhysicalDeviceVulkan12Features const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147315 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator VkPhysicalDeviceVulkan12Features const*() const
```

Границы Ctags · строки 147315–147318

```
147317 Возвращает reinterpret_cast<const VkPhysicalDeviceVulkan12Features *>( this )
```

<a id="sym-1973646"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator VkPhysicalDeviceVulkan12Features*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147320 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator VkPhysicalDeviceVulkan12Features*()
```

Границы Ctags · строки 147320–147323

```
147322 Возвращает reinterpret_cast<VkPhysicalDeviceVulkan12Features *>( this )
```

<a id="sym-1973647"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147375 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, samplerMirrorClampToEdge, drawIndirectCount, storageBuffer8BitAccess, uniformAndStorageBuffer8BitAccess, storagePushConstant8, shaderBufferInt64Atomics, shaderSharedInt64Atomics, shaderFloat16, shaderInt8, descriptorIndexing, shaderInputAttachmentArrayDynamicIndexing, shaderUniformTexelBufferArrayDynamicIndexing, shaderStorageTexelBufferArrayDynamicIndexing, shaderUniformBufferArrayNonUniformIndexing, shaderSampledImageArrayNonUniformIndexing, shaderStorageBufferArrayNonUniformIndexing, shaderStorageImageArrayNonUniformIndexing, shaderInputAttachmentArrayNonUniformIndexing, shaderUniformTexelBufferArrayNonUniformIndexing, shaderStorageTexelBufferArrayNonUniformIndexing, descriptorBindingUniformBufferUpdateAfterBind, descriptorBindingSampledImageUpdateAfterBind, descriptorBindingStorageImageUpdateAfterBind, descriptorBindingStorageBufferUpdateAfterBind, descriptorBindingUniformTexelBufferUpdateAfterBind, descriptorBindingStorageTexelBufferUpdateAfterBind, descriptorBindingUpdateUnusedWhilePending, descriptorBindingPartiallyBound, descriptorBindingVariableDescriptorCount, runtimeDescriptorArray, samplerFilterMinmax, scalarBlockLayout, imagelessFramebuffer, uniformBufferStandardLayout, shaderSubgroupExtendedTypes, separateDepthStencilLayouts, hostQueryReset, timelineSemaphore, bufferDeviceAddress, bufferDeviceAddressCaptureReplay, bufferDeviceAddressMultiDevice, vulkanMemoryModel, vulkanMemoryModelDeviceScope, vulkanMemoryModelAvailabilityVisibilityChains, shaderOutputViewportIndex, shaderOutputLayer, subgroupBroadcastDynamicId . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147375–147426

```
147377 Возвращает std::tie( sType, pNext, samplerMirrorClampToEdge, drawIndirectCount, storageBuffer8BitAccess, uniformAndStorageBuffer8BitAccess, storagePushConstant8, shaderBufferInt64Atomics, shaderSharedInt64Atomics, shaderFloat16, shaderInt8, descriptorIndexing, shaderInputAttachmentArrayDynamicIndexing, shaderUniformTexelBufferArrayDynamicIndexing, shaderStorageTexelBufferArrayDynamicIndexing, shaderUniformBufferArrayNonUniformIndexing, shaderSampledImageArrayNonUniformIndexing, shaderStorageBufferArrayNonUniformIndexing, shaderStorageImageArrayNonUniformIndexing, shaderInputAttachmentArrayNonUniformIndexing, shaderUniformTexelBufferArrayNonUniformIndexing, shaderStorageTexelBufferArrayNonUniformIndexing, descriptorBindingUniformBufferUpdateAfterBind, descriptorBindingSampledImageUpdateAfterBind, descriptorBindingStorageImageUpdateAfterBind, descriptorBindingStorageBufferUpdateAfterBind, descriptorBindingUniformTexelBufferUpdateAfterBind, descriptorBindingStorageTexelBufferUpdateAfterBind, descriptorBindingUpdateUnusedWhilePending, descriptorBindingPartiallyBound, descriptorBindingVariableDescriptorCount, runtimeDescriptorArray, samplerFilterMinmax, scalarBlockLayout, imagelessFramebuffer, uniformBufferStandardLayout, shaderSubgroupExtendedTypes, separateDepthStencilLayouts, hostQueryReset, timelineSemaphore, bufferDeviceAddress, bufferDeviceAddressCaptureReplay, bufferDeviceAddressMultiDevice, vulkanMemoryModel, vulkanMemoryModelDeviceScope, vulkanMemoryModelAvailabilityVisibilityChains, shaderOutputViewportIndex, shaderOutputLayer, subgroupBroadcastDynamicId )
```

<a id="sym-1973648"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147430 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator <=>(PhysicalDeviceVulkan12Features const &) const
```

Явное объявление · строки 147430–147430

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973649"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147432 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator ==(PhysicalDeviceVulkan12Features const & rhs) const
```

AST · строки 147432–147473

```
147434 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
147435   Возвращает this->reflect() == rhs.reflect()
147436   Ветка препроцессора — # else
147437     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( samplerMirrorClampToEdge == rhs.samplerMirrorClampToEdge ) && ( drawIndirectCount == rhs.drawIndirectCount ) && ( storageBuffer8BitAccess == rhs.storageBuffer8BitAccess ) && ( uniformAndStorageBuffer8BitAccess == rhs.uniformAndStorageBuffer8BitAccess ) && ( storagePushConstant8 == rhs.storagePushConstant8 ) && ( shaderBufferInt64Atomics == rhs.shaderBufferInt64Atomics ) && ( shaderSharedInt64Atomics == rhs.shaderSharedInt64Atomics ) && ( shaderFloat16 == rhs.shaderFloat16 ) && ( shaderInt8 == rhs.shaderInt8 ) && ( descriptorIndexing == rhs.descriptorIndexing ) && ( shaderInputAttachmentArrayDynamicIndexing == rhs.shaderInputAttachmentArrayDynamicIndexing ) && ( shaderUniformTexelBufferArrayDynamicIndexing == rhs.shaderUniformTexelBufferArrayDynamicIndexing ) && ( shaderStorageTexelBufferArrayDynamicIndexing == rhs.shaderStorageTexelBufferArrayDynamicIndexing ) && ( shaderUniformBufferArrayNonUniformIndexing == rhs.shaderUniformBufferArrayNonUniformIndexing ) && ( shaderSampledImageArrayNonUniformIndexing == rhs.shaderSampledImageArrayNonUniformIndexing ) && ( shaderStorageBufferArrayNonUniformIndexing == rhs.shaderStorageBufferArrayNonUniformIndexing ) && ( shaderStorageImageArrayNonUniformIndexing == rhs.shaderStorageImageArrayNonUniformIndexing ) && ( shaderInputAttachmentArrayNonUniformIndexing == rhs.shaderInputAttachmentArrayNonUniformIndexing ) && ( shaderUniformTexelBufferArrayNonUniformIndexing == rhs.shaderUniformTexelBufferArrayNonUniformIndexing ) && ( shaderStorageTexelBufferArrayNonUniformIndexing == rhs.shaderStorageTexelBufferArrayNonUniformIndexing ) && ( descriptorBindingUniformBufferUpdateAfterBind == rhs.descriptorBindingUniformBufferUpdateAfterBind ) && ( descriptorBindingSampledImageUpdateAfterBind == rhs.descriptorBindingSampledImageUpdateAfterBind ) && ( descriptorBindingStorageImageUpdateAfterBind == rhs.descriptorBindingStorageImageUpdateAfterBind ) && ( descriptorBindingStorageBufferUpdateAfterBind == rhs.descriptorBindingStorageBufferUpdateAfterBind ) && ( descriptorBindingUniformTexelBufferUpdateAfterBind == rhs.descriptorBindingUniformTexelBufferUpdateAfterBind ) && ( descriptorBindingStorageTexelBufferUpdateAfterBind == rhs.descriptorBindingStorageTexelBufferUpdateAfterBind ) && ( descriptorBindingUpdateUnusedWhilePending == rhs.descriptorBindingUpdateUnusedWhilePending ) && ( descriptorBindingPartiallyBound == rhs.descriptorBindingPartiallyBound ) && ( descriptorBindingVariableDescriptorCount == rhs.descriptorBindingVariableDescriptorCount ) && ( runtimeDescriptorArray == rhs.runtimeDescriptorArray ) && ( samplerFilterMinmax == rhs.samplerFilterMinmax ) && ( scalarBlockLayout == rhs.scalarBlockLayout ) && ( imagelessFramebuffer == rhs.imagelessFramebuffer ) && ( uniformBufferStandardLayout == rhs.uniformBufferStandardLayout ) && ( shaderSubgroupExtendedTypes == rhs.shaderSubgroupExtendedTypes ) && ( separateDepthStencilLayouts == rhs.separateDepthStencilLayouts ) && ( hostQueryReset == rhs.hostQueryReset ) && ( timelineSemaphore == rhs.timelineSemaphore ) && ( bufferDeviceAddress == rhs.bufferDeviceAddress ) && ( bufferDeviceAddressCaptureReplay == rhs.bufferDeviceAddressCaptureReplay ) && ( bufferDeviceAddressMultiDevice == rhs.bufferDeviceAddressMultiDevice ) && ( vulkanMemoryModel == rhs.vulkanMemoryModel ) && ( vulkanMemoryModelDeviceScope == rhs.vulkanMemoryModelDeviceScope ) && ( vulkanMemoryModelAvailabilityVisibilityChains == rhs.vulkanMemoryModelAvailabilityVisibilityChains ) && ( shaderOutputViewportIndex == rhs.shaderOutputViewportIndex ) && ( shaderOutputLayer == rhs.shaderOutputLayer ) && ( subgroupBroadcastDynamicId == rhs.subgroupBroadcastDynamicId )
```

<a id="sym-1973650"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147475 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features::operator !=(PhysicalDeviceVulkan12Features const & rhs) const
```

AST · строки 147475–147478

```
147477 Возвращает !operator==( rhs )
```

<a id="sym-1973651"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::PhysicalDeviceVulkan12Properties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147558 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::PhysicalDeviceVulkan12Properties(DriverId driverID_=DriverId::eAmdProprietary,std::array<char,VK_MAX_DRIVER_NAME_SIZE> const & driverName_={},std::array<char,VK_MAX_DRIVER_INFO_SIZE> const & driverInfo_={},ConformanceVersion conformanceVersion_={},ShaderFloatControlsIndependence denormBehaviorIndependence_=ShaderFloatControlsIndependence::e32BitOnly,ShaderFloatControlsIndependence roundingModeIndependence_=ShaderFloatControlsIndependence::e32BitOnly,Bool32 shaderSignedZeroInfNanPreserveFloat16_={},Bool32 shaderSignedZeroInfNanPreserveFloat32_={},Bool32 shaderSignedZeroInfNanPreserveFloat64_={},Bool32 shaderDenormPreserveFloat16_={},Bool32 shaderDenormPreserveFloat32_={},Bool32 shaderDenormPreserveFloat64_={},Bool32 shaderDenormFlushToZeroFloat16_={},Bool32 shaderDenormFlushToZeroFloat32_={},Bool32 shaderDenormFlushToZeroFloat64_={},Bool32 shaderRoundingModeRTEFloat16_={},Bool32 shaderRoundingModeRTEFloat32_={},Bool32 shaderRoundingModeRTEFloat64_={},Bool32 shaderRoundingModeRTZFloat16_={},Bool32 shaderRoundingModeRTZFloat32_={},Bool32 shaderRoundingModeRTZFloat64_={},uint32_t maxUpdateAfterBindDescriptorsInAllPools_={},Bool32 shaderUniformBufferArrayNonUniformIndexingNative_={},Bool32 shaderSampledImageArrayNonUniformIndexingNative_={},Bool32 shaderStorageBufferArrayNonUniformIndexingNative_={},Bool32 shaderStorageImageArrayNonUniformIndexingNative_={},Bool32 shaderInputAttachmentArrayNonUniformIndexingNative_={},Bool32 robustBufferAccessUpdateAfterBind_={},Bool32 quadDivergentImplicitLod_={},uint32_t maxPerStageDescriptorUpdateAfterBindSamplers_={},uint32_t maxPerStageDescriptorUpdateAfterBindUniformBuffers_={},uint32_t maxPerStageDescriptorUpdateAfterBindStorageBuffers_={},uint32_t maxPerStageDescriptorUpdateAfterBindSampledImages_={},uint32_t maxPerStageDescriptorUpdateAfterBindStorageImages_={},uint32_t maxPerStageDescriptorUpdateAfterBindInputAttachments_={},uint32_t maxPerStageUpdateAfterBindResources_={},uint32_t maxDescriptorSetUpdateAfterBindSamplers_={},uint32_t maxDescriptorSetUpdateAfterBindUniformBuffers_={},uint32_t maxDescriptorSetUpdateAfterBindUniformBuffersDynamic_={},uint32_t maxDescriptorSetUpdateAfterBindStorageBuffers_={},uint32_t maxDescriptorSetUpdateAfterBindStorageBuffersDynamic_={},uint32_t maxDescriptorSetUpdateAfterBindSampledImages_={},uint32_t maxDescriptorSetUpdateAfterBindStorageImages_={},uint32_t maxDescriptorSetUpdateAfterBindInputAttachments_={},ResolveModeFlags supportedDepthResolveModes_={},ResolveModeFlags supportedStencilResolveModes_={},Bool32 independentResolveNone_={},Bool32 independentResolve_={},Bool32 filterMinmaxSingleComponentFormats_={},Bool32 filterMinmaxImageComponentMapping_={},uint64_t maxTimelineSemaphoreValueDifference_={},SampleCountFlags framebufferIntegerColorSampleCounts_={},void * pNext_=nullptr)
```

AST · строки 147558–147665

```
147611 Инициализирует — : pNext{ pNext_ } , driverID{ driverID_ } , driverName{ driverName_ } , driverInfo{ driverInfo_ } , conformanceVersion{ conformanceVersion_ } , denormBehaviorIndependence{ denormBehaviorIndependence_ } , roundingModeIndependence{ roundingModeIndependence_ } , shaderSignedZeroInfNanPreserveFloat16{ shaderSignedZeroInfNanPreserveFloat16_ } , shaderSignedZeroInfNanPreserveFloat32{ shaderSignedZeroInfNanPreserveFloat32_ } , shaderSignedZeroInfNanPreserveFloat64{ shaderSignedZeroInfNanPreserveFloat64_ } , shaderDenormPreserveFloat16{ shaderDenormPreserveFloat16_ } , shaderDenormPreserveFloat32{ shaderDenormPreserveFloat32_ } , shaderDenormPreserveFloat64{ shaderDenormPreserveFloat64_ } , shaderDenormFlushToZeroFloat16{ shaderDenormFlushToZeroFloat16_ } , shaderDenormFlushToZeroFloat32{ shaderDenormFlushToZeroFloat32_ } , shaderDenormFlushToZeroFloat64{ shaderDenormFlushToZeroFloat64_ } , shaderRoundingModeRTEFloat16{ shaderRoundingModeRTEFloat16_ } , shaderRoundingModeRTEFloat32{ shaderRoundingModeRTEFloat32_ } , shaderRoundingModeRTEFloat64{ shaderRoundingModeRTEFloat64_ } , shaderRoundingModeRTZFloat16{ shaderRoundingModeRTZFloat16_ } , shaderRoundingModeRTZFloat32{ shaderRoundingModeRTZFloat32_ } , shaderRoundingModeRTZFloat64{ shaderRoundingModeRTZFloat64_ } , maxUpdateAfterBindDescriptorsInAllPools{ maxUpdateAfterBindDescriptorsInAllPools_ } , shaderUniformBufferArrayNonUniformIndexingNative{ shaderUniformBufferArrayNonUniformIndexingNative_ } , shaderSampledImageArrayNonUniformIndexingNative{ shaderSampledImageArrayNonUniformIndexingNative_ } , shaderStorageBufferArrayNonUniformIndexingNative{ shaderStorageBufferArrayNonUniformIndexingNative_ } , shaderStorageImageArrayNonUniformIndexingNative{ shaderStorageImageArrayNonUniformIndexingNative_ } , shaderInputAttachmentArrayNonUniformIndexingNative{ shaderInputAttachmentArrayNonUniformIndexingNative_ } , robustBufferAccessUpdateAfterBind{ robustBufferAccessUpdateAfterBind_ } , quadDivergentImplicitLod{ quadDivergentImplicitLod_ } , maxPerStageDescriptorUpdateAfterBindSamplers{ maxPerStageDescriptorUpdateAfterBindSamplers_ } , maxPerStageDescriptorUpdateAfterBindUniformBuffers{ maxPerStageDescriptorUpdateAfterBindUniformBuffers_ } , maxPerStageDescriptorUpdateAfterBindStorageBuffers{ maxPerStageDescriptorUpdateAfterBindStorageBuffers_ } , maxPerStageDescriptorUpdateAfterBindSampledImages{ maxPerStageDescriptorUpdateAfterBindSampledImages_ } , maxPerStageDescriptorUpdateAfterBindStorageImages{ maxPerStageDescriptorUpdateAfterBindStorageImages_ } , maxPerStageDescriptorUpdateAfterBindInputAttachments{ maxPerStageDescriptorUpdateAfterBindInputAttachments_ } , maxPerStageUpdateAfterBindResources{ maxPerStageUpdateAfterBindResources_ } , maxDescriptorSetUpdateAfterBindSamplers{ maxDescriptorSetUpdateAfterBindSamplers_ } , maxDescriptorSetUpdateAfterBindUniformBuffers{ maxDescriptorSetUpdateAfterBindUniformBuffers_ } , maxDescriptorSetUpdateAfterBindUniformBuffersDynamic{ maxDescriptorSetUpdateAfterBindUniformBuffersDynamic_ } , maxDescriptorSetUpdateAfterBindStorageBuffers{ maxDescriptorSetUpdateAfterBindStorageBuffers_ } , maxDescriptorSetUpdateAfterBindStorageBuffersDynamic{ maxDescriptorSetUpdateAfterBindStorageBuffersDynamic_ } , maxDescriptorSetUpdateAfterBindSampledImages{ maxDescriptorSetUpdateAfterBindSampledImages_ } , maxDescriptorSetUpdateAfterBindStorageImages{ maxDescriptorSetUpdateAfterBindStorageImages_ } , maxDescriptorSetUpdateAfterBindInputAttachments{ maxDescriptorSetUpdateAfterBindInputAttachments_ } , supportedDepthResolveModes{ supportedDepthResolveModes_ } , supportedStencilResolveModes{ supportedStencilResolveModes_ } , independentResolveNone{ independentResolveNone_ } , independentResolve{ independentResolve_ } , filterMinmaxSingleComponentFormats{ filterMinmaxSingleComponentFormats_ } , filterMinmaxImageComponentMapping{ filterMinmaxImageComponentMapping_ } , maxTimelineSemaphoreValueDifference{ maxTimelineSemaphoreValueDifference_ } , framebufferIntegerColorSampleCounts{ framebufferIntegerColorSampleCounts_ }
147664 Пустое тело функции.
```

<a id="sym-1973652"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::PhysicalDeviceVulkan12Properties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147667 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::PhysicalDeviceVulkan12Properties(PhysicalDeviceVulkan12Properties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973653"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::PhysicalDeviceVulkan12Properties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147669 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::PhysicalDeviceVulkan12Properties(VkPhysicalDeviceVulkan12Properties const & rhs)
```

AST · строки 147669–147672

```
147670 Инициализирует — : PhysicalDeviceVulkan12Properties( *reinterpret_cast<PhysicalDeviceVulkan12Properties const *>( &rhs ) )
147671 Пустое тело функции.
```

<a id="sym-1973654"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147674 · prototype

```
PhysicalDeviceVulkan12Properties & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator =(PhysicalDeviceVulkan12Properties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973655"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147677 · function

```
PhysicalDeviceVulkan12Properties & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator =(VkPhysicalDeviceVulkan12Properties const & rhs)
```

Границы Ctags · строки 147677–147681

```
147679 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVulkan12Properties const *>( &rhs )
147680 Возвращает *this
```

<a id="sym-1973656"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator VkPhysicalDeviceVulkan12Properties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147683 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator VkPhysicalDeviceVulkan12Properties const&() const
```

Границы Ctags · строки 147683–147686

```
147685 Возвращает *reinterpret_cast<const VkPhysicalDeviceVulkan12Properties *>( this )
```

<a id="sym-1973657"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator VkPhysicalDeviceVulkan12Properties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147688 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator VkPhysicalDeviceVulkan12Properties&()
```

Границы Ctags · строки 147688–147691

```
147690 Возвращает *reinterpret_cast<VkPhysicalDeviceVulkan12Properties *>( this )
```

<a id="sym-1973658"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator VkPhysicalDeviceVulkan12Properties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147693 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator VkPhysicalDeviceVulkan12Properties const*() const
```

Границы Ctags · строки 147693–147696

```
147695 Возвращает reinterpret_cast<const VkPhysicalDeviceVulkan12Properties *>( this )
```

<a id="sym-1973659"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator VkPhysicalDeviceVulkan12Properties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147698 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator VkPhysicalDeviceVulkan12Properties*()
```

Границы Ctags · строки 147698–147701

```
147700 Возвращает reinterpret_cast<VkPhysicalDeviceVulkan12Properties *>( this )
```

<a id="sym-1973660"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147758 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, driverID, driverName, driverInfo, conformanceVersion, denormBehaviorIndependence, roundingModeIndependence, shaderSignedZeroInfNanPreserveFloat16, shaderSignedZeroInfNanPreserveFloat32, shaderSignedZeroInfNanPreserveFloat64, shaderDenormPreserveFloat16, shaderDenormPreserveFloat32, shaderDenormPreserveFloat64, shaderDenormFlushToZeroFloat16, shaderDenormFlushToZeroFloat32, shaderDenormFlushToZeroFloat64, shaderRoundingModeRTEFloat16, shaderRoundingModeRTEFloat32, shaderRoundingModeRTEFloat64, shaderRoundingModeRTZFloat16, shaderRoundingModeRTZFloat32, shaderRoundingModeRTZFloat64, maxUpdateAfterBindDescriptorsInAllPools, shaderUniformBufferArrayNonUniformIndexingNative, shaderSampledImageArrayNonUniformIndexingNative, shaderStorageBufferArrayNonUniformIndexingNative, shaderStorageImageArrayNonUniformIndexingNative, shaderInputAttachmentArrayNonUniformIndexingNative, robustBufferAccessUpdateAfterBind, quadDivergentImplicitLod, maxPerStageDescriptorUpdateAfterBindSamplers, maxPerStageDescriptorUpdateAfterBindUniformBuffers, maxPerStageDescriptorUpdateAfterBindStorageBuffers, maxPerStageDescriptorUpdateAfterBindSampledImages, maxPerStageDescriptorUpdateAfterBindStorageImages, maxPerStageDescriptorUpdateAfterBindInputAttachments, maxPerStageUpdateAfterBindResources, maxDescriptorSetUpdateAfterBindSamplers, maxDescriptorSetUpdateAfterBindUniformBuffers, maxDescriptorSetUpdateAfterBindUniformBuffersDynamic, maxDescriptorSetUpdateAfterBindStorageBuffers, maxDescriptorSetUpdateAfterBindStorageBuffersDynamic, maxDescriptorSetUpdateAfterBindSampledImages, maxDescriptorSetUpdateAfterBindStorageImages, maxDescriptorSetUpdateAfterBindInputAttachments, supportedDepthResolveModes, supportedStencilResolveModes, independentResolveNone, independentResolve, filterMinmaxSingleComponentFormats, filterMinmaxImageComponentMapping, maxTimelineSemaphoreValueDifference, framebufferIntegerColorSampleCounts . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147758–147814

```
147760 Возвращает std::tie( sType, pNext, driverID, driverName, driverInfo, conformanceVersion, denormBehaviorIndependence, roundingModeIndependence, shaderSignedZeroInfNanPreserveFloat16, shaderSignedZeroInfNanPreserveFloat32, shaderSignedZeroInfNanPreserveFloat64, shaderDenormPreserveFloat16, shaderDenormPreserveFloat32, shaderDenormPreserveFloat64, shaderDenormFlushToZeroFloat16, shaderDenormFlushToZeroFloat32, shaderDenormFlushToZeroFloat64, shaderRoundingModeRTEFloat16, shaderRoundingModeRTEFloat32, shaderRoundingModeRTEFloat64, shaderRoundingModeRTZFloat16, shaderRoundingModeRTZFloat32, shaderRoundingModeRTZFloat64, maxUpdateAfterBindDescriptorsInAllPools, shaderUniformBufferArrayNonUniformIndexingNative, shaderSampledImageArrayNonUniformIndexingNative, shaderStorageBufferArrayNonUniformIndexingNative, shaderStorageImageArrayNonUniformIndexingNative, shaderInputAttachmentArrayNonUniformIndexingNative, robustBufferAccessUpdateAfterBind, quadDivergentImplicitLod, maxPerStageDescriptorUpdateAfterBindSamplers, maxPerStageDescriptorUpdateAfterBindUniformBuffers, maxPerStageDescriptorUpdateAfterBindStorageBuffers, maxPerStageDescriptorUpdateAfterBindSampledImages, maxPerStageDescriptorUpdateAfterBindStorageImages, maxPerStageDescriptorUpdateAfterBindInputAttachments, maxPerStageUpdateAfterBindResources, maxDescriptorSetUpdateAfterBindSamplers, maxDescriptorSetUpdateAfterBindUniformBuffers, maxDescriptorSetUpdateAfterBindUniformBuffersDynamic, maxDescriptorSetUpdateAfterBindStorageBuffers, maxDescriptorSetUpdateAfterBindStorageBuffersDynamic, maxDescriptorSetUpdateAfterBindSampledImages, maxDescriptorSetUpdateAfterBindStorageImages, maxDescriptorSetUpdateAfterBindInputAttachments, supportedDepthResolveModes, supportedStencilResolveModes, independentResolveNone, independentResolve, filterMinmaxSingleComponentFormats, filterMinmaxImageComponentMapping, maxTimelineSemaphoreValueDifference, framebufferIntegerColorSampleCounts )
```

<a id="sym-1973661"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147818 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator <=>(PhysicalDeviceVulkan12Properties const & rhs) const
```

AST · строки 147818–147930

```
147820 Если ( auto cmp = sType <=> rhs.sType; cmp != 0 )
147821   Возвращает cmp
147822 Если ( auto cmp = pNext <=> rhs.pNext; cmp != 0 )
147823   Возвращает cmp
147824 Если ( auto cmp = driverID <=> rhs.driverID; cmp != 0 )
147825   Возвращает cmp
147826 Если ( auto cmp = strcmp( driverName, rhs.driverName ); cmp != 0 )
147827   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
147828 Если ( auto cmp = strcmp( driverInfo, rhs.driverInfo ); cmp != 0 )
147829   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
147830 Если ( auto cmp = conformanceVersion <=> rhs.conformanceVersion; cmp != 0 )
147831   Возвращает cmp
147832 Если ( auto cmp = denormBehaviorIndependence <=> rhs.denormBehaviorIndependence; cmp != 0 )
147833   Возвращает cmp
147834 Если ( auto cmp = roundingModeIndependence <=> rhs.roundingModeIndependence; cmp != 0 )
147835   Возвращает cmp
147836 Если ( auto cmp = shaderSignedZeroInfNanPreserveFloat16 <=> rhs.shaderSignedZeroInfNanPreserveFloat16; cmp != 0 )
147837   Возвращает cmp
147838 Если ( auto cmp = shaderSignedZeroInfNanPreserveFloat32 <=> rhs.shaderSignedZeroInfNanPreserveFloat32; cmp != 0 )
147839   Возвращает cmp
147840 Если ( auto cmp = shaderSignedZeroInfNanPreserveFloat64 <=> rhs.shaderSignedZeroInfNanPreserveFloat64; cmp != 0 )
147841   Возвращает cmp
147842 Если ( auto cmp = shaderDenormPreserveFloat16 <=> rhs.shaderDenormPreserveFloat16; cmp != 0 )
147843   Возвращает cmp
147844 Если ( auto cmp = shaderDenormPreserveFloat32 <=> rhs.shaderDenormPreserveFloat32; cmp != 0 )
147845   Возвращает cmp
147846 Если ( auto cmp = shaderDenormPreserveFloat64 <=> rhs.shaderDenormPreserveFloat64; cmp != 0 )
147847   Возвращает cmp
147848 Если ( auto cmp = shaderDenormFlushToZeroFloat16 <=> rhs.shaderDenormFlushToZeroFloat16; cmp != 0 )
147849   Возвращает cmp
147850 Если ( auto cmp = shaderDenormFlushToZeroFloat32 <=> rhs.shaderDenormFlushToZeroFloat32; cmp != 0 )
147851   Возвращает cmp
147852 Если ( auto cmp = shaderDenormFlushToZeroFloat64 <=> rhs.shaderDenormFlushToZeroFloat64; cmp != 0 )
147853   Возвращает cmp
147854 Если ( auto cmp = shaderRoundingModeRTEFloat16 <=> rhs.shaderRoundingModeRTEFloat16; cmp != 0 )
147855   Возвращает cmp
147856 Если ( auto cmp = shaderRoundingModeRTEFloat32 <=> rhs.shaderRoundingModeRTEFloat32; cmp != 0 )
147857   Возвращает cmp
147858 Если ( auto cmp = shaderRoundingModeRTEFloat64 <=> rhs.shaderRoundingModeRTEFloat64; cmp != 0 )
147859   Возвращает cmp
147860 Если ( auto cmp = shaderRoundingModeRTZFloat16 <=> rhs.shaderRoundingModeRTZFloat16; cmp != 0 )
147861   Возвращает cmp
147862 Если ( auto cmp = shaderRoundingModeRTZFloat32 <=> rhs.shaderRoundingModeRTZFloat32; cmp != 0 )
147863   Возвращает cmp
147864 Если ( auto cmp = shaderRoundingModeRTZFloat64 <=> rhs.shaderRoundingModeRTZFloat64; cmp != 0 )
147865   Возвращает cmp
147866 Если ( auto cmp = maxUpdateAfterBindDescriptorsInAllPools <=> rhs.maxUpdateAfterBindDescriptorsInAllPools; cmp != 0 )
147867   Возвращает cmp
147868 Если ( auto cmp = shaderUniformBufferArrayNonUniformIndexingNative <=> rhs.shaderUniformBufferArrayNonUniformIndexingNative; cmp != 0 )
147869   Возвращает cmp
147870 Если ( auto cmp = shaderSampledImageArrayNonUniformIndexingNative <=> rhs.shaderSampledImageArrayNonUniformIndexingNative; cmp != 0 )
147871   Возвращает cmp
147872 Если ( auto cmp = shaderStorageBufferArrayNonUniformIndexingNative <=> rhs.shaderStorageBufferArrayNonUniformIndexingNative; cmp != 0 )
147873   Возвращает cmp
147874 Если ( auto cmp = shaderStorageImageArrayNonUniformIndexingNative <=> rhs.shaderStorageImageArrayNonUniformIndexingNative; cmp != 0 )
147875   Возвращает cmp
147876 Если ( auto cmp = shaderInputAttachmentArrayNonUniformIndexingNative <=> rhs.shaderInputAttachmentArrayNonUniformIndexingNative; cmp != 0 )
147877   Возвращает cmp
147878 Если ( auto cmp = robustBufferAccessUpdateAfterBind <=> rhs.robustBufferAccessUpdateAfterBind; cmp != 0 )
147879   Возвращает cmp
147880 Если ( auto cmp = quadDivergentImplicitLod <=> rhs.quadDivergentImplicitLod; cmp != 0 )
147881   Возвращает cmp
147882 Если ( auto cmp = maxPerStageDescriptorUpdateAfterBindSamplers <=> rhs.maxPerStageDescriptorUpdateAfterBindSamplers; cmp != 0 )
147883   Возвращает cmp
147884 Если ( auto cmp = maxPerStageDescriptorUpdateAfterBindUniformBuffers <=> rhs.maxPerStageDescriptorUpdateAfterBindUniformBuffers; cmp != 0 )
147885   Возвращает cmp
147886 Если ( auto cmp = maxPerStageDescriptorUpdateAfterBindStorageBuffers <=> rhs.maxPerStageDescriptorUpdateAfterBindStorageBuffers; cmp != 0 )
147887   Возвращает cmp
147888 Если ( auto cmp = maxPerStageDescriptorUpdateAfterBindSampledImages <=> rhs.maxPerStageDescriptorUpdateAfterBindSampledImages; cmp != 0 )
147889   Возвращает cmp
147890 Если ( auto cmp = maxPerStageDescriptorUpdateAfterBindStorageImages <=> rhs.maxPerStageDescriptorUpdateAfterBindStorageImages; cmp != 0 )
147891   Возвращает cmp
147892 Если ( auto cmp = maxPerStageDescriptorUpdateAfterBindInputAttachments <=> rhs.maxPerStageDescriptorUpdateAfterBindInputAttachments; cmp != 0 )
147893   Возвращает cmp
147894 Если ( auto cmp = maxPerStageUpdateAfterBindResources <=> rhs.maxPerStageUpdateAfterBindResources; cmp != 0 )
147895   Возвращает cmp
147896 Если ( auto cmp = maxDescriptorSetUpdateAfterBindSamplers <=> rhs.maxDescriptorSetUpdateAfterBindSamplers; cmp != 0 )
147897   Возвращает cmp
147898 Если ( auto cmp = maxDescriptorSetUpdateAfterBindUniformBuffers <=> rhs.maxDescriptorSetUpdateAfterBindUniformBuffers; cmp != 0 )
147899   Возвращает cmp
147900 Если ( auto cmp = maxDescriptorSetUpdateAfterBindUniformBuffersDynamic <=> rhs.maxDescriptorSetUpdateAfterBindUniformBuffersDynamic; cmp != 0 )
147901   Возвращает cmp
147902 Если ( auto cmp = maxDescriptorSetUpdateAfterBindStorageBuffers <=> rhs.maxDescriptorSetUpdateAfterBindStorageBuffers; cmp != 0 )
147903   Возвращает cmp
147904 Если ( auto cmp = maxDescriptorSetUpdateAfterBindStorageBuffersDynamic <=> rhs.maxDescriptorSetUpdateAfterBindStorageBuffersDynamic; cmp != 0 )
147905   Возвращает cmp
147906 Если ( auto cmp = maxDescriptorSetUpdateAfterBindSampledImages <=> rhs.maxDescriptorSetUpdateAfterBindSampledImages; cmp != 0 )
147907   Возвращает cmp
147908 Если ( auto cmp = maxDescriptorSetUpdateAfterBindStorageImages <=> rhs.maxDescriptorSetUpdateAfterBindStorageImages; cmp != 0 )
147909   Возвращает cmp
147910 Если ( auto cmp = maxDescriptorSetUpdateAfterBindInputAttachments <=> rhs.maxDescriptorSetUpdateAfterBindInputAttachments; cmp != 0 )
147911   Возвращает cmp
147912 Если ( auto cmp = supportedDepthResolveModes <=> rhs.supportedDepthResolveModes; cmp != 0 )
147913   Возвращает cmp
147914 Если ( auto cmp = supportedStencilResolveModes <=> rhs.supportedStencilResolveModes; cmp != 0 )
147915   Возвращает cmp
147916 Если ( auto cmp = independentResolveNone <=> rhs.independentResolveNone; cmp != 0 )
147917   Возвращает cmp
147918 Если ( auto cmp = independentResolve <=> rhs.independentResolve; cmp != 0 )
147919   Возвращает cmp
147920 Если ( auto cmp = filterMinmaxSingleComponentFormats <=> rhs.filterMinmaxSingleComponentFormats; cmp != 0 )
147921   Возвращает cmp
147922 Если ( auto cmp = filterMinmaxImageComponentMapping <=> rhs.filterMinmaxImageComponentMapping; cmp != 0 )
147923   Возвращает cmp
147924 Если ( auto cmp = maxTimelineSemaphoreValueDifference <=> rhs.maxTimelineSemaphoreValueDifference; cmp != 0 )
147925   Возвращает cmp
147926 Если ( auto cmp = framebufferIntegerColorSampleCounts <=> rhs.framebufferIntegerColorSampleCounts; cmp != 0 )
147927   Возвращает cmp
147929 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1973662"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147933 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator ==(PhysicalDeviceVulkan12Properties const & rhs) const
```

Границы Ctags · строки 147933–147976

```
147935 Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( driverID == rhs.driverID ) && ( strcmp( driverName, rhs.driverName ) == 0 ) && ( strcmp( driverInfo, rhs.driverInfo ) == 0 ) && ( conformanceVersion == rhs.conformanceVersion ) && ( denormBehaviorIndependence == rhs.denormBehaviorIndependence ) && ( roundingModeIndependence == rhs.roundingModeIndependence ) && ( shaderSignedZeroInfNanPreserveFloat16 == rhs.shaderSignedZeroInfNanPreserveFloat16 ) && ( shaderSignedZeroInfNanPreserveFloat32 == rhs.shaderSignedZeroInfNanPreserveFloat32 ) && ( shaderSignedZeroInfNanPreserveFloat64 == rhs.shaderSignedZeroInfNanPreserveFloat64 ) && ( shaderDenormPreserveFloat16 == rhs.shaderDenormPreserveFloat16 ) && ( shaderDenormPreserveFloat32 == rhs.shaderDenormPreserveFloat32 ) && ( shaderDenormPreserveFloat64 == rhs.shaderDenormPreserveFloat64 ) && ( shaderDenormFlushToZeroFloat16 == rhs.shaderDenormFlushToZeroFloat16 ) && ( shaderDenormFlushToZeroFloat32 == rhs.shaderDenormFlushToZeroFloat32 ) && ( shaderDenormFlushToZeroFloat64 == rhs.shaderDenormFlushToZeroFloat64 ) && ( shaderRoundingModeRTEFloat16 == rhs.shaderRoundingModeRTEFloat16 ) && ( shaderRoundingModeRTEFloat32 == rhs.shaderRoundingModeRTEFloat32 ) && ( shaderRoundingModeRTEFloat64 == rhs.shaderRoundingModeRTEFloat64 ) && ( shaderRoundingModeRTZFloat16 == rhs.shaderRoundingModeRTZFloat16 ) && ( shaderRoundingModeRTZFloat32 == rhs.shaderRoundingModeRTZFloat32 ) && ( shaderRoundingModeRTZFloat64 == rhs.shaderRoundingModeRTZFloat64 ) && ( maxUpdateAfterBindDescriptorsInAllPools == rhs.maxUpdateAfterBindDescriptorsInAllPools ) && ( shaderUniformBufferArrayNonUniformIndexingNative == rhs.shaderUniformBufferArrayNonUniformIndexingNative ) && ( shaderSampledImageArrayNonUniformIndexingNative == rhs.shaderSampledImageArrayNonUniformIndexingNative ) && ( shaderStorageBufferArrayNonUniformIndexingNative == rhs.shaderStorageBufferArrayNonUniformIndexingNative ) && ( shaderStorageImageArrayNonUniformIndexingNative == rhs.shaderStorageImageArrayNonUniformIndexingNative ) && ( shaderInputAttachmentArrayNonUniformIndexingNative == rhs.shaderInputAttachmentArrayNonUniformIndexingNative ) && ( robustBufferAccessUpdateAfterBind == rhs.robustBufferAccessUpdateAfterBind ) && ( quadDivergentImplicitLod == rhs.quadDivergentImplicitLod ) && ( maxPerStageDescriptorUpdateAfterBindSamplers == rhs.maxPerStageDescriptorUpdateAfterBindSamplers ) && ( maxPerStageDescriptorUpdateAfterBindUniformBuffers == rhs.maxPerStageDescriptorUpdateAfterBindUniformBuffers ) && ( maxPerStageDescriptorUpdateAfterBindStorageBuffers == rhs.maxPerStageDescriptorUpdateAfterBindStorageBuffers ) && ( maxPerStageDescriptorUpdateAfterBindSampledImages == rhs.maxPerStageDescriptorUpdateAfterBindSampledImages ) && ( maxPerStageDescriptorUpdateAfterBindStorageImages == rhs.maxPerStageDescriptorUpdateAfterBindStorageImages ) && ( maxPerStageDescriptorUpdateAfterBindInputAttachments == rhs.maxPerStageDescriptorUpdateAfterBindInputAttachments ) && ( maxPerStageUpdateAfterBindResources == rhs.maxPerStageUpdateAfterBindResources ) && ( maxDescriptorSetUpdateAfterBindSamplers == rhs.maxDescriptorSetUpdateAfterBindSamplers ) && ( maxDescriptorSetUpdateAfterBindUniformBuffers == rhs.maxDescriptorSetUpdateAfterBindUniformBuffers ) && ( maxDescriptorSetUpdateAfterBindUniformBuffersDynamic == rhs.maxDescriptorSetUpdateAfterBindUniformBuffersDynamic ) && ( maxDescriptorSetUpdateAfterBindStorageBuffers == rhs.maxDescriptorSetUpdateAfterBindStorageBuffers ) && ( maxDescriptorSetUpdateAfterBindStorageBuffersDynamic == rhs.maxDescriptorSetUpdateAfterBindStorageBuffersDynamic ) && ( maxDescriptorSetUpdateAfterBindSampledImages == rhs.maxDescriptorSetUpdateAfterBindSampledImages ) && ( maxDescriptorSetUpdateAfterBindStorageImages == rhs.maxDescriptorSetUpdateAfterBindStorageImages ) && ( maxDescriptorSetUpdateAfterBindInputAttachments == rhs.maxDescriptorSetUpdateAfterBindInputAttachments ) && ( supportedDepthResolveModes == rhs.supportedDepthResolveModes ) && ( supportedStencilResolveModes == rhs.supportedStencilResolveModes ) && ( independentResolveNone == rhs.independentResolveNone ) && ( independentResolve == rhs.independentResolve ) && ( filterMinmaxSingleComponentFormats == rhs.filterMinmaxSingleComponentFormats ) && ( filterMinmaxImageComponentMapping == rhs.filterMinmaxImageComponentMapping ) && ( maxTimelineSemaphoreValueDifference == rhs.maxTimelineSemaphoreValueDifference ) && ( framebufferIntegerColorSampleCounts == rhs.framebufferIntegerColorSampleCounts )
```

<a id="sym-1973663"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 147978 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties::operator !=(PhysicalDeviceVulkan12Properties const & rhs) const
```

AST · строки 147978–147981

```
147980 Возвращает !operator==( rhs )
```

<a id="sym-1973664"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::PhysicalDeviceVulkan13Features

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148064 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::PhysicalDeviceVulkan13Features(Bool32 robustImageAccess_={},Bool32 inlineUniformBlock_={},Bool32 descriptorBindingInlineUniformBlockUpdateAfterBind_={},Bool32 pipelineCreationCacheControl_={},Bool32 privateData_={},Bool32 shaderDemoteToHelperInvocation_={},Bool32 shaderTerminateInvocation_={},Bool32 subgroupSizeControl_={},Bool32 computeFullSubgroups_={},Bool32 synchronization2_={},Bool32 textureCompressionASTC_HDR_={},Bool32 shaderZeroInitializeWorkgroupMemory_={},Bool32 dynamicRendering_={},Bool32 shaderIntegerDotProduct_={},Bool32 maintenance4_={},void * pNext_=nullptr)
```

Границы Ctags · строки 148064–148097

```
148096 Пустое тело функции.
```

<a id="sym-1973665"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::PhysicalDeviceVulkan13Features

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148099 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::PhysicalDeviceVulkan13Features(PhysicalDeviceVulkan13Features const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973666"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::PhysicalDeviceVulkan13Features

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148101 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::PhysicalDeviceVulkan13Features(VkPhysicalDeviceVulkan13Features const & rhs)
```

AST · строки 148101–148104

```
148102 Инициализирует — : PhysicalDeviceVulkan13Features( *reinterpret_cast<PhysicalDeviceVulkan13Features const *>( &rhs ) )
148103 Пустое тело функции.
```

<a id="sym-1973667"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148106 · prototype

```
PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator =(PhysicalDeviceVulkan13Features const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973668"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148109 · function

```
PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator =(VkPhysicalDeviceVulkan13Features const & rhs)
```

Границы Ctags · строки 148109–148113

```
148111 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVulkan13Features const *>( &rhs )
148112 Возвращает *this
```

<a id="sym-1973669"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148116 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setPNext(void * pNext_)
```

Границы Ctags · строки 148116–148120

```
148118 Записывает в pNext значение pNext_
148119 Возвращает *this
```

<a id="sym-1973670"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148122 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setPNext(void * pNext_)
```

Границы Ctags · строки 148122–148126

```
148124 Записывает в pNext значение pNext_
148125 Возвращает std::move( *this )
```

<a id="sym-1973671"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setRobustImageAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148128 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setRobustImageAccess(Bool32 robustImageAccess_)
```

Границы Ctags · строки 148128–148132

```
148130 Записывает в robustImageAccess значение robustImageAccess_
148131 Возвращает *this
```

<a id="sym-1973672"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setRobustImageAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148134 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setRobustImageAccess(Bool32 robustImageAccess_)
```

Границы Ctags · строки 148134–148138

```
148136 Записывает в robustImageAccess значение robustImageAccess_
148137 Возвращает std::move( *this )
```

<a id="sym-1973673"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setInlineUniformBlock

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148140 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setInlineUniformBlock(Bool32 inlineUniformBlock_)
```

Границы Ctags · строки 148140–148144

```
148142 Записывает в inlineUniformBlock значение inlineUniformBlock_
148143 Возвращает *this
```

<a id="sym-1973674"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setInlineUniformBlock

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148146 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setInlineUniformBlock(Bool32 inlineUniformBlock_)
```

Границы Ctags · строки 148146–148150

```
148148 Записывает в inlineUniformBlock значение inlineUniformBlock_
148149 Возвращает std::move( *this )
```

<a id="sym-1973675"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setDescriptorBindingInlineUniformBlockUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148153 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setDescriptorBindingInlineUniformBlockUpdateAfterBind(Bool32 descriptorBindingInlineUniformBlockUpdateAfterBind_)
```

AST · строки 148153–148158

```
148156 Записывает в descriptorBindingInlineUniformBlockUpdateAfterBind значение descriptorBindingInlineUniformBlockUpdateAfterBind_
148157 Возвращает *this
```

<a id="sym-1973676"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setDescriptorBindingInlineUniformBlockUpdateAfterBind

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148161 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setDescriptorBindingInlineUniformBlockUpdateAfterBind(Bool32 descriptorBindingInlineUniformBlockUpdateAfterBind_)
```

AST · строки 148161–148166

```
148164 Записывает в descriptorBindingInlineUniformBlockUpdateAfterBind значение descriptorBindingInlineUniformBlockUpdateAfterBind_
148165 Возвращает std::move( *this )
```

<a id="sym-1973677"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setPipelineCreationCacheControl

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148168 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setPipelineCreationCacheControl(Bool32 pipelineCreationCacheControl_)
```

Границы Ctags · строки 148168–148172

```
148170 Записывает в pipelineCreationCacheControl значение pipelineCreationCacheControl_
148171 Возвращает *this
```

<a id="sym-1973678"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setPipelineCreationCacheControl

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148174 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setPipelineCreationCacheControl(Bool32 pipelineCreationCacheControl_)
```

Границы Ctags · строки 148174–148178

```
148176 Записывает в pipelineCreationCacheControl значение pipelineCreationCacheControl_
148177 Возвращает std::move( *this )
```

<a id="sym-1973679"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setPrivateData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148180 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setPrivateData(Bool32 privateData_)
```

Границы Ctags · строки 148180–148184

```
148182 Записывает в privateData значение privateData_
148183 Возвращает *this
```

<a id="sym-1973680"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setPrivateData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148186 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setPrivateData(Bool32 privateData_)
```

Границы Ctags · строки 148186–148190

```
148188 Записывает в privateData значение privateData_
148189 Возвращает std::move( *this )
```

<a id="sym-1973681"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setShaderDemoteToHelperInvocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148192 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setShaderDemoteToHelperInvocation(Bool32 shaderDemoteToHelperInvocation_)
```

Границы Ctags · строки 148192–148196

```
148194 Записывает в shaderDemoteToHelperInvocation значение shaderDemoteToHelperInvocation_
148195 Возвращает *this
```

<a id="sym-1973682"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setShaderDemoteToHelperInvocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148198 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setShaderDemoteToHelperInvocation(Bool32 shaderDemoteToHelperInvocation_)
```

Границы Ctags · строки 148198–148202

```
148200 Записывает в shaderDemoteToHelperInvocation значение shaderDemoteToHelperInvocation_
148201 Возвращает std::move( *this )
```

<a id="sym-1973683"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setShaderTerminateInvocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148204 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setShaderTerminateInvocation(Bool32 shaderTerminateInvocation_)
```

Границы Ctags · строки 148204–148208

```
148206 Записывает в shaderTerminateInvocation значение shaderTerminateInvocation_
148207 Возвращает *this
```

<a id="sym-1973684"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setShaderTerminateInvocation

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148210 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setShaderTerminateInvocation(Bool32 shaderTerminateInvocation_)
```

Границы Ctags · строки 148210–148214

```
148212 Записывает в shaderTerminateInvocation значение shaderTerminateInvocation_
148213 Возвращает std::move( *this )
```

<a id="sym-1973685"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setSubgroupSizeControl

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148216 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setSubgroupSizeControl(Bool32 subgroupSizeControl_)
```

Границы Ctags · строки 148216–148220

```
148218 Записывает в subgroupSizeControl значение subgroupSizeControl_
148219 Возвращает *this
```

<a id="sym-1973686"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setSubgroupSizeControl

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148222 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setSubgroupSizeControl(Bool32 subgroupSizeControl_)
```

Границы Ctags · строки 148222–148226

```
148224 Записывает в subgroupSizeControl значение subgroupSizeControl_
148225 Возвращает std::move( *this )
```

<a id="sym-1973687"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setComputeFullSubgroups

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148228 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setComputeFullSubgroups(Bool32 computeFullSubgroups_)
```

Границы Ctags · строки 148228–148232

```
148230 Записывает в computeFullSubgroups значение computeFullSubgroups_
148231 Возвращает *this
```

<a id="sym-1973688"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setComputeFullSubgroups

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148234 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setComputeFullSubgroups(Bool32 computeFullSubgroups_)
```

Границы Ctags · строки 148234–148238

```
148236 Записывает в computeFullSubgroups значение computeFullSubgroups_
148237 Возвращает std::move( *this )
```

<a id="sym-1973689"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setSynchronization2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148240 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setSynchronization2(Bool32 synchronization2_)
```

Границы Ctags · строки 148240–148244

```
148242 Записывает в synchronization2 значение synchronization2_
148243 Возвращает *this
```

<a id="sym-1973690"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setSynchronization2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148246 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setSynchronization2(Bool32 synchronization2_)
```

Границы Ctags · строки 148246–148250

```
148248 Записывает в synchronization2 значение synchronization2_
148249 Возвращает std::move( *this )
```

<a id="sym-1973691"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setTextureCompressionASTC_HDR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148252 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setTextureCompressionASTC_HDR(Bool32 textureCompressionASTC_HDR_)
```

Границы Ctags · строки 148252–148256

```
148254 Записывает в textureCompressionASTC_HDR значение textureCompressionASTC_HDR_
148255 Возвращает *this
```

<a id="sym-1973692"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setTextureCompressionASTC_HDR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148258 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setTextureCompressionASTC_HDR(Bool32 textureCompressionASTC_HDR_)
```

Границы Ctags · строки 148258–148262

```
148260 Записывает в textureCompressionASTC_HDR значение textureCompressionASTC_HDR_
148261 Возвращает std::move( *this )
```

<a id="sym-1973693"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setShaderZeroInitializeWorkgroupMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148264 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setShaderZeroInitializeWorkgroupMemory(Bool32 shaderZeroInitializeWorkgroupMemory_)
```

Границы Ctags · строки 148264–148269

```
148267 Записывает в shaderZeroInitializeWorkgroupMemory значение shaderZeroInitializeWorkgroupMemory_
148268 Возвращает *this
```

<a id="sym-1973694"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setShaderZeroInitializeWorkgroupMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148271 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setShaderZeroInitializeWorkgroupMemory(Bool32 shaderZeroInitializeWorkgroupMemory_)
```

Границы Ctags · строки 148271–148276

```
148274 Записывает в shaderZeroInitializeWorkgroupMemory значение shaderZeroInitializeWorkgroupMemory_
148275 Возвращает std::move( *this )
```

<a id="sym-1973695"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setDynamicRendering

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148278 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setDynamicRendering(Bool32 dynamicRendering_)
```

Границы Ctags · строки 148278–148282

```
148280 Записывает в dynamicRendering значение dynamicRendering_
148281 Возвращает *this
```

<a id="sym-1973696"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setDynamicRendering

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148284 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setDynamicRendering(Bool32 dynamicRendering_)
```

Границы Ctags · строки 148284–148288

```
148286 Записывает в dynamicRendering значение dynamicRendering_
148287 Возвращает std::move( *this )
```

<a id="sym-1973697"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setShaderIntegerDotProduct

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148290 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setShaderIntegerDotProduct(Bool32 shaderIntegerDotProduct_)
```

Границы Ctags · строки 148290–148294

```
148292 Записывает в shaderIntegerDotProduct значение shaderIntegerDotProduct_
148293 Возвращает *this
```

<a id="sym-1973698"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setShaderIntegerDotProduct

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148296 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setShaderIntegerDotProduct(Bool32 shaderIntegerDotProduct_)
```

Границы Ctags · строки 148296–148300

```
148298 Записывает в shaderIntegerDotProduct значение shaderIntegerDotProduct_
148299 Возвращает std::move( *this )
```

<a id="sym-1973699"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setMaintenance4

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148302 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setMaintenance4(Bool32 maintenance4_)
```

Границы Ctags · строки 148302–148306

```
148304 Записывает в maintenance4 значение maintenance4_
148305 Возвращает *this
```

<a id="sym-1973700"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setMaintenance4

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148308 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan13Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::setMaintenance4(Bool32 maintenance4_)
```

Границы Ctags · строки 148308–148312

```
148310 Записывает в maintenance4 значение maintenance4_
148311 Возвращает std::move( *this )
```

<a id="sym-1973701"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator VkPhysicalDeviceVulkan13Features const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148315 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator VkPhysicalDeviceVulkan13Features const&() const
```

Границы Ctags · строки 148315–148318

```
148317 Возвращает *reinterpret_cast<const VkPhysicalDeviceVulkan13Features *>( this )
```

<a id="sym-1973702"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator VkPhysicalDeviceVulkan13Features&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148320 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator VkPhysicalDeviceVulkan13Features&()
```

Границы Ctags · строки 148320–148323

```
148322 Возвращает *reinterpret_cast<VkPhysicalDeviceVulkan13Features *>( this )
```

<a id="sym-1973703"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator VkPhysicalDeviceVulkan13Features const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148325 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator VkPhysicalDeviceVulkan13Features const*() const
```

Границы Ctags · строки 148325–148328

```
148327 Возвращает reinterpret_cast<const VkPhysicalDeviceVulkan13Features *>( this )
```

<a id="sym-1973704"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator VkPhysicalDeviceVulkan13Features*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148330 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator VkPhysicalDeviceVulkan13Features*()
```

Границы Ctags · строки 148330–148333

```
148332 Возвращает reinterpret_cast<VkPhysicalDeviceVulkan13Features *>( this )
```

<a id="sym-1973705"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148353 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, robustImageAccess, inlineUniformBlock, descriptorBindingInlineUniformBlockUpdateAfterBind, pipelineCreationCacheControl, privateData, shaderDemoteToHelperInvocation, shaderTerminateInvocation, subgroupSizeControl, computeFullSubgroups, synchronization2, textureCompressionASTC_HDR, shaderZeroInitializeWorkgroupMemory, dynamicRendering, shaderIntegerDotProduct, maintenance4 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148353–148372

```
148355 Возвращает std::tie( sType, pNext, robustImageAccess, inlineUniformBlock, descriptorBindingInlineUniformBlockUpdateAfterBind, pipelineCreationCacheControl, privateData, shaderDemoteToHelperInvocation, shaderTerminateInvocation, subgroupSizeControl, computeFullSubgroups, synchronization2, textureCompressionASTC_HDR, shaderZeroInitializeWorkgroupMemory, dynamicRendering, shaderIntegerDotProduct, maintenance4 )
```

<a id="sym-1973706"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148376 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator <=>(PhysicalDeviceVulkan13Features const &) const
```

Явное объявление · строки 148376–148376

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973707"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148378 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator ==(PhysicalDeviceVulkan13Features const & rhs) const
```

AST · строки 148378–148393

```
148380 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
148381   Возвращает this->reflect() == rhs.reflect()
148382   Ветка препроцессора — # else
148383     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( robustImageAccess == rhs.robustImageAccess ) && ( inlineUniformBlock == rhs.inlineUniformBlock ) && ( descriptorBindingInlineUniformBlockUpdateAfterBind == rhs.descriptorBindingInlineUniformBlockUpdateAfterBind ) && ( pipelineCreationCacheControl == rhs.pipelineCreationCacheControl ) && ( privateData == rhs.privateData ) && ( shaderDemoteToHelperInvocation == rhs.shaderDemoteToHelperInvocation ) && ( shaderTerminateInvocation == rhs.shaderTerminateInvocation ) && ( subgroupSizeControl == rhs.subgroupSizeControl ) && ( computeFullSubgroups == rhs.computeFullSubgroups ) && ( synchronization2 == rhs.synchronization2 ) && ( textureCompressionASTC_HDR == rhs.textureCompressionASTC_HDR ) && ( shaderZeroInitializeWorkgroupMemory == rhs.shaderZeroInitializeWorkgroupMemory ) && ( dynamicRendering == rhs.dynamicRendering ) && ( shaderIntegerDotProduct == rhs.shaderIntegerDotProduct ) && ( maintenance4 == rhs.maintenance4 )
```

<a id="sym-1973708"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148395 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features::operator !=(PhysicalDeviceVulkan13Features const & rhs) const
```

AST · строки 148395–148398

```
148397 Возвращает !operator==( rhs )
```

<a id="sym-1973709"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::PhysicalDeviceVulkan13Properties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148445 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::PhysicalDeviceVulkan13Properties(uint32_t minSubgroupSize_={},uint32_t maxSubgroupSize_={},uint32_t maxComputeWorkgroupSubgroups_={},ShaderStageFlags requiredSubgroupSizeStages_={},uint32_t maxInlineUniformBlockSize_={},uint32_t maxPerStageDescriptorInlineUniformBlocks_={},uint32_t maxPerStageDescriptorUpdateAfterBindInlineUniformBlocks_={},uint32_t maxDescriptorSetInlineUniformBlocks_={},uint32_t maxDescriptorSetUpdateAfterBindInlineUniformBlocks_={},uint32_t maxInlineUniformTotalSize_={},Bool32 integerDotProduct8BitUnsignedAccelerated_={},Bool32 integerDotProduct8BitSignedAccelerated_={},Bool32 integerDotProduct8BitMixedSignednessAccelerated_={},Bool32 integerDotProduct4x8BitPackedUnsignedAccelerated_={},Bool32 integerDotProduct4x8BitPackedSignedAccelerated_={},Bool32 integerDotProduct4x8BitPackedMixedSignednessAccelerated_={},Bool32 integerDotProduct16BitUnsignedAccelerated_={},Bool32 integerDotProduct16BitSignedAccelerated_={},Bool32 integerDotProduct16BitMixedSignednessAccelerated_={},Bool32 integerDotProduct32BitUnsignedAccelerated_={},Bool32 integerDotProduct32BitSignedAccelerated_={},Bool32 integerDotProduct32BitMixedSignednessAccelerated_={},Bool32 integerDotProduct64BitUnsignedAccelerated_={},Bool32 integerDotProduct64BitSignedAccelerated_={},Bool32 integerDotProduct64BitMixedSignednessAccelerated_={},Bool32 integerDotProductAccumulatingSaturating8BitUnsignedAccelerated_={},Bool32 integerDotProductAccumulatingSaturating8BitSignedAccelerated_={},Bool32 integerDotProductAccumulatingSaturating8BitMixedSignednessAccelerated_={},Bool32 integerDotProductAccumulatingSaturating4x8BitPackedUnsignedAccelerated_={},Bool32 integerDotProductAccumulatingSaturating4x8BitPackedSignedAccelerated_={},Bool32 integerDotProductAccumulatingSaturating4x8BitPackedMixedSignednessAccelerated_={},Bool32 integerDotProductAccumulatingSaturating16BitUnsignedAccelerated_={},Bool32 integerDotProductAccumulatingSaturating16BitSignedAccelerated_={},Bool32 integerDotProductAccumulatingSaturating16BitMixedSignednessAccelerated_={},Bool32 integerDotProductAccumulatingSaturating32BitUnsignedAccelerated_={},Bool32 integerDotProductAccumulatingSaturating32BitSignedAccelerated_={},Bool32 integerDotProductAccumulatingSaturating32BitMixedSignednessAccelerated_={},Bool32 integerDotProductAccumulatingSaturating64BitUnsignedAccelerated_={},Bool32 integerDotProductAccumulatingSaturating64BitSignedAccelerated_={},Bool32 integerDotProductAccumulatingSaturating64BitMixedSignednessAccelerated_={},DeviceSize storageTexelBufferOffsetAlignmentBytes_={},Bool32 storageTexelBufferOffsetSingleTexelAlignment_={},DeviceSize uniformTexelBufferOffsetAlignmentBytes_={},Bool32 uniformTexelBufferOffsetSingleTexelAlignment_={},DeviceSize maxBufferSize_={},void * pNext_=nullptr)
```

Границы Ctags · строки 148445–148538

```
148537 Пустое тело функции.
```

<a id="sym-1973710"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::PhysicalDeviceVulkan13Properties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148540 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::PhysicalDeviceVulkan13Properties(PhysicalDeviceVulkan13Properties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973711"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::PhysicalDeviceVulkan13Properties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148542 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::PhysicalDeviceVulkan13Properties(VkPhysicalDeviceVulkan13Properties const & rhs)
```

AST · строки 148542–148545

```
148543 Инициализирует — : PhysicalDeviceVulkan13Properties( *reinterpret_cast<PhysicalDeviceVulkan13Properties const *>( &rhs ) )
148544 Пустое тело функции.
```

<a id="sym-1973712"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148547 · prototype

```
PhysicalDeviceVulkan13Properties & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator =(PhysicalDeviceVulkan13Properties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973713"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148550 · function

```
PhysicalDeviceVulkan13Properties & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator =(VkPhysicalDeviceVulkan13Properties const & rhs)
```

Границы Ctags · строки 148550–148554

```
148552 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVulkan13Properties const *>( &rhs )
148553 Возвращает *this
```

<a id="sym-1973714"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator VkPhysicalDeviceVulkan13Properties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148556 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator VkPhysicalDeviceVulkan13Properties const&() const
```

Границы Ctags · строки 148556–148559

```
148558 Возвращает *reinterpret_cast<const VkPhysicalDeviceVulkan13Properties *>( this )
```

<a id="sym-1973715"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator VkPhysicalDeviceVulkan13Properties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148561 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator VkPhysicalDeviceVulkan13Properties&()
```

Границы Ctags · строки 148561–148564

```
148563 Возвращает *reinterpret_cast<VkPhysicalDeviceVulkan13Properties *>( this )
```

<a id="sym-1973716"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator VkPhysicalDeviceVulkan13Properties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148566 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator VkPhysicalDeviceVulkan13Properties const*() const
```

Границы Ctags · строки 148566–148569

```
148568 Возвращает reinterpret_cast<const VkPhysicalDeviceVulkan13Properties *>( this )
```

<a id="sym-1973717"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator VkPhysicalDeviceVulkan13Properties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148571 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator VkPhysicalDeviceVulkan13Properties*()
```

Границы Ctags · строки 148571–148574

```
148573 Возвращает reinterpret_cast<VkPhysicalDeviceVulkan13Properties *>( this )
```

<a id="sym-1973718"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148624 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, minSubgroupSize, maxSubgroupSize, maxComputeWorkgroupSubgroups, requiredSubgroupSizeStages, maxInlineUniformBlockSize, maxPerStageDescriptorInlineUniformBlocks, maxPerStageDescriptorUpdateAfterBindInlineUniformBlocks, maxDescriptorSetInlineUniformBlocks, maxDescriptorSetUpdateAfterBindInlineUniformBlocks, maxInlineUniformTotalSize, integerDotProduct8BitUnsignedAccelerated, integerDotProduct8BitSignedAccelerated, integerDotProduct8BitMixedSignednessAccelerated, integerDotProduct4x8BitPackedUnsignedAccelerated, integerDotProduct4x8BitPackedSignedAccelerated, integerDotProduct4x8BitPackedMixedSignednessAccelerated, integerDotProduct16BitUnsignedAccelerated, integerDotProduct16BitSignedAccelerated, integerDotProduct16BitMixedSignednessAccelerated, integerDotProduct32BitUnsignedAccelerated, integerDotProduct32BitSignedAccelerated, integerDotProduct32BitMixedSignednessAccelerated, integerDotProduct64BitUnsignedAccelerated, integerDotProduct64BitSignedAccelerated, integerDotProduct64BitMixedSignednessAccelerated, integerDotProductAccumulatingSaturating8BitUnsignedAccelerated, integerDotProductAccumulatingSaturating8BitSignedAccelerated, integerDotProductAccumulatingSaturating8BitMixedSignednessAccelerated, integerDotProductAccumulatingSaturating4x8BitPackedUnsignedAccelerated, integerDotProductAccumulatingSaturating4x8BitPackedSignedAccelerated, integerDotProductAccumulatingSaturating4x8BitPackedMixedSignednessAccelerated, integerDotProductAccumulatingSaturating16BitUnsignedAccelerated, integerDotProductAccumulatingSaturating16BitSignedAccelerated, integerDotProductAccumulatingSaturating16BitMixedSignednessAccelerated, integerDotProductAccumulatingSaturating32BitUnsignedAccelerated, integerDotProductAccumulatingSaturating32BitSignedAccelerated, integerDotProductAccumulatingSaturating32BitMixedSignednessAccelerated, integerDotProductAccumulatingSaturating64BitUnsignedAccelerated, integerDotProductAccumulatingSaturating64BitSignedAccelerated, integerDotProductAccumulatingSaturating64BitMixedSignednessAccelerated, storageTexelBufferOffsetAlignmentBytes, storageTexelBufferOffsetSingleTexelAlignment, uniformTexelBufferOffsetAlignmentBytes, uniformTexelBufferOffsetSingleTexelAlignment, maxBufferSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148624–148673

```
148626 Возвращает std::tie( sType, pNext, minSubgroupSize, maxSubgroupSize, maxComputeWorkgroupSubgroups, requiredSubgroupSizeStages, maxInlineUniformBlockSize, maxPerStageDescriptorInlineUniformBlocks, maxPerStageDescriptorUpdateAfterBindInlineUniformBlocks, maxDescriptorSetInlineUniformBlocks, maxDescriptorSetUpdateAfterBindInlineUniformBlocks, maxInlineUniformTotalSize, integerDotProduct8BitUnsignedAccelerated, integerDotProduct8BitSignedAccelerated, integerDotProduct8BitMixedSignednessAccelerated, integerDotProduct4x8BitPackedUnsignedAccelerated, integerDotProduct4x8BitPackedSignedAccelerated, integerDotProduct4x8BitPackedMixedSignednessAccelerated, integerDotProduct16BitUnsignedAccelerated, integerDotProduct16BitSignedAccelerated, integerDotProduct16BitMixedSignednessAccelerated, integerDotProduct32BitUnsignedAccelerated, integerDotProduct32BitSignedAccelerated, integerDotProduct32BitMixedSignednessAccelerated, integerDotProduct64BitUnsignedAccelerated, integerDotProduct64BitSignedAccelerated, integerDotProduct64BitMixedSignednessAccelerated, integerDotProductAccumulatingSaturating8BitUnsignedAccelerated, integerDotProductAccumulatingSaturating8BitSignedAccelerated, integerDotProductAccumulatingSaturating8BitMixedSignednessAccelerated, integerDotProductAccumulatingSaturating4x8BitPackedUnsignedAccelerated, integerDotProductAccumulatingSaturating4x8BitPackedSignedAccelerated, integerDotProductAccumulatingSaturating4x8BitPackedMixedSignednessAccelerated, integerDotProductAccumulatingSaturating16BitUnsignedAccelerated, integerDotProductAccumulatingSaturating16BitSignedAccelerated, integerDotProductAccumulatingSaturating16BitMixedSignednessAccelerated, integerDotProductAccumulatingSaturating32BitUnsignedAccelerated, integerDotProductAccumulatingSaturating32BitSignedAccelerated, integerDotProductAccumulatingSaturating32BitMixedSignednessAccelerated, integerDotProductAccumulatingSaturating64BitUnsignedAccelerated, integerDotProductAccumulatingSaturating64BitSignedAccelerated, integerDotProductAccumulatingSaturating64BitMixedSignednessAccelerated, storageTexelBufferOffsetAlignmentBytes, storageTexelBufferOffsetSingleTexelAlignment, uniformTexelBufferOffsetAlignmentBytes, uniformTexelBufferOffsetSingleTexelAlignment, maxBufferSize )
```

<a id="sym-1973719"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148677 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator <=>(PhysicalDeviceVulkan13Properties const &) const
```

Явное объявление · строки 148677–148677

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973720"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148679 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator ==(PhysicalDeviceVulkan13Properties const & rhs) const
```

AST · строки 148679–148734

```
148681 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
148682   Возвращает this->reflect() == rhs.reflect()
148683   Ветка препроцессора — # else
148684     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( minSubgroupSize == rhs.minSubgroupSize ) && ( maxSubgroupSize == rhs.maxSubgroupSize ) && ( maxComputeWorkgroupSubgroups == rhs.maxComputeWorkgroupSubgroups ) && ( requiredSubgroupSizeStages == rhs.requiredSubgroupSizeStages ) && ( maxInlineUniformBlockSize == rhs.maxInlineUniformBlockSize ) && ( maxPerStageDescriptorInlineUniformBlocks == rhs.maxPerStageDescriptorInlineUniformBlocks ) && ( maxPerStageDescriptorUpdateAfterBindInlineUniformBlocks == rhs.maxPerStageDescriptorUpdateAfterBindInlineUniformBlocks ) && ( maxDescriptorSetInlineUniformBlocks == rhs.maxDescriptorSetInlineUniformBlocks ) && ( maxDescriptorSetUpdateAfterBindInlineUniformBlocks == rhs.maxDescriptorSetUpdateAfterBindInlineUniformBlocks ) && ( maxInlineUniformTotalSize == rhs.maxInlineUniformTotalSize ) && ( integerDotProduct8BitUnsignedAccelerated == rhs.integerDotProduct8BitUnsignedAccelerated ) && ( integerDotProduct8BitSignedAccelerated == rhs.integerDotProduct8BitSignedAccelerated ) && ( integerDotProduct8BitMixedSignednessAccelerated == rhs.integerDotProduct8BitMixedSignednessAccelerated ) && ( integerDotProduct4x8BitPackedUnsignedAccelerated == rhs.integerDotProduct4x8BitPackedUnsignedAccelerated ) && ( integerDotProduct4x8BitPackedSignedAccelerated == rhs.integerDotProduct4x8BitPackedSignedAccelerated ) && ( integerDotProduct4x8BitPackedMixedSignednessAccelerated == rhs.integerDotProduct4x8BitPackedMixedSignednessAccelerated ) && ( integerDotProduct16BitUnsignedAccelerated == rhs.integerDotProduct16BitUnsignedAccelerated ) && ( integerDotProduct16BitSignedAccelerated == rhs.integerDotProduct16BitSignedAccelerated ) && ( integerDotProduct16BitMixedSignednessAccelerated == rhs.integerDotProduct16BitMixedSignednessAccelerated ) && ( integerDotProduct32BitUnsignedAccelerated == rhs.integerDotProduct32BitUnsignedAccelerated ) && ( integerDotProduct32BitSignedAccelerated == rhs.integerDotProduct32BitSignedAccelerated ) && ( integerDotProduct32BitMixedSignednessAccelerated == rhs.integerDotProduct32BitMixedSignednessAccelerated ) && ( integerDotProduct64BitUnsignedAccelerated == rhs.integerDotProduct64BitUnsignedAccelerated ) && ( integerDotProduct64BitSignedAccelerated == rhs.integerDotProduct64BitSignedAccelerated ) && ( integerDotProduct64BitMixedSignednessAccelerated == rhs.integerDotProduct64BitMixedSignednessAccelerated ) && ( integerDotProductAccumulatingSaturating8BitUnsignedAccelerated == rhs.integerDotProductAccumulatingSaturating8BitUnsignedAccelerated ) && ( integerDotProductAccumulatingSaturating8BitSignedAccelerated == rhs.integerDotProductAccumulatingSaturating8BitSignedAccelerated ) && ( integerDotProductAccumulatingSaturating8BitMixedSignednessAccelerated == rhs.integerDotProductAccumulatingSaturating8BitMixedSignednessAccelerated ) && ( integerDotProductAccumulatingSaturating4x8BitPackedUnsignedAccelerated == rhs.integerDotProductAccumulatingSaturating4x8BitPackedUnsignedAccelerated ) && ( integerDotProductAccumulatingSaturating4x8BitPackedSignedAccelerated == rhs.integerDotProductAccumulatingSaturating4x8BitPackedSignedAccelerated ) && ( integerDotProductAccumulatingSaturating4x8BitPackedMixedSignednessAccelerated == rhs.integerDotProductAccumulatingSaturating4x8BitPackedMixedSignednessAccelerated ) && ( integerDotProductAccumulatingSaturating16BitUnsignedAccelerated == rhs.integerDotProductAccumulatingSaturating16BitUnsignedAccelerated ) && ( integerDotProductAccumulatingSaturating16BitSignedAccelerated == rhs.integerDotProductAccumulatingSaturating16BitSignedAccelerated ) && ( integerDotProductAccumulatingSaturating16BitMixedSignednessAccelerated == rhs.integerDotProductAccumulatingSaturating16BitMixedSignednessAccelerated ) && ( integerDotProductAccumulatingSaturating32BitUnsignedAccelerated == rhs.integerDotProductAccumulatingSaturating32BitUnsignedAccelerated ) && ( integerDotProductAccumulatingSaturating32BitSignedAccelerated == rhs.integerDotProductAccumulatingSaturating32BitSignedAccelerated ) && ( integerDotProductAccumulatingSaturating32BitMixedSignednessAccelerated == rhs.integerDotProductAccumulatingSaturating32BitMixedSignednessAccelerated ) && ( integerDotProductAccumulatingSaturating64BitUnsignedAccelerated == rhs.integerDotProductAccumulatingSaturating64BitUnsignedAccelerated ) && ( integerDotProductAccumulatingSaturating64BitSignedAccelerated == rhs.integerDotProductAccumulatingSaturating64BitSignedAccelerated ) && ( integerDotProductAccumulatingSaturating64BitMixedSignednessAccelerated == rhs.integerDotProductAccumulatingSaturating64BitMixedSignednessAccelerated ) && ( storageTexelBufferOffsetAlignmentBytes == rhs.storageTexelBufferOffsetAlignmentBytes ) && ( storageTexelBufferOffsetSingleTexelAlignment == rhs.storageTexelBufferOffsetSingleTexelAlignment ) && ( uniformTexelBufferOffsetAlignmentBytes == rhs.uniformTexelBufferOffsetAlignmentBytes ) && ( uniformTexelBufferOffsetSingleTexelAlignment == rhs.uniformTexelBufferOffsetSingleTexelAlignment ) && ( maxBufferSize == rhs.maxBufferSize )
```

<a id="sym-1973721"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148736 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties::operator !=(PhysicalDeviceVulkan13Properties const & rhs) const
```

AST · строки 148736–148739

```
148738 Возвращает !operator==( rhs )
```

<a id="sym-1973722"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::PhysicalDeviceVulkan14Features

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148816 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::PhysicalDeviceVulkan14Features(Bool32 globalPriorityQuery_={},Bool32 shaderSubgroupRotate_={},Bool32 shaderSubgroupRotateClustered_={},Bool32 shaderFloatControls2_={},Bool32 shaderExpectAssume_={},Bool32 rectangularLines_={},Bool32 bresenhamLines_={},Bool32 smoothLines_={},Bool32 stippledRectangularLines_={},Bool32 stippledBresenhamLines_={},Bool32 stippledSmoothLines_={},Bool32 vertexAttributeInstanceRateDivisor_={},Bool32 vertexAttributeInstanceRateZeroDivisor_={},Bool32 indexTypeUint8_={},Bool32 dynamicRenderingLocalRead_={},Bool32 maintenance5_={},Bool32 maintenance6_={},Bool32 pipelineProtectedAccess_={},Bool32 pipelineRobustness_={},Bool32 hostImageCopy_={},Bool32 pushDescriptor_={},void * pNext_=nullptr)
```

Границы Ctags · строки 148816–148861

```
148860 Пустое тело функции.
```

<a id="sym-1973723"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::PhysicalDeviceVulkan14Features

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148863 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::PhysicalDeviceVulkan14Features(PhysicalDeviceVulkan14Features const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973724"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::PhysicalDeviceVulkan14Features

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148865 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::PhysicalDeviceVulkan14Features(VkPhysicalDeviceVulkan14Features const & rhs)
```

AST · строки 148865–148868

```
148866 Инициализирует — : PhysicalDeviceVulkan14Features( *reinterpret_cast<PhysicalDeviceVulkan14Features const *>( &rhs ) )
148867 Пустое тело функции.
```

<a id="sym-1973725"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148870 · prototype

```
PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator =(PhysicalDeviceVulkan14Features const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973726"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148873 · function

```
PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator =(VkPhysicalDeviceVulkan14Features const & rhs)
```

Границы Ctags · строки 148873–148877

```
148875 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVulkan14Features const *>( &rhs )
148876 Возвращает *this
```

<a id="sym-1973727"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148880 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setPNext(void * pNext_)
```

Границы Ctags · строки 148880–148884

```
148882 Записывает в pNext значение pNext_
148883 Возвращает *this
```

<a id="sym-1973728"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148886 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setPNext(void * pNext_)
```

Границы Ctags · строки 148886–148890

```
148888 Записывает в pNext значение pNext_
148889 Возвращает std::move( *this )
```

<a id="sym-1973729"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setGlobalPriorityQuery

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148892 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setGlobalPriorityQuery(Bool32 globalPriorityQuery_)
```

Границы Ctags · строки 148892–148896

```
148894 Записывает в globalPriorityQuery значение globalPriorityQuery_
148895 Возвращает *this
```

<a id="sym-1973730"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setGlobalPriorityQuery

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148898 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setGlobalPriorityQuery(Bool32 globalPriorityQuery_)
```

Границы Ctags · строки 148898–148902

```
148900 Записывает в globalPriorityQuery значение globalPriorityQuery_
148901 Возвращает std::move( *this )
```

<a id="sym-1973731"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setShaderSubgroupRotate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148904 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setShaderSubgroupRotate(Bool32 shaderSubgroupRotate_)
```

Границы Ctags · строки 148904–148908

```
148906 Записывает в shaderSubgroupRotate значение shaderSubgroupRotate_
148907 Возвращает *this
```

<a id="sym-1973732"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setShaderSubgroupRotate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148910 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setShaderSubgroupRotate(Bool32 shaderSubgroupRotate_)
```

Границы Ctags · строки 148910–148914

```
148912 Записывает в shaderSubgroupRotate значение shaderSubgroupRotate_
148913 Возвращает std::move( *this )
```

<a id="sym-1973733"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setShaderSubgroupRotateClustered

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148916 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setShaderSubgroupRotateClustered(Bool32 shaderSubgroupRotateClustered_)
```

Границы Ctags · строки 148916–148920

```
148918 Записывает в shaderSubgroupRotateClustered значение shaderSubgroupRotateClustered_
148919 Возвращает *this
```

<a id="sym-1973734"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setShaderSubgroupRotateClustered

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148922 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setShaderSubgroupRotateClustered(Bool32 shaderSubgroupRotateClustered_)
```

Границы Ctags · строки 148922–148926

```
148924 Записывает в shaderSubgroupRotateClustered значение shaderSubgroupRotateClustered_
148925 Возвращает std::move( *this )
```

<a id="sym-1973735"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setShaderFloatControls2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148928 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setShaderFloatControls2(Bool32 shaderFloatControls2_)
```

Границы Ctags · строки 148928–148932

```
148930 Записывает в shaderFloatControls2 значение shaderFloatControls2_
148931 Возвращает *this
```

<a id="sym-1973736"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setShaderFloatControls2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148934 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setShaderFloatControls2(Bool32 shaderFloatControls2_)
```

Границы Ctags · строки 148934–148938

```
148936 Записывает в shaderFloatControls2 значение shaderFloatControls2_
148937 Возвращает std::move( *this )
```

<a id="sym-1973737"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setShaderExpectAssume

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148940 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setShaderExpectAssume(Bool32 shaderExpectAssume_)
```

Границы Ctags · строки 148940–148944

```
148942 Записывает в shaderExpectAssume значение shaderExpectAssume_
148943 Возвращает *this
```

<a id="sym-1973738"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setShaderExpectAssume

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148946 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setShaderExpectAssume(Bool32 shaderExpectAssume_)
```

Границы Ctags · строки 148946–148950

```
148948 Записывает в shaderExpectAssume значение shaderExpectAssume_
148949 Возвращает std::move( *this )
```

<a id="sym-1973739"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setRectangularLines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148952 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setRectangularLines(Bool32 rectangularLines_)
```

Границы Ctags · строки 148952–148956

```
148954 Записывает в rectangularLines значение rectangularLines_
148955 Возвращает *this
```

<a id="sym-1973740"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setRectangularLines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148958 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setRectangularLines(Bool32 rectangularLines_)
```

Границы Ctags · строки 148958–148962

```
148960 Записывает в rectangularLines значение rectangularLines_
148961 Возвращает std::move( *this )
```

<a id="sym-1973741"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setBresenhamLines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148964 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setBresenhamLines(Bool32 bresenhamLines_)
```

Границы Ctags · строки 148964–148968

```
148966 Записывает в bresenhamLines значение bresenhamLines_
148967 Возвращает *this
```

<a id="sym-1973742"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setBresenhamLines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148970 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setBresenhamLines(Bool32 bresenhamLines_)
```

Границы Ctags · строки 148970–148974

```
148972 Записывает в bresenhamLines значение bresenhamLines_
148973 Возвращает std::move( *this )
```

<a id="sym-1973743"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setSmoothLines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148976 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setSmoothLines(Bool32 smoothLines_)
```

Границы Ctags · строки 148976–148980

```
148978 Записывает в smoothLines значение smoothLines_
148979 Возвращает *this
```

<a id="sym-1973744"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setSmoothLines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148982 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setSmoothLines(Bool32 smoothLines_)
```

Границы Ctags · строки 148982–148986

```
148984 Записывает в smoothLines значение smoothLines_
148985 Возвращает std::move( *this )
```

<a id="sym-1973745"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setStippledRectangularLines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148988 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setStippledRectangularLines(Bool32 stippledRectangularLines_)
```

Границы Ctags · строки 148988–148992

```
148990 Записывает в stippledRectangularLines значение stippledRectangularLines_
148991 Возвращает *this
```

<a id="sym-1973746"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setStippledRectangularLines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 148994 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setStippledRectangularLines(Bool32 stippledRectangularLines_)
```

Границы Ctags · строки 148994–148998

```
148996 Записывает в stippledRectangularLines значение stippledRectangularLines_
148997 Возвращает std::move( *this )
```

<a id="sym-1973747"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setStippledBresenhamLines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149000 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setStippledBresenhamLines(Bool32 stippledBresenhamLines_)
```

Границы Ctags · строки 149000–149004

```
149002 Записывает в stippledBresenhamLines значение stippledBresenhamLines_
149003 Возвращает *this
```

<a id="sym-1973748"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setStippledBresenhamLines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149006 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setStippledBresenhamLines(Bool32 stippledBresenhamLines_)
```

Границы Ctags · строки 149006–149010

```
149008 Записывает в stippledBresenhamLines значение stippledBresenhamLines_
149009 Возвращает std::move( *this )
```

<a id="sym-1973749"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setStippledSmoothLines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149012 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setStippledSmoothLines(Bool32 stippledSmoothLines_)
```

Границы Ctags · строки 149012–149016

```
149014 Записывает в stippledSmoothLines значение stippledSmoothLines_
149015 Возвращает *this
```

<a id="sym-1973750"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setStippledSmoothLines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149018 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setStippledSmoothLines(Bool32 stippledSmoothLines_)
```

Границы Ctags · строки 149018–149022

```
149020 Записывает в stippledSmoothLines значение stippledSmoothLines_
149021 Возвращает std::move( *this )
```

<a id="sym-1973751"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setVertexAttributeInstanceRateDivisor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149024 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setVertexAttributeInstanceRateDivisor(Bool32 vertexAttributeInstanceRateDivisor_)
```

Границы Ctags · строки 149024–149029

```
149027 Записывает в vertexAttributeInstanceRateDivisor значение vertexAttributeInstanceRateDivisor_
149028 Возвращает *this
```

<a id="sym-1973752"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setVertexAttributeInstanceRateDivisor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149031 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setVertexAttributeInstanceRateDivisor(Bool32 vertexAttributeInstanceRateDivisor_)
```

Границы Ctags · строки 149031–149036

```
149034 Записывает в vertexAttributeInstanceRateDivisor значение vertexAttributeInstanceRateDivisor_
149035 Возвращает std::move( *this )
```

<a id="sym-1973753"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setVertexAttributeInstanceRateZeroDivisor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149038 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setVertexAttributeInstanceRateZeroDivisor(Bool32 vertexAttributeInstanceRateZeroDivisor_)
```

Границы Ctags · строки 149038–149043

```
149041 Записывает в vertexAttributeInstanceRateZeroDivisor значение vertexAttributeInstanceRateZeroDivisor_
149042 Возвращает *this
```

<a id="sym-1973754"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setVertexAttributeInstanceRateZeroDivisor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149045 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setVertexAttributeInstanceRateZeroDivisor(Bool32 vertexAttributeInstanceRateZeroDivisor_)
```

Границы Ctags · строки 149045–149050

```
149048 Записывает в vertexAttributeInstanceRateZeroDivisor значение vertexAttributeInstanceRateZeroDivisor_
149049 Возвращает std::move( *this )
```

<a id="sym-1973755"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setIndexTypeUint8

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149052 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setIndexTypeUint8(Bool32 indexTypeUint8_)
```

Границы Ctags · строки 149052–149056

```
149054 Записывает в indexTypeUint8 значение indexTypeUint8_
149055 Возвращает *this
```

<a id="sym-1973756"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setIndexTypeUint8

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149058 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setIndexTypeUint8(Bool32 indexTypeUint8_)
```

Границы Ctags · строки 149058–149062

```
149060 Записывает в indexTypeUint8 значение indexTypeUint8_
149061 Возвращает std::move( *this )
```

<a id="sym-1973757"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setDynamicRenderingLocalRead

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149064 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setDynamicRenderingLocalRead(Bool32 dynamicRenderingLocalRead_)
```

Границы Ctags · строки 149064–149068

```
149066 Записывает в dynamicRenderingLocalRead значение dynamicRenderingLocalRead_
149067 Возвращает *this
```

<a id="sym-1973758"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setDynamicRenderingLocalRead

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149070 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setDynamicRenderingLocalRead(Bool32 dynamicRenderingLocalRead_)
```

Границы Ctags · строки 149070–149074

```
149072 Записывает в dynamicRenderingLocalRead значение dynamicRenderingLocalRead_
149073 Возвращает std::move( *this )
```

<a id="sym-1973759"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setMaintenance5

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149076 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setMaintenance5(Bool32 maintenance5_)
```

Границы Ctags · строки 149076–149080

```
149078 Записывает в maintenance5 значение maintenance5_
149079 Возвращает *this
```

<a id="sym-1973760"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setMaintenance5

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149082 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setMaintenance5(Bool32 maintenance5_)
```

Границы Ctags · строки 149082–149086

```
149084 Записывает в maintenance5 значение maintenance5_
149085 Возвращает std::move( *this )
```

<a id="sym-1973761"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setMaintenance6

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149088 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setMaintenance6(Bool32 maintenance6_)
```

Границы Ctags · строки 149088–149092

```
149090 Записывает в maintenance6 значение maintenance6_
149091 Возвращает *this
```

<a id="sym-1973762"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setMaintenance6

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149094 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setMaintenance6(Bool32 maintenance6_)
```

Границы Ctags · строки 149094–149098

```
149096 Записывает в maintenance6 значение maintenance6_
149097 Возвращает std::move( *this )
```

<a id="sym-1973763"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setPipelineProtectedAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149100 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setPipelineProtectedAccess(Bool32 pipelineProtectedAccess_)
```

Границы Ctags · строки 149100–149104

```
149102 Записывает в pipelineProtectedAccess значение pipelineProtectedAccess_
149103 Возвращает *this
```

<a id="sym-1973764"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setPipelineProtectedAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149106 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setPipelineProtectedAccess(Bool32 pipelineProtectedAccess_)
```

Границы Ctags · строки 149106–149110

```
149108 Записывает в pipelineProtectedAccess значение pipelineProtectedAccess_
149109 Возвращает std::move( *this )
```

<a id="sym-1973765"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setPipelineRobustness

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149112 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setPipelineRobustness(Bool32 pipelineRobustness_)
```

Границы Ctags · строки 149112–149116

```
149114 Записывает в pipelineRobustness значение pipelineRobustness_
149115 Возвращает *this
```

<a id="sym-1973766"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setPipelineRobustness

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149118 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setPipelineRobustness(Bool32 pipelineRobustness_)
```

Границы Ctags · строки 149118–149122

```
149120 Записывает в pipelineRobustness значение pipelineRobustness_
149121 Возвращает std::move( *this )
```

<a id="sym-1973767"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setHostImageCopy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149124 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setHostImageCopy(Bool32 hostImageCopy_)
```

Границы Ctags · строки 149124–149128

```
149126 Записывает в hostImageCopy значение hostImageCopy_
149127 Возвращает *this
```

<a id="sym-1973768"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setHostImageCopy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149130 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setHostImageCopy(Bool32 hostImageCopy_)
```

Границы Ctags · строки 149130–149134

```
149132 Записывает в hostImageCopy значение hostImageCopy_
149133 Возвращает std::move( *this )
```

<a id="sym-1973769"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setPushDescriptor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149136 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setPushDescriptor(Bool32 pushDescriptor_)
```

Границы Ctags · строки 149136–149140

```
149138 Записывает в pushDescriptor значение pushDescriptor_
149139 Возвращает *this
```

<a id="sym-1973770"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setPushDescriptor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149142 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkan14Features && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::setPushDescriptor(Bool32 pushDescriptor_)
```

Границы Ctags · строки 149142–149146

```
149144 Записывает в pushDescriptor значение pushDescriptor_
149145 Возвращает std::move( *this )
```

<a id="sym-1973771"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator VkPhysicalDeviceVulkan14Features const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149149 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator VkPhysicalDeviceVulkan14Features const&() const
```

Границы Ctags · строки 149149–149152

```
149151 Возвращает *reinterpret_cast<const VkPhysicalDeviceVulkan14Features *>( this )
```

<a id="sym-1973772"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator VkPhysicalDeviceVulkan14Features&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149154 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator VkPhysicalDeviceVulkan14Features&()
```

Границы Ctags · строки 149154–149157

```
149156 Возвращает *reinterpret_cast<VkPhysicalDeviceVulkan14Features *>( this )
```

<a id="sym-1973773"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator VkPhysicalDeviceVulkan14Features const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149159 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator VkPhysicalDeviceVulkan14Features const*() const
```

Границы Ctags · строки 149159–149162

```
149161 Возвращает reinterpret_cast<const VkPhysicalDeviceVulkan14Features *>( this )
```

<a id="sym-1973774"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator VkPhysicalDeviceVulkan14Features*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149164 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator VkPhysicalDeviceVulkan14Features*()
```

Границы Ctags · строки 149164–149167

```
149166 Возвращает reinterpret_cast<VkPhysicalDeviceVulkan14Features *>( this )
```

<a id="sym-1973775"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149193 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, globalPriorityQuery, shaderSubgroupRotate, shaderSubgroupRotateClustered, shaderFloatControls2, shaderExpectAssume, rectangularLines, bresenhamLines, smoothLines, stippledRectangularLines, stippledBresenhamLines, stippledSmoothLines, vertexAttributeInstanceRateDivisor, vertexAttributeInstanceRateZeroDivisor, indexTypeUint8, dynamicRenderingLocalRead, maintenance5, maintenance6, pipelineProtectedAccess, pipelineRobustness, hostImageCopy, pushDescriptor . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149193–149218

```
149195 Возвращает std::tie( sType, pNext, globalPriorityQuery, shaderSubgroupRotate, shaderSubgroupRotateClustered, shaderFloatControls2, shaderExpectAssume, rectangularLines, bresenhamLines, smoothLines, stippledRectangularLines, stippledBresenhamLines, stippledSmoothLines, vertexAttributeInstanceRateDivisor, vertexAttributeInstanceRateZeroDivisor, indexTypeUint8, dynamicRenderingLocalRead, maintenance5, maintenance6, pipelineProtectedAccess, pipelineRobustness, hostImageCopy, pushDescriptor )
```

<a id="sym-1973776"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149222 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator <=>(PhysicalDeviceVulkan14Features const &) const
```

Явное объявление · строки 149222–149222

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973777"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149224 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator ==(PhysicalDeviceVulkan14Features const & rhs) const
```

AST · строки 149224–149240

```
149226 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
149227   Возвращает this->reflect() == rhs.reflect()
149228   Ветка препроцессора — # else
149229     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( globalPriorityQuery == rhs.globalPriorityQuery ) && ( shaderSubgroupRotate == rhs.shaderSubgroupRotate ) && ( shaderSubgroupRotateClustered == rhs.shaderSubgroupRotateClustered ) && ( shaderFloatControls2 == rhs.shaderFloatControls2 ) && ( shaderExpectAssume == rhs.shaderExpectAssume ) && ( rectangularLines == rhs.rectangularLines ) && ( bresenhamLines == rhs.bresenhamLines ) && ( smoothLines == rhs.smoothLines ) && ( stippledRectangularLines == rhs.stippledRectangularLines ) && ( stippledBresenhamLines == rhs.stippledBresenhamLines ) && ( stippledSmoothLines == rhs.stippledSmoothLines ) && ( vertexAttributeInstanceRateDivisor == rhs.vertexAttributeInstanceRateDivisor ) && ( vertexAttributeInstanceRateZeroDivisor == rhs.vertexAttributeInstanceRateZeroDivisor ) && ( indexTypeUint8 == rhs.indexTypeUint8 ) && ( dynamicRenderingLocalRead == rhs.dynamicRenderingLocalRead ) && ( maintenance5 == rhs.maintenance5 ) && ( maintenance6 == rhs.maintenance6 ) && ( pipelineProtectedAccess == rhs.pipelineProtectedAccess ) && ( pipelineRobustness == rhs.pipelineRobustness ) && ( hostImageCopy == rhs.hostImageCopy ) && ( pushDescriptor == rhs.pushDescriptor )
```

<a id="sym-1973778"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149242 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features::operator !=(PhysicalDeviceVulkan14Features const & rhs) const
```

AST · строки 149242–149245

```
149244 Возвращает !operator==( rhs )
```

<a id="sym-1973779"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::PhysicalDeviceVulkan14Properties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149299 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::PhysicalDeviceVulkan14Properties(uint32_t lineSubPixelPrecisionBits_={},uint32_t maxVertexAttribDivisor_={},Bool32 supportsNonZeroFirstInstance_={},uint32_t maxPushDescriptors_={},Bool32 dynamicRenderingLocalReadDepthStencilAttachments_={},Bool32 dynamicRenderingLocalReadMultisampledAttachments_={},Bool32 earlyFragmentMultisampleCoverageAfterSampleCounting_={},Bool32 earlyFragmentSampleMaskTestBeforeSampleCounting_={},Bool32 depthStencilSwizzleOneSupport_={},Bool32 polygonModePointSize_={},Bool32 nonStrictSinglePixelWideLinesUseParallelogram_={},Bool32 nonStrictWideLinesUseParallelogram_={},Bool32 blockTexelViewCompatibleMultipleLayers_={},uint32_t maxCombinedImageSamplerDescriptorCount_={},Bool32 fragmentShadingRateClampCombinerInputs_={},PipelineRobustnessBufferBehavior defaultRobustnessStorageBuffers_=PipelineRobustnessBufferBehavior::eDeviceDefault,PipelineRobustnessBufferBehavior defaultRobustnessUniformBuffers_=PipelineRobustnessBufferBehavior::eDeviceDefault,PipelineRobustnessBufferBehavior defaultRobustnessVertexInputs_=PipelineRobustnessBufferBehavior::eDeviceDefault,PipelineRobustnessImageBehavior defaultRobustnessImages_=PipelineRobustnessImageBehavior::eDeviceDefault,uint32_t copySrcLayoutCount_={},ImageLayout * pCopySrcLayouts_={},uint32_t copyDstLayoutCount_={},ImageLayout * pCopyDstLayouts_={},std::array<uint8_t,VK_UUID_SIZE> const & optimalTilingLayoutUUID_={},Bool32 identicalMemoryTypeRequirements_={},void * pNext_=nullptr)
```

AST · строки 149299–149352

```
149325 Инициализирует — : pNext{ pNext_ } , lineSubPixelPrecisionBits{ lineSubPixelPrecisionBits_ } , maxVertexAttribDivisor{ maxVertexAttribDivisor_ } , supportsNonZeroFirstInstance{ supportsNonZeroFirstInstance_ } , maxPushDescriptors{ maxPushDescriptors_ } , dynamicRenderingLocalReadDepthStencilAttachments{ dynamicRenderingLocalReadDepthStencilAttachments_ } , dynamicRenderingLocalReadMultisampledAttachments{ dynamicRenderingLocalReadMultisampledAttachments_ } , earlyFragmentMultisampleCoverageAfterSampleCounting{ earlyFragmentMultisampleCoverageAfterSampleCounting_ } , earlyFragmentSampleMaskTestBeforeSampleCounting{ earlyFragmentSampleMaskTestBeforeSampleCounting_ } , depthStencilSwizzleOneSupport{ depthStencilSwizzleOneSupport_ } , polygonModePointSize{ polygonModePointSize_ } , nonStrictSinglePixelWideLinesUseParallelogram{ nonStrictSinglePixelWideLinesUseParallelogram_ } , nonStrictWideLinesUseParallelogram{ nonStrictWideLinesUseParallelogram_ } , blockTexelViewCompatibleMultipleLayers{ blockTexelViewCompatibleMultipleLayers_ } , maxCombinedImageSamplerDescriptorCount{ maxCombinedImageSamplerDescriptorCount_ } , fragmentShadingRateClampCombinerInputs{ fragmentShadingRateClampCombinerInputs_ } , defaultRobustnessStorageBuffers{ defaultRobustnessStorageBuffers_ } , defaultRobustnessUniformBuffers{ defaultRobustnessUniformBuffers_ } , defaultRobustnessVertexInputs{ defaultRobustnessVertexInputs_ } , defaultRobustnessImages{ defaultRobustnessImages_ } , copySrcLayoutCount{ copySrcLayoutCount_ } , pCopySrcLayouts{ pCopySrcLayouts_ } , copyDstLayoutCount{ copyDstLayoutCount_ } , pCopyDstLayouts{ pCopyDstLayouts_ } , optimalTilingLayoutUUID{ optimalTilingLayoutUUID_ } , identicalMemoryTypeRequirements{ identicalMemoryTypeRequirements_ }
149351 Пустое тело функции.
```

<a id="sym-1973780"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::PhysicalDeviceVulkan14Properties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149354 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::PhysicalDeviceVulkan14Properties(PhysicalDeviceVulkan14Properties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973781"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::PhysicalDeviceVulkan14Properties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149356 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::PhysicalDeviceVulkan14Properties(VkPhysicalDeviceVulkan14Properties const & rhs)
```

AST · строки 149356–149359

```
149357 Инициализирует — : PhysicalDeviceVulkan14Properties( *reinterpret_cast<PhysicalDeviceVulkan14Properties const *>( &rhs ) )
149358 Пустое тело функции.
```

<a id="sym-1973782"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149361 · prototype

```
PhysicalDeviceVulkan14Properties & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator =(PhysicalDeviceVulkan14Properties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973783"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149364 · function

```
PhysicalDeviceVulkan14Properties & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator =(VkPhysicalDeviceVulkan14Properties const & rhs)
```

Границы Ctags · строки 149364–149368

```
149366 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVulkan14Properties const *>( &rhs )
149367 Возвращает *this
```

<a id="sym-1973784"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator VkPhysicalDeviceVulkan14Properties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149370 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator VkPhysicalDeviceVulkan14Properties const&() const
```

Границы Ctags · строки 149370–149373

```
149372 Возвращает *reinterpret_cast<const VkPhysicalDeviceVulkan14Properties *>( this )
```

<a id="sym-1973785"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator VkPhysicalDeviceVulkan14Properties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149375 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator VkPhysicalDeviceVulkan14Properties&()
```

Границы Ctags · строки 149375–149378

```
149377 Возвращает *reinterpret_cast<VkPhysicalDeviceVulkan14Properties *>( this )
```

<a id="sym-1973786"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator VkPhysicalDeviceVulkan14Properties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149380 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator VkPhysicalDeviceVulkan14Properties const*() const
```

Границы Ctags · строки 149380–149383

```
149382 Возвращает reinterpret_cast<const VkPhysicalDeviceVulkan14Properties *>( this )
```

<a id="sym-1973787"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator VkPhysicalDeviceVulkan14Properties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149385 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator VkPhysicalDeviceVulkan14Properties*()
```

Границы Ctags · строки 149385–149388

```
149387 Возвращает reinterpret_cast<VkPhysicalDeviceVulkan14Properties *>( this )
```

<a id="sym-1973788"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149418 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, lineSubPixelPrecisionBits, maxVertexAttribDivisor, supportsNonZeroFirstInstance, maxPushDescriptors, dynamicRenderingLocalReadDepthStencilAttachments, dynamicRenderingLocalReadMultisampledAttachments, earlyFragmentMultisampleCoverageAfterSampleCounting, earlyFragmentSampleMaskTestBeforeSampleCounting, depthStencilSwizzleOneSupport, polygonModePointSize, nonStrictSinglePixelWideLinesUseParallelogram, nonStrictWideLinesUseParallelogram, blockTexelViewCompatibleMultipleLayers, maxCombinedImageSamplerDescriptorCount, fragmentShadingRateClampCombinerInputs, defaultRobustnessStorageBuffers, defaultRobustnessUniformBuffers, defaultRobustnessVertexInputs, defaultRobustnessImages, copySrcLayoutCount, pCopySrcLayouts, copyDstLayoutCount, pCopyDstLayouts, optimalTilingLayoutUUID, identicalMemoryTypeRequirements . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149418–149447

```
149420 Возвращает std::tie( sType, pNext, lineSubPixelPrecisionBits, maxVertexAttribDivisor, supportsNonZeroFirstInstance, maxPushDescriptors, dynamicRenderingLocalReadDepthStencilAttachments, dynamicRenderingLocalReadMultisampledAttachments, earlyFragmentMultisampleCoverageAfterSampleCounting, earlyFragmentSampleMaskTestBeforeSampleCounting, depthStencilSwizzleOneSupport, polygonModePointSize, nonStrictSinglePixelWideLinesUseParallelogram, nonStrictWideLinesUseParallelogram, blockTexelViewCompatibleMultipleLayers, maxCombinedImageSamplerDescriptorCount, fragmentShadingRateClampCombinerInputs, defaultRobustnessStorageBuffers, defaultRobustnessUniformBuffers, defaultRobustnessVertexInputs, defaultRobustnessImages, copySrcLayoutCount, pCopySrcLayouts, copyDstLayoutCount, pCopyDstLayouts, optimalTilingLayoutUUID, identicalMemoryTypeRequirements )
```

<a id="sym-1973789"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149451 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator <=>(PhysicalDeviceVulkan14Properties const &) const
```

Явное объявление · строки 149451–149451

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973790"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149453 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator ==(PhysicalDeviceVulkan14Properties const & rhs) const
```

AST · строки 149453–149478

```
149455 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
149456   Возвращает this->reflect() == rhs.reflect()
149457   Ветка препроцессора — # else
149458     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( lineSubPixelPrecisionBits == rhs.lineSubPixelPrecisionBits ) && ( maxVertexAttribDivisor == rhs.maxVertexAttribDivisor ) && ( supportsNonZeroFirstInstance == rhs.supportsNonZeroFirstInstance ) && ( maxPushDescriptors == rhs.maxPushDescriptors ) && ( dynamicRenderingLocalReadDepthStencilAttachments == rhs.dynamicRenderingLocalReadDepthStencilAttachments ) && ( dynamicRenderingLocalReadMultisampledAttachments == rhs.dynamicRenderingLocalReadMultisampledAttachments ) && ( earlyFragmentMultisampleCoverageAfterSampleCounting == rhs.earlyFragmentMultisampleCoverageAfterSampleCounting ) && ( earlyFragmentSampleMaskTestBeforeSampleCounting == rhs.earlyFragmentSampleMaskTestBeforeSampleCounting ) && ( depthStencilSwizzleOneSupport == rhs.depthStencilSwizzleOneSupport ) && ( polygonModePointSize == rhs.polygonModePointSize ) && ( nonStrictSinglePixelWideLinesUseParallelogram == rhs.nonStrictSinglePixelWideLinesUseParallelogram ) && ( nonStrictWideLinesUseParallelogram == rhs.nonStrictWideLinesUseParallelogram ) && ( blockTexelViewCompatibleMultipleLayers == rhs.blockTexelViewCompatibleMultipleLayers ) && ( maxCombinedImageSamplerDescriptorCount == rhs.maxCombinedImageSamplerDescriptorCount ) && ( fragmentShadingRateClampCombinerInputs == rhs.fragmentShadingRateClampCombinerInputs ) && ( defaultRobustnessStorageBuffers == rhs.defaultRobustnessStorageBuffers ) && ( defaultRobustnessUniformBuffers == rhs.defaultRobustnessUniformBuffers ) && ( defaultRobustnessVertexInputs == rhs.defaultRobustnessVertexInputs ) && ( defaultRobustnessImages == rhs.defaultRobustnessImages ) && ( copySrcLayoutCount == rhs.copySrcLayoutCount ) && ( pCopySrcLayouts == rhs.pCopySrcLayouts ) && ( copyDstLayoutCount == rhs.copyDstLayoutCount ) && ( pCopyDstLayouts == rhs.pCopyDstLayouts ) && ( optimalTilingLayoutUUID == rhs.optimalTilingLayoutUUID ) && ( identicalMemoryTypeRequirements == rhs.identicalMemoryTypeRequirements )
```

<a id="sym-1973791"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149480 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties::operator !=(PhysicalDeviceVulkan14Properties const & rhs) const
```

AST · строки 149480–149483

```
149482 Возвращает !operator==( rhs )
```

<a id="sym-1973792"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::PhysicalDeviceVulkanMemoryModelFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149540 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::PhysicalDeviceVulkanMemoryModelFeatures(Bool32 vulkanMemoryModel_={},Bool32 vulkanMemoryModelDeviceScope_={},Bool32 vulkanMemoryModelAvailabilityVisibilityChains_={},void * pNext_=nullptr)
```

Границы Ctags · строки 149540–149549

```
149548 Пустое тело функции.
```

<a id="sym-1973793"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::PhysicalDeviceVulkanMemoryModelFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149551 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::PhysicalDeviceVulkanMemoryModelFeatures(PhysicalDeviceVulkanMemoryModelFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973794"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::PhysicalDeviceVulkanMemoryModelFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149553 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::PhysicalDeviceVulkanMemoryModelFeatures(VkPhysicalDeviceVulkanMemoryModelFeatures const & rhs)
```

AST · строки 149553–149556

```
149554 Инициализирует — : PhysicalDeviceVulkanMemoryModelFeatures( *reinterpret_cast<PhysicalDeviceVulkanMemoryModelFeatures const *>( &rhs ) )
149555 Пустое тело функции.
```

<a id="sym-1973795"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149558 · prototype

```
PhysicalDeviceVulkanMemoryModelFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator =(PhysicalDeviceVulkanMemoryModelFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973796"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149561 · function

```
PhysicalDeviceVulkanMemoryModelFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator =(VkPhysicalDeviceVulkanMemoryModelFeatures const & rhs)
```

Границы Ctags · строки 149561–149565

```
149563 Записывает в *this значение *reinterpret_cast<PhysicalDeviceVulkanMemoryModelFeatures const *>( &rhs )
149564 Возвращает *this
```

<a id="sym-1973797"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149568 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkanMemoryModelFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 149568–149572

```
149570 Записывает в pNext значение pNext_
149571 Возвращает *this
```

<a id="sym-1973798"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149574 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkanMemoryModelFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 149574–149578

```
149576 Записывает в pNext значение pNext_
149577 Возвращает std::move( *this )
```

<a id="sym-1973799"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::setVulkanMemoryModel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149580 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkanMemoryModelFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::setVulkanMemoryModel(Bool32 vulkanMemoryModel_)
```

Границы Ctags · строки 149580–149584

```
149582 Записывает в vulkanMemoryModel значение vulkanMemoryModel_
149583 Возвращает *this
```

<a id="sym-1973800"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::setVulkanMemoryModel

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149586 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkanMemoryModelFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::setVulkanMemoryModel(Bool32 vulkanMemoryModel_)
```

Границы Ctags · строки 149586–149590

```
149588 Записывает в vulkanMemoryModel значение vulkanMemoryModel_
149589 Возвращает std::move( *this )
```

<a id="sym-1973801"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::setVulkanMemoryModelDeviceScope

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149592 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkanMemoryModelFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::setVulkanMemoryModelDeviceScope(Bool32 vulkanMemoryModelDeviceScope_)
```

Границы Ctags · строки 149592–149597

```
149595 Записывает в vulkanMemoryModelDeviceScope значение vulkanMemoryModelDeviceScope_
149596 Возвращает *this
```

<a id="sym-1973802"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::setVulkanMemoryModelDeviceScope

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149599 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkanMemoryModelFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::setVulkanMemoryModelDeviceScope(Bool32 vulkanMemoryModelDeviceScope_)
```

Границы Ctags · строки 149599–149604

```
149602 Записывает в vulkanMemoryModelDeviceScope значение vulkanMemoryModelDeviceScope_
149603 Возвращает std::move( *this )
```

<a id="sym-1973803"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::setVulkanMemoryModelAvailabilityVisibilityChains

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149607 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkanMemoryModelFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::setVulkanMemoryModelAvailabilityVisibilityChains(Bool32 vulkanMemoryModelAvailabilityVisibilityChains_)
```

AST · строки 149607–149612

```
149610 Записывает в vulkanMemoryModelAvailabilityVisibilityChains значение vulkanMemoryModelAvailabilityVisibilityChains_
149611 Возвращает *this
```

<a id="sym-1973804"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::setVulkanMemoryModelAvailabilityVisibilityChains

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149615 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceVulkanMemoryModelFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::setVulkanMemoryModelAvailabilityVisibilityChains(Bool32 vulkanMemoryModelAvailabilityVisibilityChains_)
```

AST · строки 149615–149620

```
149618 Записывает в vulkanMemoryModelAvailabilityVisibilityChains значение vulkanMemoryModelAvailabilityVisibilityChains_
149619 Возвращает std::move( *this )
```

<a id="sym-1973805"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator VkPhysicalDeviceVulkanMemoryModelFeatures const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149623 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator VkPhysicalDeviceVulkanMemoryModelFeatures const&() const
```

Границы Ctags · строки 149623–149626

```
149625 Возвращает *reinterpret_cast<const VkPhysicalDeviceVulkanMemoryModelFeatures *>( this )
```

<a id="sym-1973806"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator VkPhysicalDeviceVulkanMemoryModelFeatures&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149628 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator VkPhysicalDeviceVulkanMemoryModelFeatures&()
```

Границы Ctags · строки 149628–149631

```
149630 Возвращает *reinterpret_cast<VkPhysicalDeviceVulkanMemoryModelFeatures *>( this )
```

<a id="sym-1973807"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator VkPhysicalDeviceVulkanMemoryModelFeatures const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149633 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator VkPhysicalDeviceVulkanMemoryModelFeatures const*() const
```

Границы Ctags · строки 149633–149636

```
149635 Возвращает reinterpret_cast<const VkPhysicalDeviceVulkanMemoryModelFeatures *>( this )
```

<a id="sym-1973808"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator VkPhysicalDeviceVulkanMemoryModelFeatures*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149638 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator VkPhysicalDeviceVulkanMemoryModelFeatures*()
```

Границы Ctags · строки 149638–149641

```
149640 Возвращает reinterpret_cast<VkPhysicalDeviceVulkanMemoryModelFeatures *>( this )
```

<a id="sym-1973809"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149644 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, vulkanMemoryModel, vulkanMemoryModelDeviceScope, vulkanMemoryModelAvailabilityVisibilityChains . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 149644–149647

```
149646 Возвращает std::tie( sType, pNext, vulkanMemoryModel, vulkanMemoryModelDeviceScope, vulkanMemoryModelAvailabilityVisibilityChains )
```

<a id="sym-1973810"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149651 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator <=>(PhysicalDeviceVulkanMemoryModelFeatures const &) const
```

Явное объявление · строки 149651–149651

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973811"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149653 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator ==(PhysicalDeviceVulkanMemoryModelFeatures const & rhs) const
```

AST · строки 149653–149662

```
149655 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
149656   Возвращает this->reflect() == rhs.reflect()
149657   Ветка препроцессора — # else
149658     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( vulkanMemoryModel == rhs.vulkanMemoryModel ) && ( vulkanMemoryModelDeviceScope == rhs.vulkanMemoryModelDeviceScope ) && ( vulkanMemoryModelAvailabilityVisibilityChains == rhs.vulkanMemoryModelAvailabilityVisibilityChains )
```

<a id="sym-1973812"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149664 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures::operator !=(PhysicalDeviceVulkanMemoryModelFeatures const & rhs) const
```

AST · строки 149664–149667

```
149666 Возвращает !operator==( rhs )
```

<a id="sym-1973813"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149704 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR(Bool32 workgroupMemoryExplicitLayout_={},Bool32 workgroupMemoryExplicitLayoutScalarBlockLayout_={},Bool32 workgroupMemoryExplicitLayout8BitAccess_={},Bool32 workgroupMemoryExplicitLayout16BitAccess_={},void * pNext_=nullptr)
```

Границы Ctags · строки 149704–149715

```
149714 Пустое тело функции.
```

<a id="sym-1973814"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149717 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR(PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973815"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149720 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR(VkPhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR const & rhs)
```

AST · строки 149720–149723

```
149721 Инициализирует — : PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR( *reinterpret_cast<PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR const *>( &rhs ) )
149722 Пустое тело функции.
```

<a id="sym-1973816"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149726 · prototype

```
PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator =(PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973817"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149730 · function

```
PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator =(VkPhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR const & rhs)
```

AST · строки 149730–149734

```
149732 Записывает в *this значение *reinterpret_cast<PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR const *>( &rhs )
149733 Возвращает *this
```

<a id="sym-1973818"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149737 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 149737–149741

```
149739 Записывает в pNext значение pNext_
149740 Возвращает *this
```

<a id="sym-1973819"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149743 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 149743–149747

```
149745 Записывает в pNext значение pNext_
149746 Возвращает std::move( *this )
```

<a id="sym-1973820"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setWorkgroupMemoryExplicitLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149749 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setWorkgroupMemoryExplicitLayout(Bool32 workgroupMemoryExplicitLayout_)
```

Границы Ctags · строки 149749–149754

```
149752 Записывает в workgroupMemoryExplicitLayout значение workgroupMemoryExplicitLayout_
149753 Возвращает *this
```

<a id="sym-1973821"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setWorkgroupMemoryExplicitLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149757 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setWorkgroupMemoryExplicitLayout(Bool32 workgroupMemoryExplicitLayout_)
```

AST · строки 149757–149762

```
149760 Записывает в workgroupMemoryExplicitLayout значение workgroupMemoryExplicitLayout_
149761 Возвращает std::move( *this )
```

<a id="sym-1973822"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setWorkgroupMemoryExplicitLayoutScalarBlockLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149765 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setWorkgroupMemoryExplicitLayoutScalarBlockLayout(Bool32 workgroupMemoryExplicitLayoutScalarBlockLayout_)
```

AST · строки 149765–149770

```
149768 Записывает в workgroupMemoryExplicitLayoutScalarBlockLayout значение workgroupMemoryExplicitLayoutScalarBlockLayout_
149769 Возвращает *this
```

<a id="sym-1973823"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setWorkgroupMemoryExplicitLayoutScalarBlockLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149773 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setWorkgroupMemoryExplicitLayoutScalarBlockLayout(Bool32 workgroupMemoryExplicitLayoutScalarBlockLayout_)
```

AST · строки 149773–149778

```
149776 Записывает в workgroupMemoryExplicitLayoutScalarBlockLayout значение workgroupMemoryExplicitLayoutScalarBlockLayout_
149777 Возвращает std::move( *this )
```

<a id="sym-1973824"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setWorkgroupMemoryExplicitLayout8BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149781 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setWorkgroupMemoryExplicitLayout8BitAccess(Bool32 workgroupMemoryExplicitLayout8BitAccess_)
```

AST · строки 149781–149786

```
149784 Записывает в workgroupMemoryExplicitLayout8BitAccess значение workgroupMemoryExplicitLayout8BitAccess_
149785 Возвращает *this
```

<a id="sym-1973825"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setWorkgroupMemoryExplicitLayout8BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149789 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setWorkgroupMemoryExplicitLayout8BitAccess(Bool32 workgroupMemoryExplicitLayout8BitAccess_)
```

AST · строки 149789–149794

```
149792 Записывает в workgroupMemoryExplicitLayout8BitAccess значение workgroupMemoryExplicitLayout8BitAccess_
149793 Возвращает std::move( *this )
```

<a id="sym-1973826"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setWorkgroupMemoryExplicitLayout16BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149797 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR & VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setWorkgroupMemoryExplicitLayout16BitAccess(Bool32 workgroupMemoryExplicitLayout16BitAccess_)
```

AST · строки 149797–149802

```
149800 Записывает в workgroupMemoryExplicitLayout16BitAccess значение workgroupMemoryExplicitLayout16BitAccess_
149801 Возвращает *this
```

<a id="sym-1973827"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setWorkgroupMemoryExplicitLayout16BitAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149805 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR && VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::setWorkgroupMemoryExplicitLayout16BitAccess(Bool32 workgroupMemoryExplicitLayout16BitAccess_)
```

AST · строки 149805–149810

```
149808 Записывает в workgroupMemoryExplicitLayout16BitAccess значение workgroupMemoryExplicitLayout16BitAccess_
149809 Возвращает std::move( *this )
```

<a id="sym-1973828"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator VkPhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149813 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator VkPhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR const&() const
```

Границы Ctags · строки 149813–149816

```
149815 Возвращает *reinterpret_cast<const VkPhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR *>( this )
```

<a id="sym-1973829"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator VkPhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149818 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator VkPhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR&()
```

Границы Ctags · строки 149818–149821

```
149820 Возвращает *reinterpret_cast<VkPhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR *>( this )
```

<a id="sym-1973830"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator VkPhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149823 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator VkPhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR const*() const
```

Границы Ctags · строки 149823–149826

```
149825 Возвращает reinterpret_cast<const VkPhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR *>( this )
```

<a id="sym-1973831"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator VkPhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149828 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator VkPhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR*()
```

Границы Ctags · строки 149828–149831

```
149830 Возвращает reinterpret_cast<VkPhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR *>( this )
```

<a id="sym-1973832"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149834 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &,Bool32 const &,Bool32 const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, workgroupMemoryExplicitLayout, workgroupMemoryExplicitLayoutScalarBlockLayout, workgroupMemoryExplicitLayout8BitAccess, workgroupMemoryExplicitLayout16BitAccess . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 149834–149842

```
149836 Возвращает std::tie( sType, pNext, workgroupMemoryExplicitLayout, workgroupMemoryExplicitLayoutScalarBlockLayout, workgroupMemoryExplicitLayout8BitAccess, workgroupMemoryExplicitLayout16BitAccess )
```

<a id="sym-1973833"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149846 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator <=>(PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR const &) const
```

Явное объявление · строки 149846–149846

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973834"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149848 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator ==(PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR const & rhs) const
```

AST · строки 149848–149858

```
149850 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
149851   Возвращает this->reflect() == rhs.reflect()
149852   Ветка препроцессора — # else
149853     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( workgroupMemoryExplicitLayout == rhs.workgroupMemoryExplicitLayout ) && ( workgroupMemoryExplicitLayoutScalarBlockLayout == rhs.workgroupMemoryExplicitLayoutScalarBlockLayout ) && ( workgroupMemoryExplicitLayout8BitAccess == rhs.workgroupMemoryExplicitLayout8BitAccess ) && ( workgroupMemoryExplicitLayout16BitAccess == rhs.workgroupMemoryExplicitLayout16BitAccess )
```

<a id="sym-1973835"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149860 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR::operator !=(PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR const & rhs) const
```

AST · строки 149860–149863

```
149862 Возвращает !operator==( rhs )
```

<a id="sym-1973836"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149899 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT(Bool32 ycbcr2plane444Formats_={},void * pNext_=nullptr)
```

Границы Ctags · строки 149899–149903

```
149902 Пустое тело функции.
```

<a id="sym-1973837"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149906 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT(PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973838"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149908 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT(VkPhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT const & rhs)
```

AST · строки 149908–149911

```
149909 Инициализирует — : PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT( *reinterpret_cast<PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT const *>( &rhs ) )
149910 Пустое тело функции.
```

<a id="sym-1973839"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149913 · prototype

```
PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator =(PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973840"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149916 · function

```
PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator =(VkPhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT const & rhs)
```

Границы Ctags · строки 149916–149920

```
149918 Записывает в *this значение *reinterpret_cast<PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT const *>( &rhs )
149919 Возвращает *this
```

<a id="sym-1973841"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149923 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 149923–149927

```
149925 Записывает в pNext значение pNext_
149926 Возвращает *this
```

<a id="sym-1973842"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149929 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 149929–149933

```
149931 Записывает в pNext значение pNext_
149932 Возвращает std::move( *this )
```

<a id="sym-1973843"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::setYcbcr2plane444Formats

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149935 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::setYcbcr2plane444Formats(Bool32 ycbcr2plane444Formats_)
```

Границы Ctags · строки 149935–149939

```
149937 Записывает в ycbcr2plane444Formats значение ycbcr2plane444Formats_
149938 Возвращает *this
```

<a id="sym-1973844"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::setYcbcr2plane444Formats

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149941 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::setYcbcr2plane444Formats(Bool32 ycbcr2plane444Formats_)
```

Границы Ctags · строки 149941–149945

```
149943 Записывает в ycbcr2plane444Formats значение ycbcr2plane444Formats_
149944 Возвращает std::move( *this )
```

<a id="sym-1973845"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator VkPhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149948 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator VkPhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT const&() const
```

Границы Ctags · строки 149948–149951

```
149950 Возвращает *reinterpret_cast<const VkPhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT *>( this )
```

<a id="sym-1973846"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator VkPhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149953 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator VkPhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT&()
```

Границы Ctags · строки 149953–149956

```
149955 Возвращает *reinterpret_cast<VkPhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT *>( this )
```

<a id="sym-1973847"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator VkPhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149958 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator VkPhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT const*() const
```

Границы Ctags · строки 149958–149961

```
149960 Возвращает reinterpret_cast<const VkPhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT *>( this )
```

<a id="sym-1973848"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator VkPhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149963 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator VkPhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT*()
```

Границы Ctags · строки 149963–149966

```
149965 Возвращает reinterpret_cast<VkPhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT *>( this )
```

<a id="sym-1973849"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149969 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, ycbcr2plane444Formats . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 149969–149972

```
149971 Возвращает std::tie( sType, pNext, ycbcr2plane444Formats )
```

<a id="sym-1973850"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149976 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator <=>(PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT const &) const
```

Явное объявление · строки 149976–149976

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973851"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149978 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator ==(PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT const & rhs) const
```

AST · строки 149978–149985

```
149980 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
149981   Возвращает this->reflect() == rhs.reflect()
149982   Ветка препроцессора — # else
149983     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( ycbcr2plane444Formats == rhs.ycbcr2plane444Formats )
```

<a id="sym-1973852"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 149987 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT::operator !=(PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT const & rhs) const
```

AST · строки 149987–149990

```
149989 Возвращает !operator==( rhs )
```

<a id="sym-1973853"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::PhysicalDeviceYcbcrDegammaFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150023 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::PhysicalDeviceYcbcrDegammaFeaturesQCOM(Bool32 ycbcrDegamma_={},void * pNext_=nullptr)
```

Границы Ctags · строки 150023–150027

```
150026 Пустое тело функции.
```

<a id="sym-1973854"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::PhysicalDeviceYcbcrDegammaFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150029 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::PhysicalDeviceYcbcrDegammaFeaturesQCOM(PhysicalDeviceYcbcrDegammaFeaturesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973855"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::PhysicalDeviceYcbcrDegammaFeaturesQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150031 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::PhysicalDeviceYcbcrDegammaFeaturesQCOM(VkPhysicalDeviceYcbcrDegammaFeaturesQCOM const & rhs)
```

AST · строки 150031–150034

```
150032 Инициализирует — : PhysicalDeviceYcbcrDegammaFeaturesQCOM( *reinterpret_cast<PhysicalDeviceYcbcrDegammaFeaturesQCOM const *>( &rhs ) )
150033 Пустое тело функции.
```

<a id="sym-1973856"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150036 · prototype

```
PhysicalDeviceYcbcrDegammaFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator =(PhysicalDeviceYcbcrDegammaFeaturesQCOM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973857"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150039 · function

```
PhysicalDeviceYcbcrDegammaFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator =(VkPhysicalDeviceYcbcrDegammaFeaturesQCOM const & rhs)
```

Границы Ctags · строки 150039–150043

```
150041 Записывает в *this значение *reinterpret_cast<PhysicalDeviceYcbcrDegammaFeaturesQCOM const *>( &rhs )
150042 Возвращает *this
```

<a id="sym-1973858"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150046 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceYcbcrDegammaFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 150046–150050

```
150048 Записывает в pNext значение pNext_
150049 Возвращает *this
```

<a id="sym-1973859"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150052 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceYcbcrDegammaFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::setPNext(void * pNext_)
```

Границы Ctags · строки 150052–150056

```
150054 Записывает в pNext значение pNext_
150055 Возвращает std::move( *this )
```

<a id="sym-1973860"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::setYcbcrDegamma

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150058 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceYcbcrDegammaFeaturesQCOM & VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::setYcbcrDegamma(Bool32 ycbcrDegamma_)
```

Границы Ctags · строки 150058–150062

```
150060 Записывает в ycbcrDegamma значение ycbcrDegamma_
150061 Возвращает *this
```

<a id="sym-1973861"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::setYcbcrDegamma

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150064 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceYcbcrDegammaFeaturesQCOM && VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::setYcbcrDegamma(Bool32 ycbcrDegamma_)
```

Границы Ctags · строки 150064–150068

```
150066 Записывает в ycbcrDegamma значение ycbcrDegamma_
150067 Возвращает std::move( *this )
```

<a id="sym-1973862"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator VkPhysicalDeviceYcbcrDegammaFeaturesQCOM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150071 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator VkPhysicalDeviceYcbcrDegammaFeaturesQCOM const&() const
```

Границы Ctags · строки 150071–150074

```
150073 Возвращает *reinterpret_cast<const VkPhysicalDeviceYcbcrDegammaFeaturesQCOM *>( this )
```

<a id="sym-1973863"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator VkPhysicalDeviceYcbcrDegammaFeaturesQCOM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150076 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator VkPhysicalDeviceYcbcrDegammaFeaturesQCOM&()
```

Границы Ctags · строки 150076–150079

```
150078 Возвращает *reinterpret_cast<VkPhysicalDeviceYcbcrDegammaFeaturesQCOM *>( this )
```

<a id="sym-1973864"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator VkPhysicalDeviceYcbcrDegammaFeaturesQCOM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150081 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator VkPhysicalDeviceYcbcrDegammaFeaturesQCOM const*() const
```

Границы Ctags · строки 150081–150084

```
150083 Возвращает reinterpret_cast<const VkPhysicalDeviceYcbcrDegammaFeaturesQCOM *>( this )
```

<a id="sym-1973865"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator VkPhysicalDeviceYcbcrDegammaFeaturesQCOM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150086 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator VkPhysicalDeviceYcbcrDegammaFeaturesQCOM*()
```

Границы Ctags · строки 150086–150089

```
150088 Возвращает reinterpret_cast<VkPhysicalDeviceYcbcrDegammaFeaturesQCOM *>( this )
```

<a id="sym-1973866"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150092 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, ycbcrDegamma . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 150092–150095

```
150094 Возвращает std::tie( sType, pNext, ycbcrDegamma )
```

<a id="sym-1973867"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150099 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator <=>(PhysicalDeviceYcbcrDegammaFeaturesQCOM const &) const
```

Явное объявление · строки 150099–150099

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973868"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150101 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator ==(PhysicalDeviceYcbcrDegammaFeaturesQCOM const & rhs) const
```

AST · строки 150101–150108

```
150103 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
150104   Возвращает this->reflect() == rhs.reflect()
150105   Ветка препроцессора — # else
150106     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( ycbcrDegamma == rhs.ycbcrDegamma )
```

<a id="sym-1973869"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150110 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM::operator !=(PhysicalDeviceYcbcrDegammaFeaturesQCOM const & rhs) const
```

AST · строки 150110–150113

```
150112 Возвращает !operator==( rhs )
```

<a id="sym-1973870"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::PhysicalDeviceYcbcrImageArraysFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150146 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::PhysicalDeviceYcbcrImageArraysFeaturesEXT(Bool32 ycbcrImageArrays_={},void * pNext_=nullptr)
```

Границы Ctags · строки 150146–150150

```
150149 Пустое тело функции.
```

<a id="sym-1973871"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::PhysicalDeviceYcbcrImageArraysFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150152 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::PhysicalDeviceYcbcrImageArraysFeaturesEXT(PhysicalDeviceYcbcrImageArraysFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973872"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::PhysicalDeviceYcbcrImageArraysFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150154 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::PhysicalDeviceYcbcrImageArraysFeaturesEXT(VkPhysicalDeviceYcbcrImageArraysFeaturesEXT const & rhs)
```

AST · строки 150154–150157

```
150155 Инициализирует — : PhysicalDeviceYcbcrImageArraysFeaturesEXT( *reinterpret_cast<PhysicalDeviceYcbcrImageArraysFeaturesEXT const *>( &rhs ) )
150156 Пустое тело функции.
```

<a id="sym-1973873"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150159 · prototype

```
PhysicalDeviceYcbcrImageArraysFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator =(PhysicalDeviceYcbcrImageArraysFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973874"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150162 · function

```
PhysicalDeviceYcbcrImageArraysFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator =(VkPhysicalDeviceYcbcrImageArraysFeaturesEXT const & rhs)
```

Границы Ctags · строки 150162–150166

```
150164 Записывает в *this значение *reinterpret_cast<PhysicalDeviceYcbcrImageArraysFeaturesEXT const *>( &rhs )
150165 Возвращает *this
```

<a id="sym-1973875"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150169 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceYcbcrImageArraysFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 150169–150173

```
150171 Записывает в pNext значение pNext_
150172 Возвращает *this
```

<a id="sym-1973876"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150175 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceYcbcrImageArraysFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 150175–150179

```
150177 Записывает в pNext значение pNext_
150178 Возвращает std::move( *this )
```

<a id="sym-1973877"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::setYcbcrImageArrays

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150181 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceYcbcrImageArraysFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::setYcbcrImageArrays(Bool32 ycbcrImageArrays_)
```

Границы Ctags · строки 150181–150185

```
150183 Записывает в ycbcrImageArrays значение ycbcrImageArrays_
150184 Возвращает *this
```

<a id="sym-1973878"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::setYcbcrImageArrays

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150187 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceYcbcrImageArraysFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::setYcbcrImageArrays(Bool32 ycbcrImageArrays_)
```

Границы Ctags · строки 150187–150191

```
150189 Записывает в ycbcrImageArrays значение ycbcrImageArrays_
150190 Возвращает std::move( *this )
```

<a id="sym-1973879"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator VkPhysicalDeviceYcbcrImageArraysFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150194 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator VkPhysicalDeviceYcbcrImageArraysFeaturesEXT const&() const
```

Границы Ctags · строки 150194–150197

```
150196 Возвращает *reinterpret_cast<const VkPhysicalDeviceYcbcrImageArraysFeaturesEXT *>( this )
```

<a id="sym-1973880"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator VkPhysicalDeviceYcbcrImageArraysFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150199 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator VkPhysicalDeviceYcbcrImageArraysFeaturesEXT&()
```

Границы Ctags · строки 150199–150202

```
150201 Возвращает *reinterpret_cast<VkPhysicalDeviceYcbcrImageArraysFeaturesEXT *>( this )
```

<a id="sym-1973881"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator VkPhysicalDeviceYcbcrImageArraysFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150204 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator VkPhysicalDeviceYcbcrImageArraysFeaturesEXT const*() const
```

Границы Ctags · строки 150204–150207

```
150206 Возвращает reinterpret_cast<const VkPhysicalDeviceYcbcrImageArraysFeaturesEXT *>( this )
```

<a id="sym-1973882"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator VkPhysicalDeviceYcbcrImageArraysFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150209 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator VkPhysicalDeviceYcbcrImageArraysFeaturesEXT*()
```

Границы Ctags · строки 150209–150212

```
150211 Возвращает reinterpret_cast<VkPhysicalDeviceYcbcrImageArraysFeaturesEXT *>( this )
```

<a id="sym-1973883"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150215 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, ycbcrImageArrays . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 150215–150218

```
150217 Возвращает std::tie( sType, pNext, ycbcrImageArrays )
```

<a id="sym-1973884"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150222 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator <=>(PhysicalDeviceYcbcrImageArraysFeaturesEXT const &) const
```

Явное объявление · строки 150222–150222

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973885"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150224 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator ==(PhysicalDeviceYcbcrImageArraysFeaturesEXT const & rhs) const
```

AST · строки 150224–150231

```
150226 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
150227   Возвращает this->reflect() == rhs.reflect()
150228   Ветка препроцессора — # else
150229     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( ycbcrImageArrays == rhs.ycbcrImageArrays )
```

<a id="sym-1973886"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150233 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT::operator !=(PhysicalDeviceYcbcrImageArraysFeaturesEXT const & rhs) const
```

AST · строки 150233–150236

```
150235 Возвращает !operator==( rhs )
```

<a id="sym-1973887"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150269 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT(Bool32 zeroInitializeDeviceMemory_={},void * pNext_=nullptr)
```

Границы Ctags · строки 150269–150274

```
150273 Пустое тело функции.
```

<a id="sym-1973888"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150277 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT(PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973889"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150279 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT(VkPhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT const & rhs)
```

AST · строки 150279–150282

```
150280 Инициализирует — : PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT( *reinterpret_cast<PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT const *>( &rhs ) )
150281 Пустое тело функции.
```

<a id="sym-1973890"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150285 · prototype

```
PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator =(PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973891"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150288 · function

```
PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator =(VkPhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT const & rhs)
```

Границы Ctags · строки 150288–150292

```
150290 Записывает в *this значение *reinterpret_cast<PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT const *>( &rhs )
150291 Возвращает *this
```

<a id="sym-1973892"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150295 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 150295–150299

```
150297 Записывает в pNext значение pNext_
150298 Возвращает *this
```

<a id="sym-1973893"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150301 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::setPNext(void * pNext_)
```

Границы Ctags · строки 150301–150305

```
150303 Записывает в pNext значение pNext_
150304 Возвращает std::move( *this )
```

<a id="sym-1973894"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::setZeroInitializeDeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150307 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT & VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::setZeroInitializeDeviceMemory(Bool32 zeroInitializeDeviceMemory_)
```

Границы Ctags · строки 150307–150312

```
150310 Записывает в zeroInitializeDeviceMemory значение zeroInitializeDeviceMemory_
150311 Возвращает *this
```

<a id="sym-1973895"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::setZeroInitializeDeviceMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150314 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT && VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::setZeroInitializeDeviceMemory(Bool32 zeroInitializeDeviceMemory_)
```

Границы Ctags · строки 150314–150319

```
150317 Записывает в zeroInitializeDeviceMemory значение zeroInitializeDeviceMemory_
150318 Возвращает std::move( *this )
```

<a id="sym-1973896"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator VkPhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150322 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator VkPhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT const&() const
```

Границы Ctags · строки 150322–150325

```
150324 Возвращает *reinterpret_cast<const VkPhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT *>( this )
```

<a id="sym-1973897"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator VkPhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150327 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator VkPhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT&()
```

Границы Ctags · строки 150327–150330

```
150329 Возвращает *reinterpret_cast<VkPhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT *>( this )
```

<a id="sym-1973898"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator VkPhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150332 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator VkPhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT const*() const
```

Границы Ctags · строки 150332–150335

```
150334 Возвращает reinterpret_cast<const VkPhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT *>( this )
```

<a id="sym-1973899"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator VkPhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150337 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator VkPhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT*()
```

Границы Ctags · строки 150337–150340

```
150339 Возвращает reinterpret_cast<VkPhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT *>( this )
```

<a id="sym-1973900"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150343 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, zeroInitializeDeviceMemory . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 150343–150346

```
150345 Возвращает std::tie( sType, pNext, zeroInitializeDeviceMemory )
```

<a id="sym-1973901"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150350 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator <=>(PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT const &) const
```

Явное объявление · строки 150350–150350

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973902"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150352 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator ==(PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT const & rhs) const
```

AST · строки 150352–150359

```
150354 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
150355   Возвращает this->reflect() == rhs.reflect()
150356   Ветка препроцессора — # else
150357     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( zeroInitializeDeviceMemory == rhs.zeroInitializeDeviceMemory )
```

<a id="sym-1973903"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150361 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT::operator !=(PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT const & rhs) const
```

AST · строки 150361–150364

```
150363 Возвращает !operator==( rhs )
```

<a id="sym-1973904"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150397 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures(Bool32 shaderZeroInitializeWorkgroupMemory_={},void * pNext_=nullptr)
```

Границы Ctags · строки 150397–150402

```
150401 Пустое тело функции.
```

<a id="sym-1973905"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150405 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures(PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973906"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150407 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures(VkPhysicalDeviceZeroInitializeWorkgroupMemoryFeatures const & rhs)
```

AST · строки 150407–150410

```
150408 Инициализирует — : PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures( *reinterpret_cast<PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures const *>( &rhs ) )
150409 Пустое тело функции.
```

<a id="sym-1973907"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150413 · prototype

```
PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator =(PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973908"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150416 · function

```
PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator =(VkPhysicalDeviceZeroInitializeWorkgroupMemoryFeatures const & rhs)
```

Границы Ctags · строки 150416–150420

```
150418 Записывает в *this значение *reinterpret_cast<PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures const *>( &rhs )
150419 Возвращает *this
```

<a id="sym-1973909"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150423 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 150423–150427

```
150425 Записывает в pNext значение pNext_
150426 Возвращает *this
```

<a id="sym-1973910"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150429 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::setPNext(void * pNext_)
```

Границы Ctags · строки 150429–150433

```
150431 Записывает в pNext значение pNext_
150432 Возвращает std::move( *this )
```

<a id="sym-1973911"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::setShaderZeroInitializeWorkgroupMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150436 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures & VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::setShaderZeroInitializeWorkgroupMemory(Bool32 shaderZeroInitializeWorkgroupMemory_)
```

AST · строки 150436–150441

```
150439 Записывает в shaderZeroInitializeWorkgroupMemory значение shaderZeroInitializeWorkgroupMemory_
150440 Возвращает *this
```

<a id="sym-1973912"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::setShaderZeroInitializeWorkgroupMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150444 · function

```
VULKAN_HPP_CONSTEXPR_14 PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures && VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::setShaderZeroInitializeWorkgroupMemory(Bool32 shaderZeroInitializeWorkgroupMemory_)
```

AST · строки 150444–150449

```
150447 Записывает в shaderZeroInitializeWorkgroupMemory значение shaderZeroInitializeWorkgroupMemory_
150448 Возвращает std::move( *this )
```

<a id="sym-1973913"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator VkPhysicalDeviceZeroInitializeWorkgroupMemoryFeatures const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150452 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator VkPhysicalDeviceZeroInitializeWorkgroupMemoryFeatures const&() const
```

Границы Ctags · строки 150452–150455

```
150454 Возвращает *reinterpret_cast<const VkPhysicalDeviceZeroInitializeWorkgroupMemoryFeatures *>( this )
```

<a id="sym-1973914"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator VkPhysicalDeviceZeroInitializeWorkgroupMemoryFeatures&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150457 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator VkPhysicalDeviceZeroInitializeWorkgroupMemoryFeatures&()
```

Границы Ctags · строки 150457–150460

```
150459 Возвращает *reinterpret_cast<VkPhysicalDeviceZeroInitializeWorkgroupMemoryFeatures *>( this )
```

<a id="sym-1973915"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator VkPhysicalDeviceZeroInitializeWorkgroupMemoryFeatures const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150462 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator VkPhysicalDeviceZeroInitializeWorkgroupMemoryFeatures const*() const
```

Границы Ctags · строки 150462–150465

```
150464 Возвращает reinterpret_cast<const VkPhysicalDeviceZeroInitializeWorkgroupMemoryFeatures *>( this )
```

<a id="sym-1973916"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator VkPhysicalDeviceZeroInitializeWorkgroupMemoryFeatures*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150467 · function

```
VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator VkPhysicalDeviceZeroInitializeWorkgroupMemoryFeatures*()
```

Границы Ctags · строки 150467–150470

```
150469 Возвращает reinterpret_cast<VkPhysicalDeviceZeroInitializeWorkgroupMemoryFeatures *>( this )
```

<a id="sym-1973917"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150473 · function

```
std::tuple<StructureType const &,void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, shaderZeroInitializeWorkgroupMemory . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 150473–150476

```
150475 Возвращает std::tie( sType, pNext, shaderZeroInitializeWorkgroupMemory )
```

<a id="sym-1973918"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150480 · prototype

```
auto VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator <=>(PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures const &) const
```

Явное объявление · строки 150480–150480

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973919"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150482 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator ==(PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures const & rhs) const
```

AST · строки 150482–150489

```
150484 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
150485   Возвращает this->reflect() == rhs.reflect()
150486   Ветка препроцессора — # else
150487     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( shaderZeroInitializeWorkgroupMemory == rhs.shaderZeroInitializeWorkgroupMemory )
```

<a id="sym-1973920"></a>

## VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150491 · function

```
bool VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures::operator !=(PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures const & rhs) const
```

AST · строки 150491–150494

```
150493 Возвращает !operator==( rhs )
```

<a id="sym-1973921"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::PipelineBinaryKeyKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150528 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::PipelineBinaryKeyKHR(uint32_t keySize_={},std::array<uint8_t,VK_MAX_PIPELINE_BINARY_KEY_SIZE_KHR> const & key_={},void * pNext_=nullptr)
```

Границы Ctags · строки 150528–150535

```
150534 Пустое тело функции.
```

<a id="sym-1973922"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::PipelineBinaryKeyKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150537 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::PipelineBinaryKeyKHR(PipelineBinaryKeyKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973923"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::PipelineBinaryKeyKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150539 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::PipelineBinaryKeyKHR(VkPipelineBinaryKeyKHR const & rhs)
```

AST · строки 150539–150542

```
150540 Инициализирует — : PipelineBinaryKeyKHR( *reinterpret_cast<PipelineBinaryKeyKHR const *>( &rhs ) )
150541 Пустое тело функции.
```

<a id="sym-1973924"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150544 · prototype

```
PipelineBinaryKeyKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator =(PipelineBinaryKeyKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973925"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150547 · function

```
PipelineBinaryKeyKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator =(VkPipelineBinaryKeyKHR const & rhs)
```

Границы Ctags · строки 150547–150551

```
150549 Записывает в *this значение *reinterpret_cast<PipelineBinaryKeyKHR const *>( &rhs )
150550 Возвращает *this
```

<a id="sym-1973926"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150554 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineBinaryKeyKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 150554–150558

```
150556 Записывает в pNext значение pNext_
150557 Возвращает *this
```

<a id="sym-1973927"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150560 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineBinaryKeyKHR && VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 150560–150564

```
150562 Записывает в pNext значение pNext_
150563 Возвращает std::move( *this )
```

<a id="sym-1973928"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::setKeySize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150566 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineBinaryKeyKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::setKeySize(uint32_t keySize_)
```

Границы Ctags · строки 150566–150570

```
150568 Записывает в keySize значение keySize_
150569 Возвращает *this
```

<a id="sym-1973929"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::setKeySize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150572 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineBinaryKeyKHR && VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::setKeySize(uint32_t keySize_)
```

Границы Ctags · строки 150572–150576

```
150574 Записывает в keySize значение keySize_
150575 Возвращает std::move( *this )
```

<a id="sym-1973930"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::setKey

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150578 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineBinaryKeyKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::setKey(std::array<uint8_t,VK_MAX_PIPELINE_BINARY_KEY_SIZE_KHR> key_)
```

Границы Ctags · строки 150578–150582

```
150580 Записывает в key значение key_
150581 Возвращает *this
```

<a id="sym-1973931"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::setKey

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150584 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineBinaryKeyKHR && VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::setKey(std::array<uint8_t,VK_MAX_PIPELINE_BINARY_KEY_SIZE_KHR> key_)
```

Границы Ctags · строки 150584–150588

```
150586 Записывает в key значение key_
150587 Возвращает std::move( *this )
```

<a id="sym-1973932"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator VkPipelineBinaryKeyKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150591 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator VkPipelineBinaryKeyKHR const&() const
```

Границы Ctags · строки 150591–150594

```
150593 Возвращает *reinterpret_cast<const VkPipelineBinaryKeyKHR *>( this )
```

<a id="sym-1973933"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator VkPipelineBinaryKeyKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150596 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator VkPipelineBinaryKeyKHR&()
```

Границы Ctags · строки 150596–150599

```
150598 Возвращает *reinterpret_cast<VkPipelineBinaryKeyKHR *>( this )
```

<a id="sym-1973934"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator VkPipelineBinaryKeyKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150601 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator VkPipelineBinaryKeyKHR const*() const
```

Границы Ctags · строки 150601–150604

```
150603 Возвращает reinterpret_cast<const VkPipelineBinaryKeyKHR *>( this )
```

<a id="sym-1973935"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator VkPipelineBinaryKeyKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150606 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator VkPipelineBinaryKeyKHR*()
```

Границы Ctags · строки 150606–150609

```
150608 Возвращает reinterpret_cast<VkPipelineBinaryKeyKHR *>( this )
```

<a id="sym-1973936"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150613 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,ArrayWrapper1D<uint8_t,VK_MAX_PIPELINE_BINARY_KEY_SIZE_KHR> const &> VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, keySize, key . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150613–150616

```
150615 Возвращает std::tie( sType, pNext, keySize, key )
```

<a id="sym-1973937"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150620 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator <=>(PipelineBinaryKeyKHR const &) const
```

Явное объявление · строки 150620–150620

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973938"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150622 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator ==(PipelineBinaryKeyKHR const & rhs) const
```

AST · строки 150622–150629

```
150624 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
150625   Возвращает this->reflect() == rhs.reflect()
150626   Ветка препроцессора — # else
150627     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( keySize == rhs.keySize ) && ( key == rhs.key )
```

<a id="sym-1973939"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150631 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR::operator !=(PipelineBinaryKeyKHR const & rhs) const
```

AST · строки 150631–150634

```
150633 Возвращает !operator==( rhs )
```

<a id="sym-1973940"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::PipelineBinaryDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150664 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::PipelineBinaryDataKHR(size_t dataSize_={},void * pData_={} )
```

Границы Ctags · строки 150664–150668

```
150667 Пустое тело функции.
```

<a id="sym-1973941"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::PipelineBinaryDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150670 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::PipelineBinaryDataKHR(PipelineBinaryDataKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973942"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::PipelineBinaryDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150672 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::PipelineBinaryDataKHR(VkPipelineBinaryDataKHR const & rhs)
```

AST · строки 150672–150675

```
150673 Инициализирует — : PipelineBinaryDataKHR( *reinterpret_cast<PipelineBinaryDataKHR const *>( &rhs ) )
150674 Пустое тело функции.
```

<a id="sym-1973943"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::PipelineBinaryDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150679 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::PipelineBinaryDataKHR(ArrayProxyNoTemporaries<T> const & data_)
```

AST · строки 150679–150681

```
150679 Инициализирует — : dataSize( data_.size() * sizeof( T ) ), pData( data_.data() )
150680 Пустое тело функции.
```

<a id="sym-1973944"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150684 · prototype

```
PipelineBinaryDataKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator =(PipelineBinaryDataKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973945"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150687 · function

```
PipelineBinaryDataKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator =(VkPipelineBinaryDataKHR const & rhs)
```

Границы Ctags · строки 150687–150691

```
150689 Записывает в *this значение *reinterpret_cast<PipelineBinaryDataKHR const *>( &rhs )
150690 Возвращает *this
```

<a id="sym-1973946"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::setDataSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150694 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineBinaryDataKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::setDataSize(size_t dataSize_)
```

Границы Ctags · строки 150694–150698

```
150696 Записывает в dataSize значение dataSize_
150697 Возвращает *this
```

<a id="sym-1973947"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::setDataSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150700 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineBinaryDataKHR && VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::setDataSize(size_t dataSize_)
```

Границы Ctags · строки 150700–150704

```
150702 Записывает в dataSize значение dataSize_
150703 Возвращает std::move( *this )
```

<a id="sym-1973948"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::setPData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150706 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineBinaryDataKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::setPData(void * pData_)
```

Границы Ctags · строки 150706–150710

```
150708 Записывает в pData значение pData_
150709 Возвращает *this
```

<a id="sym-1973949"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::setPData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150712 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineBinaryDataKHR && VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::setPData(void * pData_)
```

Границы Ctags · строки 150712–150716

```
150714 Записывает в pData значение pData_
150715 Возвращает std::move( *this )
```

<a id="sym-1973950"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::setData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150720 · function

```
PipelineBinaryDataKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::setData(ArrayProxyNoTemporaries<T> const & data_)
```

Границы Ctags · строки 150720–150725

```
150722 Записывает в dataSize значение data_.size() * sizeof( T )
150723 Записывает в pData значение data_.data()
150724 Возвращает *this
```

<a id="sym-1973951"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator VkPipelineBinaryDataKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150729 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator VkPipelineBinaryDataKHR const&() const
```

Границы Ctags · строки 150729–150732

```
150731 Возвращает *reinterpret_cast<const VkPipelineBinaryDataKHR *>( this )
```

<a id="sym-1973952"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator VkPipelineBinaryDataKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150734 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator VkPipelineBinaryDataKHR&()
```

Границы Ctags · строки 150734–150737

```
150736 Возвращает *reinterpret_cast<VkPipelineBinaryDataKHR *>( this )
```

<a id="sym-1973953"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator VkPipelineBinaryDataKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150739 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator VkPipelineBinaryDataKHR const*() const
```

Границы Ctags · строки 150739–150742

```
150741 Возвращает reinterpret_cast<const VkPipelineBinaryDataKHR *>( this )
```

<a id="sym-1973954"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator VkPipelineBinaryDataKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150744 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator VkPipelineBinaryDataKHR*()
```

Границы Ctags · строки 150744–150747

```
150746 Возвращает reinterpret_cast<VkPipelineBinaryDataKHR *>( this )
```

<a id="sym-1973955"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150750 · function

```
std::tuple<size_t const &,void * const &> VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::reflect() const
```

Возвращает результат std::tie с аргументами  dataSize, pData . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 150750–150753

```
150752 Возвращает std::tie( dataSize, pData )
```

<a id="sym-1973956"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150757 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator <=>(PipelineBinaryDataKHR const &) const
```

Явное объявление · строки 150757–150757

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973957"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150759 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator ==(PipelineBinaryDataKHR const & rhs) const
```

AST · строки 150759–150766

```
150761 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
150762   Возвращает this->reflect() == rhs.reflect()
150763   Ветка препроцессора — # else
150764     Возвращает ( dataSize == rhs.dataSize ) && ( pData == rhs.pData )
```

<a id="sym-1973958"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150768 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR::operator !=(PipelineBinaryDataKHR const & rhs) const
```

AST · строки 150768–150771

```
150770 Возвращает !operator==( rhs )
```

<a id="sym-1973959"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::PipelineBinaryKeysAndDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150793 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::PipelineBinaryKeysAndDataKHR(uint32_t binaryCount_={},const PipelineBinaryKeyKHR * pPipelineBinaryKeys_={},const PipelineBinaryDataKHR * pPipelineBinaryData_={} )
```

Границы Ctags · строки 150793–150800

```
150799 Пустое тело функции.
```

<a id="sym-1973960"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::PipelineBinaryKeysAndDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150802 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::PipelineBinaryKeysAndDataKHR(PipelineBinaryKeysAndDataKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973961"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::PipelineBinaryKeysAndDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150804 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::PipelineBinaryKeysAndDataKHR(VkPipelineBinaryKeysAndDataKHR const & rhs)
```

AST · строки 150804–150807

```
150805 Инициализирует — : PipelineBinaryKeysAndDataKHR( *reinterpret_cast<PipelineBinaryKeysAndDataKHR const *>( &rhs ) )
150806 Пустое тело функции.
```

<a id="sym-1973962"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::PipelineBinaryKeysAndDataKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150810 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::PipelineBinaryKeysAndDataKHR(ArrayProxyNoTemporaries<const PipelineBinaryKeyKHR> const & pipelineBinaryKeys_,ArrayProxyNoTemporaries<const PipelineBinaryDataKHR> const & pipelineBinaryData_={} )
```

AST · строки 150810–150825

```
150812 Инициализирует — : binaryCount( static_cast<uint32_t>( pipelineBinaryKeys_.size() ) ) , pPipelineBinaryKeys( pipelineBinaryKeys_.data() ) , pPipelineBinaryData( pipelineBinaryData_.data() )
150816 Ветка препроцессора — # ifdef VULKAN_HPP_NO_EXCEPTIONS
150817   Вызывает VULKAN_HPP_ASSERT( pipelineBinaryKeys_.size() == pipelineBinaryData_.size() )
150818   Ветка препроцессора — # else
150819     Если ( pipelineBinaryKeys_.size() != pipelineBinaryData_.size() )
150821       Выбрасывает исключение — throw LogicError( VULKAN_HPP_NAMESPACE_STRING "::PipelineBinaryKeysAndDataKHR::PipelineBinaryKeysAndDataKHR: pipelineBinaryKeys_.size() != pipelineBinaryData_.size()" );
```

<a id="sym-1973963"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150828 · prototype

```
PipelineBinaryKeysAndDataKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator =(PipelineBinaryKeysAndDataKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973964"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150831 · function

```
PipelineBinaryKeysAndDataKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator =(VkPipelineBinaryKeysAndDataKHR const & rhs)
```

Границы Ctags · строки 150831–150835

```
150833 Записывает в *this значение *reinterpret_cast<PipelineBinaryKeysAndDataKHR const *>( &rhs )
150834 Возвращает *this
```

<a id="sym-1973965"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::setBinaryCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150838 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineBinaryKeysAndDataKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::setBinaryCount(uint32_t binaryCount_)
```

Границы Ctags · строки 150838–150842

```
150840 Записывает в binaryCount значение binaryCount_
150841 Возвращает *this
```

<a id="sym-1973966"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::setBinaryCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150844 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineBinaryKeysAndDataKHR && VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::setBinaryCount(uint32_t binaryCount_)
```

Границы Ctags · строки 150844–150848

```
150846 Записывает в binaryCount значение binaryCount_
150847 Возвращает std::move( *this )
```

<a id="sym-1973967"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::setPPipelineBinaryKeys

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150850 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineBinaryKeysAndDataKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::setPPipelineBinaryKeys(const PipelineBinaryKeyKHR * pPipelineBinaryKeys_)
```

Границы Ctags · строки 150850–150854

```
150852 Записывает в pPipelineBinaryKeys значение pPipelineBinaryKeys_
150853 Возвращает *this
```

<a id="sym-1973968"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::setPPipelineBinaryKeys

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150856 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineBinaryKeysAndDataKHR && VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::setPPipelineBinaryKeys(const PipelineBinaryKeyKHR * pPipelineBinaryKeys_)
```

Границы Ctags · строки 150856–150860

```
150858 Записывает в pPipelineBinaryKeys значение pPipelineBinaryKeys_
150859 Возвращает std::move( *this )
```

<a id="sym-1973969"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::setPipelineBinaryKeys

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150863 · function

```
PipelineBinaryKeysAndDataKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::setPipelineBinaryKeys(ArrayProxyNoTemporaries<const PipelineBinaryKeyKHR> const & pipelineBinaryKeys_)
```

Границы Ctags · строки 150863–150868

```
150865 Записывает в binaryCount значение static_cast<uint32_t>( pipelineBinaryKeys_.size() )
150866 Записывает в pPipelineBinaryKeys значение pipelineBinaryKeys_.data()
150867 Возвращает *this
```

<a id="sym-1973970"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::setPPipelineBinaryData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150871 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineBinaryKeysAndDataKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::setPPipelineBinaryData(const PipelineBinaryDataKHR * pPipelineBinaryData_)
```

Границы Ctags · строки 150871–150875

```
150873 Записывает в pPipelineBinaryData значение pPipelineBinaryData_
150874 Возвращает *this
```

<a id="sym-1973971"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::setPPipelineBinaryData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150877 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineBinaryKeysAndDataKHR && VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::setPPipelineBinaryData(const PipelineBinaryDataKHR * pPipelineBinaryData_)
```

Границы Ctags · строки 150877–150881

```
150879 Записывает в pPipelineBinaryData значение pPipelineBinaryData_
150880 Возвращает std::move( *this )
```

<a id="sym-1973972"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::setPipelineBinaryData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150884 · function

```
PipelineBinaryKeysAndDataKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::setPipelineBinaryData(ArrayProxyNoTemporaries<const PipelineBinaryDataKHR> const & pipelineBinaryData_)
```

Границы Ctags · строки 150884–150889

```
150886 Записывает в binaryCount значение static_cast<uint32_t>( pipelineBinaryData_.size() )
150887 Записывает в pPipelineBinaryData значение pipelineBinaryData_.data()
150888 Возвращает *this
```

<a id="sym-1973973"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator VkPipelineBinaryKeysAndDataKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150893 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator VkPipelineBinaryKeysAndDataKHR const&() const
```

Границы Ctags · строки 150893–150896

```
150895 Возвращает *reinterpret_cast<const VkPipelineBinaryKeysAndDataKHR *>( this )
```

<a id="sym-1973974"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator VkPipelineBinaryKeysAndDataKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150898 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator VkPipelineBinaryKeysAndDataKHR&()
```

Границы Ctags · строки 150898–150901

```
150900 Возвращает *reinterpret_cast<VkPipelineBinaryKeysAndDataKHR *>( this )
```

<a id="sym-1973975"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator VkPipelineBinaryKeysAndDataKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150903 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator VkPipelineBinaryKeysAndDataKHR const*() const
```

Границы Ctags · строки 150903–150906

```
150905 Возвращает reinterpret_cast<const VkPipelineBinaryKeysAndDataKHR *>( this )
```

<a id="sym-1973976"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator VkPipelineBinaryKeysAndDataKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150908 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator VkPipelineBinaryKeysAndDataKHR*()
```

Границы Ctags · строки 150908–150911

```
150910 Возвращает reinterpret_cast<VkPipelineBinaryKeysAndDataKHR *>( this )
```

<a id="sym-1973977"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150914 · function

```
std::tuple<uint32_t const &,const PipelineBinaryKeyKHR * const &,const PipelineBinaryDataKHR * const &> VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::reflect() const
```

Возвращает результат std::tie с аргументами  binaryCount, pPipelineBinaryKeys, pPipelineBinaryData . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 150914–150917

```
150916 Возвращает std::tie( binaryCount, pPipelineBinaryKeys, pPipelineBinaryData )
```

<a id="sym-1973978"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150921 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator <=>(PipelineBinaryKeysAndDataKHR const &) const
```

Явное объявление · строки 150921–150921

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973979"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150923 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator ==(PipelineBinaryKeysAndDataKHR const & rhs) const
```

AST · строки 150923–150930

```
150925 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
150926   Возвращает this->reflect() == rhs.reflect()
150927   Ветка препроцессора — # else
150928     Возвращает ( binaryCount == rhs.binaryCount ) && ( pPipelineBinaryKeys == rhs.pPipelineBinaryKeys ) && ( pPipelineBinaryData == rhs.pPipelineBinaryData )
```

<a id="sym-1973980"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150932 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR::operator !=(PipelineBinaryKeysAndDataKHR const & rhs) const
```

AST · строки 150932–150935

```
150934 Возвращает !operator==( rhs )
```

<a id="sym-1973981"></a>

## VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::PipelineCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150961 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::PipelineCreateInfoKHR(void * pNext_=nullptr)
```

Границы Ctags · строки 150961–150961

```
150961 Пустое тело функции.
```

<a id="sym-1973982"></a>

## VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::PipelineCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150963 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::PipelineCreateInfoKHR(PipelineCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973983"></a>

## VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::PipelineCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150965 · function

```
VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::PipelineCreateInfoKHR(VkPipelineCreateInfoKHR const & rhs)
```

AST · строки 150965–150968

```
150966 Инициализирует — : PipelineCreateInfoKHR( *reinterpret_cast<PipelineCreateInfoKHR const *>( &rhs ) )
150967 Пустое тело функции.
```

<a id="sym-1973984"></a>

## VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150970 · prototype

```
PipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator =(PipelineCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973985"></a>

## VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150973 · function

```
PipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator =(VkPipelineCreateInfoKHR const & rhs)
```

Границы Ctags · строки 150973–150977

```
150975 Записывает в *this значение *reinterpret_cast<PipelineCreateInfoKHR const *>( &rhs )
150976 Возвращает *this
```

<a id="sym-1973986"></a>

## VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150980 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineCreateInfoKHR & VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 150980–150984

```
150982 Записывает в pNext значение pNext_
150983 Возвращает *this
```

<a id="sym-1973987"></a>

## VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150986 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineCreateInfoKHR && VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::setPNext(void * pNext_)
```

Границы Ctags · строки 150986–150990

```
150988 Записывает в pNext значение pNext_
150989 Возвращает std::move( *this )
```

<a id="sym-1973988"></a>

## VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator VkPipelineCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150993 · function

```
VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator VkPipelineCreateInfoKHR const&() const
```

Границы Ctags · строки 150993–150996

```
150995 Возвращает *reinterpret_cast<const VkPipelineCreateInfoKHR *>( this )
```

<a id="sym-1973989"></a>

## VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator VkPipelineCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 150998 · function

```
VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator VkPipelineCreateInfoKHR&()
```

Границы Ctags · строки 150998–151001

```
151000 Возвращает *reinterpret_cast<VkPipelineCreateInfoKHR *>( this )
```

<a id="sym-1973990"></a>

## VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator VkPipelineCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 151003 · function

```
VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator VkPipelineCreateInfoKHR const*() const
```

Границы Ctags · строки 151003–151006

```
151005 Возвращает reinterpret_cast<const VkPipelineCreateInfoKHR *>( this )
```

<a id="sym-1973991"></a>

## VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator VkPipelineCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 151008 · function

```
VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator VkPipelineCreateInfoKHR*()
```

Границы Ctags · строки 151008–151011

```
151010 Возвращает reinterpret_cast<VkPipelineCreateInfoKHR *>( this )
```

<a id="sym-1973992"></a>

## VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 151014 · function

```
std::tuple<StructureType const &,void * const &> VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 151014–151017

```
151016 Возвращает std::tie( sType, pNext )
```

<a id="sym-1973993"></a>

## VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 151021 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator <=>(PipelineCreateInfoKHR const &) const
```

Явное объявление · строки 151021–151021

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1973994"></a>

## VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 151023 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator ==(PipelineCreateInfoKHR const & rhs) const
```

AST · строки 151023–151030

```
151025 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
151026   Возвращает this->reflect() == rhs.reflect()
151027   Ветка препроцессора — # else
151028     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext )
```

<a id="sym-1973995"></a>

## VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 151032 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR::operator !=(PipelineCreateInfoKHR const & rhs) const
```

AST · строки 151032–151035

```
151034 Возвращает !operator==( rhs )
```

<a id="sym-1973996"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryCreateInfoKHR::PipelineBinaryCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 151066 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PipelineBinaryCreateInfoKHR::PipelineBinaryCreateInfoKHR(const PipelineBinaryKeysAndDataKHR * pKeysAndDataInfo_={},Pipeline pipeline_={},const PipelineCreateInfoKHR * pPipelineCreateInfo_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 151066–151075

```
151074 Пустое тело функции.
```

<a id="sym-1973997"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryCreateInfoKHR::PipelineBinaryCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 151077 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::PipelineBinaryCreateInfoKHR::PipelineBinaryCreateInfoKHR(PipelineBinaryCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1973998"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryCreateInfoKHR::PipelineBinaryCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 151079 · function

```
VULKAN_HPP_NAMESPACE::PipelineBinaryCreateInfoKHR::PipelineBinaryCreateInfoKHR(VkPipelineBinaryCreateInfoKHR const & rhs)
```

AST · строки 151079–151082

```
151080 Инициализирует — : PipelineBinaryCreateInfoKHR( *reinterpret_cast<PipelineBinaryCreateInfoKHR const *>( &rhs ) )
151081 Пустое тело функции.
```

<a id="sym-1973999"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 151084 · prototype

```
PipelineBinaryCreateInfoKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryCreateInfoKHR::operator =(PipelineBinaryCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1974000"></a>

## VULKAN_HPP_NAMESPACE::PipelineBinaryCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 151087 · function

```
PipelineBinaryCreateInfoKHR & VULKAN_HPP_NAMESPACE::PipelineBinaryCreateInfoKHR::operator =(VkPipelineBinaryCreateInfoKHR const & rhs)
```

Границы Ctags · строки 151087–151091

```
151089 Записывает в *this значение *reinterpret_cast<PipelineBinaryCreateInfoKHR const *>( &rhs )
151090 Возвращает *this
```

