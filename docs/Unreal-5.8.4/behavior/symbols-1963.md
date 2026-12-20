# Записи 1962001–1963000

[По модулям](README.md) · [Предыдущий том](symbols-1962.md) · [Следующий том](symbols-1964.md)

<a id="sym-1962001"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::DisplayPlanePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56090 · function

```
VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::DisplayPlanePropertiesKHR(VkDisplayPlanePropertiesKHR const & rhs)
```

AST · строки 56090–56093

```
56091 Инициализирует — : DisplayPlanePropertiesKHR( *reinterpret_cast<DisplayPlanePropertiesKHR const *>( &rhs ) )
56092 Пустое тело функции.
```

<a id="sym-1962002"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56095 · prototype

```
DisplayPlanePropertiesKHR & VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator =(DisplayPlanePropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962003"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56098 · function

```
DisplayPlanePropertiesKHR & VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator =(VkDisplayPlanePropertiesKHR const & rhs)
```

Границы Ctags · строки 56098–56102

```
56100 Записывает в *this значение *reinterpret_cast<DisplayPlanePropertiesKHR const *>( &rhs )
56101 Возвращает *this
```

<a id="sym-1962004"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator VkDisplayPlanePropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56104 · function

```
VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator VkDisplayPlanePropertiesKHR const&() const
```

Границы Ctags · строки 56104–56107

```
56106 Возвращает *reinterpret_cast<const VkDisplayPlanePropertiesKHR *>( this )
```

<a id="sym-1962005"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator VkDisplayPlanePropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56109 · function

```
VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator VkDisplayPlanePropertiesKHR&()
```

Границы Ctags · строки 56109–56112

```
56111 Возвращает *reinterpret_cast<VkDisplayPlanePropertiesKHR *>( this )
```

<a id="sym-1962006"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator VkDisplayPlanePropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56114 · function

```
VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator VkDisplayPlanePropertiesKHR const*() const
```

Границы Ctags · строки 56114–56117

```
56116 Возвращает reinterpret_cast<const VkDisplayPlanePropertiesKHR *>( this )
```

<a id="sym-1962007"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator VkDisplayPlanePropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56119 · function

```
VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator VkDisplayPlanePropertiesKHR*()
```

Границы Ctags · строки 56119–56122

```
56121 Возвращает reinterpret_cast<VkDisplayPlanePropertiesKHR *>( this )
```

<a id="sym-1962008"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56125 · function

```
std::tuple<DisplayKHR const &,uint32_t const &> VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  currentDisplay, currentStackIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56125–56128

```
56127 Возвращает std::tie( currentDisplay, currentStackIndex )
```

<a id="sym-1962009"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56132 · prototype

```
auto VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator <=>(DisplayPlanePropertiesKHR const &) const
```

Явное объявление · строки 56132–56132

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962010"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56134 · function

```
bool VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator ==(DisplayPlanePropertiesKHR const & rhs) const
```

AST · строки 56134–56141

```
56136 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
56137   Возвращает this->reflect() == rhs.reflect()
56138   Ветка препроцессора — # else
56139     Возвращает ( currentDisplay == rhs.currentDisplay ) && ( currentStackIndex == rhs.currentStackIndex )
```

<a id="sym-1962011"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56143 · function

```
bool VULKAN_HPP_NAMESPACE::DisplayPlanePropertiesKHR::operator !=(DisplayPlanePropertiesKHR const & rhs) const
```

AST · строки 56143–56146

```
56145 Возвращает !operator==( rhs )
```

<a id="sym-1962012"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::DisplayPlaneProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56171 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::DisplayPlaneProperties2KHR(DisplayPlanePropertiesKHR displayPlaneProperties_={},void * pNext_=nullptr)
```

Границы Ctags · строки 56171–56175

```
56174 Пустое тело функции.
```

<a id="sym-1962013"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::DisplayPlaneProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56177 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::DisplayPlaneProperties2KHR(DisplayPlaneProperties2KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962014"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::DisplayPlaneProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56179 · function

```
VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::DisplayPlaneProperties2KHR(VkDisplayPlaneProperties2KHR const & rhs)
```

AST · строки 56179–56182

```
56180 Инициализирует — : DisplayPlaneProperties2KHR( *reinterpret_cast<DisplayPlaneProperties2KHR const *>( &rhs ) )
56181 Пустое тело функции.
```

<a id="sym-1962015"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56184 · prototype

```
DisplayPlaneProperties2KHR & VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator =(DisplayPlaneProperties2KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962016"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56187 · function

```
DisplayPlaneProperties2KHR & VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator =(VkDisplayPlaneProperties2KHR const & rhs)
```

Границы Ctags · строки 56187–56191

```
56189 Записывает в *this значение *reinterpret_cast<DisplayPlaneProperties2KHR const *>( &rhs )
56190 Возвращает *this
```

<a id="sym-1962017"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator VkDisplayPlaneProperties2KHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56193 · function

```
VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator VkDisplayPlaneProperties2KHR const&() const
```

Границы Ctags · строки 56193–56196

```
56195 Возвращает *reinterpret_cast<const VkDisplayPlaneProperties2KHR *>( this )
```

<a id="sym-1962018"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator VkDisplayPlaneProperties2KHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56198 · function

```
VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator VkDisplayPlaneProperties2KHR&()
```

Границы Ctags · строки 56198–56201

```
56200 Возвращает *reinterpret_cast<VkDisplayPlaneProperties2KHR *>( this )
```

<a id="sym-1962019"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator VkDisplayPlaneProperties2KHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56203 · function

```
VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator VkDisplayPlaneProperties2KHR const*() const
```

Границы Ctags · строки 56203–56206

```
56205 Возвращает reinterpret_cast<const VkDisplayPlaneProperties2KHR *>( this )
```

<a id="sym-1962020"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator VkDisplayPlaneProperties2KHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56208 · function

```
VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator VkDisplayPlaneProperties2KHR*()
```

Границы Ctags · строки 56208–56211

```
56210 Возвращает reinterpret_cast<VkDisplayPlaneProperties2KHR *>( this )
```

<a id="sym-1962021"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56214 · function

```
std::tuple<StructureType const &,void * const &,DisplayPlanePropertiesKHR const &> VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, displayPlaneProperties . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56214–56217

```
56216 Возвращает std::tie( sType, pNext, displayPlaneProperties )
```

<a id="sym-1962022"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56221 · prototype

```
auto VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator <=>(DisplayPlaneProperties2KHR const &) const
```

Явное объявление · строки 56221–56221

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962023"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56223 · function

```
bool VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator ==(DisplayPlaneProperties2KHR const & rhs) const
```

AST · строки 56223–56230

```
56225 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
56226   Возвращает this->reflect() == rhs.reflect()
56227   Ветка препроцессора — # else
56228     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( displayPlaneProperties == rhs.displayPlaneProperties )
```

<a id="sym-1962024"></a>

## VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56232 · function

```
bool VULKAN_HPP_NAMESPACE::DisplayPlaneProperties2KHR::operator !=(DisplayPlaneProperties2KHR const & rhs) const
```

AST · строки 56232–56235

```
56234 Возвращает !operator==( rhs )
```

<a id="sym-1962025"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::DisplayPowerInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56267 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::DisplayPowerInfoEXT(DisplayPowerStateEXT powerState_=DisplayPowerStateEXT::eOff,const void * pNext_=nullptr)
```

Границы Ctags · строки 56267–56271

```
56270 Пустое тело функции.
```

<a id="sym-1962026"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::DisplayPowerInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56273 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::DisplayPowerInfoEXT(DisplayPowerInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962027"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::DisplayPowerInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56275 · function

```
VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::DisplayPowerInfoEXT(VkDisplayPowerInfoEXT const & rhs)
```

AST · строки 56275–56277

```
56275 Инициализирует — : DisplayPowerInfoEXT( *reinterpret_cast<DisplayPowerInfoEXT const *>( &rhs ) )
56276 Пустое тело функции.
```

<a id="sym-1962028"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56279 · prototype

```
DisplayPowerInfoEXT & VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator =(DisplayPowerInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962029"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56282 · function

```
DisplayPowerInfoEXT & VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator =(VkDisplayPowerInfoEXT const & rhs)
```

Границы Ctags · строки 56282–56286

```
56284 Записывает в *this значение *reinterpret_cast<DisplayPowerInfoEXT const *>( &rhs )
56285 Возвращает *this
```

<a id="sym-1962030"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56289 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplayPowerInfoEXT & VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 56289–56293

```
56291 Записывает в pNext значение pNext_
56292 Возвращает *this
```

<a id="sym-1962031"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56295 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplayPowerInfoEXT && VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 56295–56299

```
56297 Записывает в pNext значение pNext_
56298 Возвращает std::move( *this )
```

<a id="sym-1962032"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::setPowerState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56301 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplayPowerInfoEXT & VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::setPowerState(DisplayPowerStateEXT powerState_)
```

Границы Ctags · строки 56301–56305

```
56303 Записывает в powerState значение powerState_
56304 Возвращает *this
```

<a id="sym-1962033"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::setPowerState

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56307 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplayPowerInfoEXT && VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::setPowerState(DisplayPowerStateEXT powerState_)
```

Границы Ctags · строки 56307–56311

```
56309 Записывает в powerState значение powerState_
56310 Возвращает std::move( *this )
```

<a id="sym-1962034"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator VkDisplayPowerInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56314 · function

```
VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator VkDisplayPowerInfoEXT const&() const
```

Границы Ctags · строки 56314–56317

```
56316 Возвращает *reinterpret_cast<const VkDisplayPowerInfoEXT *>( this )
```

<a id="sym-1962035"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator VkDisplayPowerInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56319 · function

```
VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator VkDisplayPowerInfoEXT&()
```

Границы Ctags · строки 56319–56322

```
56321 Возвращает *reinterpret_cast<VkDisplayPowerInfoEXT *>( this )
```

<a id="sym-1962036"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator VkDisplayPowerInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56324 · function

```
VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator VkDisplayPowerInfoEXT const*() const
```

Границы Ctags · строки 56324–56327

```
56326 Возвращает reinterpret_cast<const VkDisplayPowerInfoEXT *>( this )
```

<a id="sym-1962037"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator VkDisplayPowerInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56329 · function

```
VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator VkDisplayPowerInfoEXT*()
```

Границы Ctags · строки 56329–56332

```
56331 Возвращает reinterpret_cast<VkDisplayPowerInfoEXT *>( this )
```

<a id="sym-1962038"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56335 · function

```
std::tuple<StructureType const &,const void * const &,DisplayPowerStateEXT const &> VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, powerState . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56335–56338

```
56337 Возвращает std::tie( sType, pNext, powerState )
```

<a id="sym-1962039"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56342 · prototype

```
auto VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator <=>(DisplayPowerInfoEXT const &) const
```

Явное объявление · строки 56342–56342

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962040"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56344 · function

```
bool VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator ==(DisplayPowerInfoEXT const & rhs) const
```

AST · строки 56344–56351

```
56346 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
56347   Возвращает this->reflect() == rhs.reflect()
56348   Ветка препроцессора — # else
56349     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( powerState == rhs.powerState )
```

<a id="sym-1962041"></a>

## VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56353 · function

```
bool VULKAN_HPP_NAMESPACE::DisplayPowerInfoEXT::operator !=(DisplayPowerInfoEXT const & rhs) const
```

AST · строки 56353–56356

```
56355 Возвращает !operator==( rhs )
```

<a id="sym-1962042"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::DisplayPresentInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56389 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::DisplayPresentInfoKHR(Rect2D srcRect_={},Rect2D dstRect_={},Bool32 persistent_={},const void * pNext_=nullptr)
```

AST · строки 56389–56395

```
56390 Инициализирует — : pNext{ pNext_ } , srcRect{ srcRect_ } , dstRect{ dstRect_ } , persistent{ persistent_ }
56394 Пустое тело функции.
```

<a id="sym-1962043"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::DisplayPresentInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56397 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::DisplayPresentInfoKHR(DisplayPresentInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962044"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::DisplayPresentInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56399 · function

```
VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::DisplayPresentInfoKHR(VkDisplayPresentInfoKHR const & rhs)
```

AST · строки 56399–56402

```
56400 Инициализирует — : DisplayPresentInfoKHR( *reinterpret_cast<DisplayPresentInfoKHR const *>( &rhs ) )
56401 Пустое тело функции.
```

<a id="sym-1962045"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56404 · prototype

```
DisplayPresentInfoKHR & VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator =(DisplayPresentInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962046"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56407 · function

```
DisplayPresentInfoKHR & VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator =(VkDisplayPresentInfoKHR const & rhs)
```

Границы Ctags · строки 56407–56411

```
56409 Записывает в *this значение *reinterpret_cast<DisplayPresentInfoKHR const *>( &rhs )
56410 Возвращает *this
```

<a id="sym-1962047"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56414 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplayPresentInfoKHR & VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 56414–56418

```
56416 Записывает в pNext значение pNext_
56417 Возвращает *this
```

<a id="sym-1962048"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56420 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplayPresentInfoKHR && VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 56420–56424

```
56422 Записывает в pNext значение pNext_
56423 Возвращает std::move( *this )
```

<a id="sym-1962049"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::setSrcRect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56426 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplayPresentInfoKHR & VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::setSrcRect(Rect2D const & srcRect_)
```

Границы Ctags · строки 56426–56430

```
56428 Записывает в srcRect значение srcRect_
56429 Возвращает *this
```

<a id="sym-1962050"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::setSrcRect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56432 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplayPresentInfoKHR && VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::setSrcRect(Rect2D const & srcRect_)
```

Границы Ctags · строки 56432–56436

```
56434 Записывает в srcRect значение srcRect_
56435 Возвращает std::move( *this )
```

<a id="sym-1962051"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::setDstRect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56438 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplayPresentInfoKHR & VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::setDstRect(Rect2D const & dstRect_)
```

Границы Ctags · строки 56438–56442

```
56440 Записывает в dstRect значение dstRect_
56441 Возвращает *this
```

<a id="sym-1962052"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::setDstRect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56444 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplayPresentInfoKHR && VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::setDstRect(Rect2D const & dstRect_)
```

Границы Ctags · строки 56444–56448

```
56446 Записывает в dstRect значение dstRect_
56447 Возвращает std::move( *this )
```

<a id="sym-1962053"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::setPersistent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56450 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplayPresentInfoKHR & VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::setPersistent(Bool32 persistent_)
```

Границы Ctags · строки 56450–56454

```
56452 Записывает в persistent значение persistent_
56453 Возвращает *this
```

<a id="sym-1962054"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::setPersistent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56456 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplayPresentInfoKHR && VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::setPersistent(Bool32 persistent_)
```

Границы Ctags · строки 56456–56460

```
56458 Записывает в persistent значение persistent_
56459 Возвращает std::move( *this )
```

<a id="sym-1962055"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator VkDisplayPresentInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56463 · function

```
VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator VkDisplayPresentInfoKHR const&() const
```

Границы Ctags · строки 56463–56466

```
56465 Возвращает *reinterpret_cast<const VkDisplayPresentInfoKHR *>( this )
```

<a id="sym-1962056"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator VkDisplayPresentInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56468 · function

```
VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator VkDisplayPresentInfoKHR&()
```

Границы Ctags · строки 56468–56471

```
56470 Возвращает *reinterpret_cast<VkDisplayPresentInfoKHR *>( this )
```

<a id="sym-1962057"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator VkDisplayPresentInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56473 · function

```
VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator VkDisplayPresentInfoKHR const*() const
```

Границы Ctags · строки 56473–56476

```
56475 Возвращает reinterpret_cast<const VkDisplayPresentInfoKHR *>( this )
```

<a id="sym-1962058"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator VkDisplayPresentInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56478 · function

```
VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator VkDisplayPresentInfoKHR*()
```

Границы Ctags · строки 56478–56481

```
56480 Возвращает reinterpret_cast<VkDisplayPresentInfoKHR *>( this )
```

<a id="sym-1962059"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56484 · function

```
std::tuple<StructureType const &,const void * const &,Rect2D const &,Rect2D const &,Bool32 const &> VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, srcRect, dstRect, persistent . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56484–56487

```
56486 Возвращает std::tie( sType, pNext, srcRect, dstRect, persistent )
```

<a id="sym-1962060"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56491 · prototype

```
auto VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator <=>(DisplayPresentInfoKHR const &) const
```

Явное объявление · строки 56491–56491

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962061"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56493 · function

```
bool VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator ==(DisplayPresentInfoKHR const & rhs) const
```

AST · строки 56493–56500

```
56495 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
56496   Возвращает this->reflect() == rhs.reflect()
56497   Ветка препроцессора — # else
56498     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( srcRect == rhs.srcRect ) && ( dstRect == rhs.dstRect ) && ( persistent == rhs.persistent )
```

<a id="sym-1962062"></a>

## VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56502 · function

```
bool VULKAN_HPP_NAMESPACE::DisplayPresentInfoKHR::operator !=(DisplayPresentInfoKHR const & rhs) const
```

AST · строки 56502–56505

```
56504 Возвращает !operator==( rhs )
```

<a id="sym-1962063"></a>

## VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::DisplayPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56536 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::DisplayPropertiesKHR(DisplayKHR display_={},const char * displayName_={},Extent2D physicalDimensions_={},Extent2D physicalResolution_={},SurfaceTransformFlagsKHR supportedTransforms_={},Bool32 planeReorderPossible_={},Bool32 persistentContent_={} )
```

Границы Ctags · строки 56536–56551

```
56550 Пустое тело функции.
```

<a id="sym-1962064"></a>

## VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::DisplayPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56553 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::DisplayPropertiesKHR(DisplayPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962065"></a>

## VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::DisplayPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56555 · function

```
VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::DisplayPropertiesKHR(VkDisplayPropertiesKHR const & rhs)
```

AST · строки 56555–56558

```
56556 Инициализирует — : DisplayPropertiesKHR( *reinterpret_cast<DisplayPropertiesKHR const *>( &rhs ) )
56557 Пустое тело функции.
```

<a id="sym-1962066"></a>

## VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56560 · prototype

```
DisplayPropertiesKHR & VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator =(DisplayPropertiesKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962067"></a>

## VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56563 · function

```
DisplayPropertiesKHR & VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator =(VkDisplayPropertiesKHR const & rhs)
```

Границы Ctags · строки 56563–56567

```
56565 Записывает в *this значение *reinterpret_cast<DisplayPropertiesKHR const *>( &rhs )
56566 Возвращает *this
```

<a id="sym-1962068"></a>

## VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator VkDisplayPropertiesKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56569 · function

```
VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator VkDisplayPropertiesKHR const&() const
```

Границы Ctags · строки 56569–56572

```
56571 Возвращает *reinterpret_cast<const VkDisplayPropertiesKHR *>( this )
```

<a id="sym-1962069"></a>

## VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator VkDisplayPropertiesKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56574 · function

```
VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator VkDisplayPropertiesKHR&()
```

Границы Ctags · строки 56574–56577

```
56576 Возвращает *reinterpret_cast<VkDisplayPropertiesKHR *>( this )
```

<a id="sym-1962070"></a>

## VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator VkDisplayPropertiesKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56579 · function

```
VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator VkDisplayPropertiesKHR const*() const
```

Границы Ctags · строки 56579–56582

```
56581 Возвращает reinterpret_cast<const VkDisplayPropertiesKHR *>( this )
```

<a id="sym-1962071"></a>

## VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator VkDisplayPropertiesKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56584 · function

```
VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator VkDisplayPropertiesKHR*()
```

Границы Ctags · строки 56584–56587

```
56586 Возвращает reinterpret_cast<VkDisplayPropertiesKHR *>( this )
```

<a id="sym-1962072"></a>

## VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56591 · function

```
VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::reflect() const
```

Возвращает результат std::tie с аргументами  display, displayName, physicalDimensions, physicalResolution, supportedTransforms, planeReorderPossible, persistentContent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56591–56594

```
56593 Возвращает std::tie( display, displayName, physicalDimensions, physicalResolution, supportedTransforms, planeReorderPossible, persistentContent )
```

<a id="sym-1962073"></a>

## VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56598 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator <=>(DisplayPropertiesKHR const & rhs) const
```

AST · строки 56598–56617

```
56600 Если ( auto cmp = display <=> rhs.display; cmp != 0 )
56601   Возвращает cmp
56602 Если ( displayName != rhs.displayName )
56603   Если ( auto cmp = strcmp( displayName, rhs.displayName ); cmp != 0 )
56604     Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
56605 Если ( auto cmp = physicalDimensions <=> rhs.physicalDimensions; cmp != 0 )
56606   Возвращает cmp
56607 Если ( auto cmp = physicalResolution <=> rhs.physicalResolution; cmp != 0 )
56608   Возвращает cmp
56609 Если ( auto cmp = supportedTransforms <=> rhs.supportedTransforms; cmp != 0 )
56610   Возвращает cmp
56611 Если ( auto cmp = planeReorderPossible <=> rhs.planeReorderPossible; cmp != 0 )
56612   Возвращает cmp
56613 Если ( auto cmp = persistentContent <=> rhs.persistentContent; cmp != 0 )
56614   Возвращает cmp
56616 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1962074"></a>

## VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56620 · function

```
bool VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator ==(DisplayPropertiesKHR const & rhs) const
```

AST · строки 56620–56626

```
56622 Возвращает ( display == rhs.display ) && ( ( displayName == rhs.displayName ) || ( strcmp( displayName, rhs.displayName ) == 0 ) ) && ( physicalDimensions == rhs.physicalDimensions ) && ( physicalResolution == rhs.physicalResolution ) && ( supportedTransforms == rhs.supportedTransforms ) && ( planeReorderPossible == rhs.planeReorderPossible ) && ( persistentContent == rhs.persistentContent )
```

<a id="sym-1962075"></a>

## VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56628 · function

```
bool VULKAN_HPP_NAMESPACE::DisplayPropertiesKHR::operator !=(DisplayPropertiesKHR const & rhs) const
```

AST · строки 56628–56631

```
56630 Возвращает !operator==( rhs )
```

<a id="sym-1962076"></a>

## VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::DisplayProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56660 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::DisplayProperties2KHR(DisplayPropertiesKHR displayProperties_={},void * pNext_=nullptr)
```

Границы Ctags · строки 56660–56664

```
56663 Пустое тело функции.
```

<a id="sym-1962077"></a>

## VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::DisplayProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56666 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::DisplayProperties2KHR(DisplayProperties2KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962078"></a>

## VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::DisplayProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56668 · function

```
VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::DisplayProperties2KHR(VkDisplayProperties2KHR const & rhs)
```

AST · строки 56668–56671

```
56669 Инициализирует — : DisplayProperties2KHR( *reinterpret_cast<DisplayProperties2KHR const *>( &rhs ) )
56670 Пустое тело функции.
```

<a id="sym-1962079"></a>

## VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56673 · prototype

```
DisplayProperties2KHR & VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator =(DisplayProperties2KHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962080"></a>

## VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56676 · function

```
DisplayProperties2KHR & VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator =(VkDisplayProperties2KHR const & rhs)
```

Границы Ctags · строки 56676–56680

```
56678 Записывает в *this значение *reinterpret_cast<DisplayProperties2KHR const *>( &rhs )
56679 Возвращает *this
```

<a id="sym-1962081"></a>

## VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator VkDisplayProperties2KHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56682 · function

```
VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator VkDisplayProperties2KHR const&() const
```

Границы Ctags · строки 56682–56685

```
56684 Возвращает *reinterpret_cast<const VkDisplayProperties2KHR *>( this )
```

<a id="sym-1962082"></a>

## VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator VkDisplayProperties2KHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56687 · function

```
VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator VkDisplayProperties2KHR&()
```

Границы Ctags · строки 56687–56690

```
56689 Возвращает *reinterpret_cast<VkDisplayProperties2KHR *>( this )
```

<a id="sym-1962083"></a>

## VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator VkDisplayProperties2KHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56692 · function

```
VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator VkDisplayProperties2KHR const*() const
```

Границы Ctags · строки 56692–56695

```
56694 Возвращает reinterpret_cast<const VkDisplayProperties2KHR *>( this )
```

<a id="sym-1962084"></a>

## VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator VkDisplayProperties2KHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56697 · function

```
VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator VkDisplayProperties2KHR*()
```

Границы Ctags · строки 56697–56700

```
56699 Возвращает reinterpret_cast<VkDisplayProperties2KHR *>( this )
```

<a id="sym-1962085"></a>

## VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56703 · function

```
std::tuple<StructureType const &,void * const &,DisplayPropertiesKHR const &> VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, displayProperties . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56703–56706

```
56705 Возвращает std::tie( sType, pNext, displayProperties )
```

<a id="sym-1962086"></a>

## VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56710 · prototype

```
auto VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator <=>(DisplayProperties2KHR const &) const
```

Явное объявление · строки 56710–56710

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962087"></a>

## VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56712 · function

```
bool VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator ==(DisplayProperties2KHR const & rhs) const
```

AST · строки 56712–56719

```
56714 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
56715   Возвращает this->reflect() == rhs.reflect()
56716   Ветка препроцессора — # else
56717     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( displayProperties == rhs.displayProperties )
```

<a id="sym-1962088"></a>

## VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56721 · function

```
bool VULKAN_HPP_NAMESPACE::DisplayProperties2KHR::operator !=(DisplayProperties2KHR const & rhs) const
```

AST · строки 56721–56724

```
56723 Возвращает !operator==( rhs )
```

<a id="sym-1962089"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::DisplaySurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56756 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::DisplaySurfaceCreateInfoKHR(DisplaySurfaceCreateFlagsKHR flags_={},DisplayModeKHR displayMode_={},uint32_t planeIndex_={},uint32_t planeStackIndex_={},SurfaceTransformFlagBitsKHR transform_=SurfaceTransformFlagBitsKHR::eIdentity,float globalAlpha_={},DisplayPlaneAlphaFlagBitsKHR alphaMode_=DisplayPlaneAlphaFlagBitsKHR::eOpaque,Extent2D imageExtent_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 56756–56775

```
56774 Пустое тело функции.
```

<a id="sym-1962090"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::DisplaySurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56777 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::DisplaySurfaceCreateInfoKHR(DisplaySurfaceCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962091"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::DisplaySurfaceCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56779 · function

```
VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::DisplaySurfaceCreateInfoKHR(VkDisplaySurfaceCreateInfoKHR const & rhs)
```

AST · строки 56779–56782

```
56780 Инициализирует — : DisplaySurfaceCreateInfoKHR( *reinterpret_cast<DisplaySurfaceCreateInfoKHR const *>( &rhs ) )
56781 Пустое тело функции.
```

<a id="sym-1962092"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56784 · prototype

```
DisplaySurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator =(DisplaySurfaceCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962093"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56787 · function

```
DisplaySurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator =(VkDisplaySurfaceCreateInfoKHR const & rhs)
```

Границы Ctags · строки 56787–56791

```
56789 Записывает в *this значение *reinterpret_cast<DisplaySurfaceCreateInfoKHR const *>( &rhs )
56790 Возвращает *this
```

<a id="sym-1962094"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56794 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 56794–56798

```
56796 Записывает в pNext значение pNext_
56797 Возвращает *this
```

<a id="sym-1962095"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56800 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 56800–56804

```
56802 Записывает в pNext значение pNext_
56803 Возвращает std::move( *this )
```

<a id="sym-1962096"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56806 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setFlags(DisplaySurfaceCreateFlagsKHR flags_)
```

Границы Ctags · строки 56806–56810

```
56808 Записывает в flags значение flags_
56809 Возвращает *this
```

<a id="sym-1962097"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56812 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setFlags(DisplaySurfaceCreateFlagsKHR flags_)
```

Границы Ctags · строки 56812–56816

```
56814 Записывает в flags значение flags_
56815 Возвращает std::move( *this )
```

<a id="sym-1962098"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setDisplayMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56818 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setDisplayMode(DisplayModeKHR displayMode_)
```

Границы Ctags · строки 56818–56822

```
56820 Записывает в displayMode значение displayMode_
56821 Возвращает *this
```

<a id="sym-1962099"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setDisplayMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56824 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setDisplayMode(DisplayModeKHR displayMode_)
```

Границы Ctags · строки 56824–56828

```
56826 Записывает в displayMode значение displayMode_
56827 Возвращает std::move( *this )
```

<a id="sym-1962100"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setPlaneIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56830 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setPlaneIndex(uint32_t planeIndex_)
```

Границы Ctags · строки 56830–56834

```
56832 Записывает в planeIndex значение planeIndex_
56833 Возвращает *this
```

<a id="sym-1962101"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setPlaneIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56836 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setPlaneIndex(uint32_t planeIndex_)
```

Границы Ctags · строки 56836–56840

```
56838 Записывает в planeIndex значение planeIndex_
56839 Возвращает std::move( *this )
```

<a id="sym-1962102"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setPlaneStackIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56842 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setPlaneStackIndex(uint32_t planeStackIndex_)
```

Границы Ctags · строки 56842–56846

```
56844 Записывает в planeStackIndex значение planeStackIndex_
56845 Возвращает *this
```

<a id="sym-1962103"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setPlaneStackIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56848 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setPlaneStackIndex(uint32_t planeStackIndex_)
```

Границы Ctags · строки 56848–56852

```
56850 Записывает в planeStackIndex значение planeStackIndex_
56851 Возвращает std::move( *this )
```

<a id="sym-1962104"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setTransform

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56854 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setTransform(SurfaceTransformFlagBitsKHR transform_)
```

Границы Ctags · строки 56854–56858

```
56856 Записывает в transform значение transform_
56857 Возвращает *this
```

<a id="sym-1962105"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setTransform

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56860 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setTransform(SurfaceTransformFlagBitsKHR transform_)
```

Границы Ctags · строки 56860–56864

```
56862 Записывает в transform значение transform_
56863 Возвращает std::move( *this )
```

<a id="sym-1962106"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setGlobalAlpha

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56866 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setGlobalAlpha(float globalAlpha_)
```

Границы Ctags · строки 56866–56870

```
56868 Записывает в globalAlpha значение globalAlpha_
56869 Возвращает *this
```

<a id="sym-1962107"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setGlobalAlpha

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56872 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setGlobalAlpha(float globalAlpha_)
```

Границы Ctags · строки 56872–56876

```
56874 Записывает в globalAlpha значение globalAlpha_
56875 Возвращает std::move( *this )
```

<a id="sym-1962108"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setAlphaMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56878 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setAlphaMode(DisplayPlaneAlphaFlagBitsKHR alphaMode_)
```

Границы Ctags · строки 56878–56882

```
56880 Записывает в alphaMode значение alphaMode_
56881 Возвращает *this
```

<a id="sym-1962109"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setAlphaMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56884 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setAlphaMode(DisplayPlaneAlphaFlagBitsKHR alphaMode_)
```

Границы Ctags · строки 56884–56888

```
56886 Записывает в alphaMode значение alphaMode_
56887 Возвращает std::move( *this )
```

<a id="sym-1962110"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setImageExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56890 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR & VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setImageExtent(Extent2D const & imageExtent_)
```

Границы Ctags · строки 56890–56894

```
56892 Записывает в imageExtent значение imageExtent_
56893 Возвращает *this
```

<a id="sym-1962111"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setImageExtent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56896 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceCreateInfoKHR && VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::setImageExtent(Extent2D const & imageExtent_)
```

Границы Ctags · строки 56896–56900

```
56898 Записывает в imageExtent значение imageExtent_
56899 Возвращает std::move( *this )
```

<a id="sym-1962112"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator VkDisplaySurfaceCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56903 · function

```
VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator VkDisplaySurfaceCreateInfoKHR const&() const
```

Границы Ctags · строки 56903–56906

```
56905 Возвращает *reinterpret_cast<const VkDisplaySurfaceCreateInfoKHR *>( this )
```

<a id="sym-1962113"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator VkDisplaySurfaceCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56908 · function

```
VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator VkDisplaySurfaceCreateInfoKHR&()
```

Границы Ctags · строки 56908–56911

```
56910 Возвращает *reinterpret_cast<VkDisplaySurfaceCreateInfoKHR *>( this )
```

<a id="sym-1962114"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator VkDisplaySurfaceCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56913 · function

```
VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator VkDisplaySurfaceCreateInfoKHR const*() const
```

Границы Ctags · строки 56913–56916

```
56915 Возвращает reinterpret_cast<const VkDisplaySurfaceCreateInfoKHR *>( this )
```

<a id="sym-1962115"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator VkDisplaySurfaceCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56918 · function

```
VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator VkDisplaySurfaceCreateInfoKHR*()
```

Границы Ctags · строки 56918–56921

```
56920 Возвращает reinterpret_cast<VkDisplaySurfaceCreateInfoKHR *>( this )
```

<a id="sym-1962116"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56934 · function

```
VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, displayMode, planeIndex, planeStackIndex, transform, globalAlpha, alphaMode, imageExtent . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56934–56937

```
56936 Возвращает std::tie( sType, pNext, flags, displayMode, planeIndex, planeStackIndex, transform, globalAlpha, alphaMode, imageExtent )
```

<a id="sym-1962117"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56941 · prototype

```
auto VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator <=>(DisplaySurfaceCreateInfoKHR const &) const
```

Явное объявление · строки 56941–56941

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962118"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56943 · function

```
bool VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator ==(DisplaySurfaceCreateInfoKHR const & rhs) const
```

AST · строки 56943–56952

```
56945 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
56946   Возвращает this->reflect() == rhs.reflect()
56947   Ветка препроцессора — # else
56948     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( displayMode == rhs.displayMode ) && ( planeIndex == rhs.planeIndex ) && ( planeStackIndex == rhs.planeStackIndex ) && ( transform == rhs.transform ) && ( globalAlpha == rhs.globalAlpha ) && ( alphaMode == rhs.alphaMode ) && ( imageExtent == rhs.imageExtent )
```

<a id="sym-1962119"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56954 · function

```
bool VULKAN_HPP_NAMESPACE::DisplaySurfaceCreateInfoKHR::operator !=(DisplaySurfaceCreateInfoKHR const & rhs) const
```

AST · строки 56954–56957

```
56956 Возвращает !operator==( rhs )
```

<a id="sym-1962120"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::DisplaySurfaceStereoCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 56997 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::DisplaySurfaceStereoCreateInfoNV(DisplaySurfaceStereoTypeNV stereoType_=DisplaySurfaceStereoTypeNV::eNone,const void * pNext_=nullptr)
```

Границы Ctags · строки 56997–57002

```
57001 Пустое тело функции.
```

<a id="sym-1962121"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::DisplaySurfaceStereoCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57004 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::DisplaySurfaceStereoCreateInfoNV(DisplaySurfaceStereoCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962122"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::DisplaySurfaceStereoCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57006 · function

```
VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::DisplaySurfaceStereoCreateInfoNV(VkDisplaySurfaceStereoCreateInfoNV const & rhs)
```

AST · строки 57006–57009

```
57007 Инициализирует — : DisplaySurfaceStereoCreateInfoNV( *reinterpret_cast<DisplaySurfaceStereoCreateInfoNV const *>( &rhs ) )
57008 Пустое тело функции.
```

<a id="sym-1962123"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57011 · prototype

```
DisplaySurfaceStereoCreateInfoNV & VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator =(DisplaySurfaceStereoCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962124"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57014 · function

```
DisplaySurfaceStereoCreateInfoNV & VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator =(VkDisplaySurfaceStereoCreateInfoNV const & rhs)
```

Границы Ctags · строки 57014–57018

```
57016 Записывает в *this значение *reinterpret_cast<DisplaySurfaceStereoCreateInfoNV const *>( &rhs )
57017 Возвращает *this
```

<a id="sym-1962125"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57021 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceStereoCreateInfoNV & VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 57021–57025

```
57023 Записывает в pNext значение pNext_
57024 Возвращает *this
```

<a id="sym-1962126"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57027 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceStereoCreateInfoNV && VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 57027–57031

```
57029 Записывает в pNext значение pNext_
57030 Возвращает std::move( *this )
```

<a id="sym-1962127"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::setStereoType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57033 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceStereoCreateInfoNV & VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::setStereoType(DisplaySurfaceStereoTypeNV stereoType_)
```

Границы Ctags · строки 57033–57037

```
57035 Записывает в stereoType значение stereoType_
57036 Возвращает *this
```

<a id="sym-1962128"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::setStereoType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57039 · function

```
VULKAN_HPP_CONSTEXPR_14 DisplaySurfaceStereoCreateInfoNV && VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::setStereoType(DisplaySurfaceStereoTypeNV stereoType_)
```

Границы Ctags · строки 57039–57043

```
57041 Записывает в stereoType значение stereoType_
57042 Возвращает std::move( *this )
```

<a id="sym-1962129"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator VkDisplaySurfaceStereoCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57046 · function

```
VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator VkDisplaySurfaceStereoCreateInfoNV const&() const
```

Границы Ctags · строки 57046–57049

```
57048 Возвращает *reinterpret_cast<const VkDisplaySurfaceStereoCreateInfoNV *>( this )
```

<a id="sym-1962130"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator VkDisplaySurfaceStereoCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57051 · function

```
VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator VkDisplaySurfaceStereoCreateInfoNV&()
```

Границы Ctags · строки 57051–57054

```
57053 Возвращает *reinterpret_cast<VkDisplaySurfaceStereoCreateInfoNV *>( this )
```

<a id="sym-1962131"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator VkDisplaySurfaceStereoCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57056 · function

```
VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator VkDisplaySurfaceStereoCreateInfoNV const*() const
```

Границы Ctags · строки 57056–57059

```
57058 Возвращает reinterpret_cast<const VkDisplaySurfaceStereoCreateInfoNV *>( this )
```

<a id="sym-1962132"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator VkDisplaySurfaceStereoCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57061 · function

```
VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator VkDisplaySurfaceStereoCreateInfoNV*()
```

Границы Ctags · строки 57061–57064

```
57063 Возвращает reinterpret_cast<VkDisplaySurfaceStereoCreateInfoNV *>( this )
```

<a id="sym-1962133"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57067 · function

```
std::tuple<StructureType const &,const void * const &,DisplaySurfaceStereoTypeNV const &> VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, stereoType . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57067–57070

```
57069 Возвращает std::tie( sType, pNext, stereoType )
```

<a id="sym-1962134"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57074 · prototype

```
auto VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator <=>(DisplaySurfaceStereoCreateInfoNV const &) const
```

Явное объявление · строки 57074–57074

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962135"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57076 · function

```
bool VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator ==(DisplaySurfaceStereoCreateInfoNV const & rhs) const
```

AST · строки 57076–57083

```
57078 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
57079   Возвращает this->reflect() == rhs.reflect()
57080   Ветка препроцессора — # else
57081     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( stereoType == rhs.stereoType )
```

<a id="sym-1962136"></a>

## VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57085 · function

```
bool VULKAN_HPP_NAMESPACE::DisplaySurfaceStereoCreateInfoNV::operator !=(DisplaySurfaceStereoCreateInfoNV const & rhs) const
```

AST · строки 57085–57088

```
57087 Возвращает !operator==( rhs )
```

<a id="sym-1962137"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::DrawIndexedIndirectCommand

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57117 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::DrawIndexedIndirectCommand(uint32_t indexCount_={},uint32_t instanceCount_={},uint32_t firstIndex_={},int32_t vertexOffset_={},uint32_t firstInstance_={} )
```

Границы Ctags · строки 57117–57128

```
57127 Пустое тело функции.
```

<a id="sym-1962138"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::DrawIndexedIndirectCommand

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57130 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::DrawIndexedIndirectCommand(DrawIndexedIndirectCommand const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962139"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::DrawIndexedIndirectCommand

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57132 · function

```
VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::DrawIndexedIndirectCommand(VkDrawIndexedIndirectCommand const & rhs)
```

AST · строки 57132–57135

```
57133 Инициализирует — : DrawIndexedIndirectCommand( *reinterpret_cast<DrawIndexedIndirectCommand const *>( &rhs ) )
57134 Пустое тело функции.
```

<a id="sym-1962140"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57137 · prototype

```
DrawIndexedIndirectCommand & VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator =(DrawIndexedIndirectCommand const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962141"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57140 · function

```
DrawIndexedIndirectCommand & VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator =(VkDrawIndexedIndirectCommand const & rhs)
```

Границы Ctags · строки 57140–57144

```
57142 Записывает в *this значение *reinterpret_cast<DrawIndexedIndirectCommand const *>( &rhs )
57143 Возвращает *this
```

<a id="sym-1962142"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57147 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndexedIndirectCommand & VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setIndexCount(uint32_t indexCount_)
```

Границы Ctags · строки 57147–57151

```
57149 Записывает в indexCount значение indexCount_
57150 Возвращает *this
```

<a id="sym-1962143"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setIndexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57153 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndexedIndirectCommand && VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setIndexCount(uint32_t indexCount_)
```

Границы Ctags · строки 57153–57157

```
57155 Записывает в indexCount значение indexCount_
57156 Возвращает std::move( *this )
```

<a id="sym-1962144"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setInstanceCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57159 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndexedIndirectCommand & VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setInstanceCount(uint32_t instanceCount_)
```

Границы Ctags · строки 57159–57163

```
57161 Записывает в instanceCount значение instanceCount_
57162 Возвращает *this
```

<a id="sym-1962145"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setInstanceCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57165 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndexedIndirectCommand && VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setInstanceCount(uint32_t instanceCount_)
```

Границы Ctags · строки 57165–57169

```
57167 Записывает в instanceCount значение instanceCount_
57168 Возвращает std::move( *this )
```

<a id="sym-1962146"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setFirstIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57171 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndexedIndirectCommand & VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setFirstIndex(uint32_t firstIndex_)
```

Границы Ctags · строки 57171–57175

```
57173 Записывает в firstIndex значение firstIndex_
57174 Возвращает *this
```

<a id="sym-1962147"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setFirstIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57177 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndexedIndirectCommand && VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setFirstIndex(uint32_t firstIndex_)
```

Границы Ctags · строки 57177–57181

```
57179 Записывает в firstIndex значение firstIndex_
57180 Возвращает std::move( *this )
```

<a id="sym-1962148"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setVertexOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57183 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndexedIndirectCommand & VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setVertexOffset(int32_t vertexOffset_)
```

Границы Ctags · строки 57183–57187

```
57185 Записывает в vertexOffset значение vertexOffset_
57186 Возвращает *this
```

<a id="sym-1962149"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setVertexOffset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57189 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndexedIndirectCommand && VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setVertexOffset(int32_t vertexOffset_)
```

Границы Ctags · строки 57189–57193

```
57191 Записывает в vertexOffset значение vertexOffset_
57192 Возвращает std::move( *this )
```

<a id="sym-1962150"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setFirstInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57195 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndexedIndirectCommand & VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setFirstInstance(uint32_t firstInstance_)
```

Границы Ctags · строки 57195–57199

```
57197 Записывает в firstInstance значение firstInstance_
57198 Возвращает *this
```

<a id="sym-1962151"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setFirstInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57201 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndexedIndirectCommand && VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::setFirstInstance(uint32_t firstInstance_)
```

Границы Ctags · строки 57201–57205

```
57203 Записывает в firstInstance значение firstInstance_
57204 Возвращает std::move( *this )
```

<a id="sym-1962152"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator VkDrawIndexedIndirectCommand const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57208 · function

```
VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator VkDrawIndexedIndirectCommand const&() const
```

Границы Ctags · строки 57208–57211

```
57210 Возвращает *reinterpret_cast<const VkDrawIndexedIndirectCommand *>( this )
```

<a id="sym-1962153"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator VkDrawIndexedIndirectCommand&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57213 · function

```
VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator VkDrawIndexedIndirectCommand&()
```

Границы Ctags · строки 57213–57216

```
57215 Возвращает *reinterpret_cast<VkDrawIndexedIndirectCommand *>( this )
```

<a id="sym-1962154"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator VkDrawIndexedIndirectCommand const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57218 · function

```
VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator VkDrawIndexedIndirectCommand const*() const
```

Границы Ctags · строки 57218–57221

```
57220 Возвращает reinterpret_cast<const VkDrawIndexedIndirectCommand *>( this )
```

<a id="sym-1962155"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator VkDrawIndexedIndirectCommand*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57223 · function

```
VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator VkDrawIndexedIndirectCommand*()
```

Границы Ctags · строки 57223–57226

```
57225 Возвращает reinterpret_cast<VkDrawIndexedIndirectCommand *>( this )
```

<a id="sym-1962156"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57229 · function

```
std::tuple<uint32_t const &,uint32_t const &,uint32_t const &,int32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::reflect() const
```

Возвращает результат std::tie с аргументами  indexCount, instanceCount, firstIndex, vertexOffset, firstInstance . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57229–57232

```
57231 Возвращает std::tie( indexCount, instanceCount, firstIndex, vertexOffset, firstInstance )
```

<a id="sym-1962157"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57236 · prototype

```
auto VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator <=>(DrawIndexedIndirectCommand const &) const
```

Явное объявление · строки 57236–57236

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962158"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57238 · function

```
bool VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator ==(DrawIndexedIndirectCommand const & rhs) const
```

AST · строки 57238–57246

```
57240 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
57241   Возвращает this->reflect() == rhs.reflect()
57242   Ветка препроцессора — # else
57243     Возвращает ( indexCount == rhs.indexCount ) && ( instanceCount == rhs.instanceCount ) && ( firstIndex == rhs.firstIndex ) && ( vertexOffset == rhs.vertexOffset ) && ( firstInstance == rhs.firstInstance )
```

<a id="sym-1962159"></a>

## VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57248 · function

```
bool VULKAN_HPP_NAMESPACE::DrawIndexedIndirectCommand::operator !=(DrawIndexedIndirectCommand const & rhs) const
```

AST · строки 57248–57251

```
57250 Возвращает !operator==( rhs )
```

<a id="sym-1962160"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::DrawIndirectCommand

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57276 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrawIndirectCommand::DrawIndirectCommand(uint32_t vertexCount_={},uint32_t instanceCount_={},uint32_t firstVertex_={},uint32_t firstInstance_={} )
```

Границы Ctags · строки 57276–57285

```
57284 Пустое тело функции.
```

<a id="sym-1962161"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::DrawIndirectCommand

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57287 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrawIndirectCommand::DrawIndirectCommand(DrawIndirectCommand const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962162"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::DrawIndirectCommand

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57289 · function

```
VULKAN_HPP_NAMESPACE::DrawIndirectCommand::DrawIndirectCommand(VkDrawIndirectCommand const & rhs)
```

AST · строки 57289–57291

```
57289 Инициализирует — : DrawIndirectCommand( *reinterpret_cast<DrawIndirectCommand const *>( &rhs ) )
57290 Пустое тело функции.
```

<a id="sym-1962163"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57293 · prototype

```
DrawIndirectCommand & VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator =(DrawIndirectCommand const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962164"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57296 · function

```
DrawIndirectCommand & VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator =(VkDrawIndirectCommand const & rhs)
```

Границы Ctags · строки 57296–57300

```
57298 Записывает в *this значение *reinterpret_cast<DrawIndirectCommand const *>( &rhs )
57299 Возвращает *this
```

<a id="sym-1962165"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::setVertexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57303 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndirectCommand & VULKAN_HPP_NAMESPACE::DrawIndirectCommand::setVertexCount(uint32_t vertexCount_)
```

Границы Ctags · строки 57303–57307

```
57305 Записывает в vertexCount значение vertexCount_
57306 Возвращает *this
```

<a id="sym-1962166"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::setVertexCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57309 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndirectCommand && VULKAN_HPP_NAMESPACE::DrawIndirectCommand::setVertexCount(uint32_t vertexCount_)
```

Границы Ctags · строки 57309–57313

```
57311 Записывает в vertexCount значение vertexCount_
57312 Возвращает std::move( *this )
```

<a id="sym-1962167"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::setInstanceCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57315 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndirectCommand & VULKAN_HPP_NAMESPACE::DrawIndirectCommand::setInstanceCount(uint32_t instanceCount_)
```

Границы Ctags · строки 57315–57319

```
57317 Записывает в instanceCount значение instanceCount_
57318 Возвращает *this
```

<a id="sym-1962168"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::setInstanceCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57321 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndirectCommand && VULKAN_HPP_NAMESPACE::DrawIndirectCommand::setInstanceCount(uint32_t instanceCount_)
```

Границы Ctags · строки 57321–57325

```
57323 Записывает в instanceCount значение instanceCount_
57324 Возвращает std::move( *this )
```

<a id="sym-1962169"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::setFirstVertex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57327 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndirectCommand & VULKAN_HPP_NAMESPACE::DrawIndirectCommand::setFirstVertex(uint32_t firstVertex_)
```

Границы Ctags · строки 57327–57331

```
57329 Записывает в firstVertex значение firstVertex_
57330 Возвращает *this
```

<a id="sym-1962170"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::setFirstVertex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57333 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndirectCommand && VULKAN_HPP_NAMESPACE::DrawIndirectCommand::setFirstVertex(uint32_t firstVertex_)
```

Границы Ctags · строки 57333–57337

```
57335 Записывает в firstVertex значение firstVertex_
57336 Возвращает std::move( *this )
```

<a id="sym-1962171"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::setFirstInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57339 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndirectCommand & VULKAN_HPP_NAMESPACE::DrawIndirectCommand::setFirstInstance(uint32_t firstInstance_)
```

Границы Ctags · строки 57339–57343

```
57341 Записывает в firstInstance значение firstInstance_
57342 Возвращает *this
```

<a id="sym-1962172"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::setFirstInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57345 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndirectCommand && VULKAN_HPP_NAMESPACE::DrawIndirectCommand::setFirstInstance(uint32_t firstInstance_)
```

Границы Ctags · строки 57345–57349

```
57347 Записывает в firstInstance значение firstInstance_
57348 Возвращает std::move( *this )
```

<a id="sym-1962173"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator VkDrawIndirectCommand const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57352 · function

```
VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator VkDrawIndirectCommand const&() const
```

Границы Ctags · строки 57352–57355

```
57354 Возвращает *reinterpret_cast<const VkDrawIndirectCommand *>( this )
```

<a id="sym-1962174"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator VkDrawIndirectCommand&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57357 · function

```
VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator VkDrawIndirectCommand&()
```

Границы Ctags · строки 57357–57360

```
57359 Возвращает *reinterpret_cast<VkDrawIndirectCommand *>( this )
```

<a id="sym-1962175"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator VkDrawIndirectCommand const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57362 · function

```
VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator VkDrawIndirectCommand const*() const
```

Границы Ctags · строки 57362–57365

```
57364 Возвращает reinterpret_cast<const VkDrawIndirectCommand *>( this )
```

<a id="sym-1962176"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator VkDrawIndirectCommand*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57367 · function

```
VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator VkDrawIndirectCommand*()
```

Границы Ctags · строки 57367–57370

```
57369 Возвращает reinterpret_cast<VkDrawIndirectCommand *>( this )
```

<a id="sym-1962177"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57373 · function

```
std::tuple<uint32_t const &,uint32_t const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::DrawIndirectCommand::reflect() const
```

Возвращает результат std::tie с аргументами  vertexCount, instanceCount, firstVertex, firstInstance . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57373–57376

```
57375 Возвращает std::tie( vertexCount, instanceCount, firstVertex, firstInstance )
```

<a id="sym-1962178"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57380 · prototype

```
auto VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator <=>(DrawIndirectCommand const &) const
```

Явное объявление · строки 57380–57380

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962179"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57382 · function

```
bool VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator ==(DrawIndirectCommand const & rhs) const
```

AST · строки 57382–57390

```
57384 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
57385   Возвращает this->reflect() == rhs.reflect()
57386   Ветка препроцессора — # else
57387     Возвращает ( vertexCount == rhs.vertexCount ) && ( instanceCount == rhs.instanceCount ) && ( firstVertex == rhs.firstVertex ) && ( firstInstance == rhs.firstInstance )
```

<a id="sym-1962180"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57392 · function

```
bool VULKAN_HPP_NAMESPACE::DrawIndirectCommand::operator !=(DrawIndirectCommand const & rhs) const
```

AST · строки 57392–57395

```
57394 Возвращает !operator==( rhs )
```

<a id="sym-1962181"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::DrawIndirectCountIndirectCommandEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57421 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::DrawIndirectCountIndirectCommandEXT(DeviceAddress bufferAddress_={},uint32_t stride_={},uint32_t commandCount_={} )
```

AST · строки 57421–57426

```
57422 Инициализирует — : bufferAddress{ bufferAddress_ } , stride{ stride_ } , commandCount{ commandCount_ }
57425 Пустое тело функции.
```

<a id="sym-1962182"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::DrawIndirectCountIndirectCommandEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57428 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::DrawIndirectCountIndirectCommandEXT(DrawIndirectCountIndirectCommandEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962183"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::DrawIndirectCountIndirectCommandEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57430 · function

```
VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::DrawIndirectCountIndirectCommandEXT(VkDrawIndirectCountIndirectCommandEXT const & rhs)
```

AST · строки 57430–57433

```
57431 Инициализирует — : DrawIndirectCountIndirectCommandEXT( *reinterpret_cast<DrawIndirectCountIndirectCommandEXT const *>( &rhs ) )
57432 Пустое тело функции.
```

<a id="sym-1962184"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57435 · prototype

```
DrawIndirectCountIndirectCommandEXT & VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator =(DrawIndirectCountIndirectCommandEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962185"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57438 · function

```
DrawIndirectCountIndirectCommandEXT & VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator =(VkDrawIndirectCountIndirectCommandEXT const & rhs)
```

Границы Ctags · строки 57438–57442

```
57440 Записывает в *this значение *reinterpret_cast<DrawIndirectCountIndirectCommandEXT const *>( &rhs )
57441 Возвращает *this
```

<a id="sym-1962186"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::setBufferAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57445 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndirectCountIndirectCommandEXT & VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::setBufferAddress(DeviceAddress bufferAddress_)
```

Границы Ctags · строки 57445–57449

```
57447 Записывает в bufferAddress значение bufferAddress_
57448 Возвращает *this
```

<a id="sym-1962187"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::setBufferAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57451 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndirectCountIndirectCommandEXT && VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::setBufferAddress(DeviceAddress bufferAddress_)
```

Границы Ctags · строки 57451–57455

```
57453 Записывает в bufferAddress значение bufferAddress_
57454 Возвращает std::move( *this )
```

<a id="sym-1962188"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::setStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57457 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndirectCountIndirectCommandEXT & VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::setStride(uint32_t stride_)
```

Границы Ctags · строки 57457–57461

```
57459 Записывает в stride значение stride_
57460 Возвращает *this
```

<a id="sym-1962189"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::setStride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57463 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndirectCountIndirectCommandEXT && VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::setStride(uint32_t stride_)
```

Границы Ctags · строки 57463–57467

```
57465 Записывает в stride значение stride_
57466 Возвращает std::move( *this )
```

<a id="sym-1962190"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::setCommandCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57469 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndirectCountIndirectCommandEXT & VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::setCommandCount(uint32_t commandCount_)
```

Границы Ctags · строки 57469–57473

```
57471 Записывает в commandCount значение commandCount_
57472 Возвращает *this
```

<a id="sym-1962191"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::setCommandCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57475 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawIndirectCountIndirectCommandEXT && VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::setCommandCount(uint32_t commandCount_)
```

Границы Ctags · строки 57475–57479

```
57477 Записывает в commandCount значение commandCount_
57478 Возвращает std::move( *this )
```

<a id="sym-1962192"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator VkDrawIndirectCountIndirectCommandEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57482 · function

```
VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator VkDrawIndirectCountIndirectCommandEXT const&() const
```

Границы Ctags · строки 57482–57485

```
57484 Возвращает *reinterpret_cast<const VkDrawIndirectCountIndirectCommandEXT *>( this )
```

<a id="sym-1962193"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator VkDrawIndirectCountIndirectCommandEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57487 · function

```
VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator VkDrawIndirectCountIndirectCommandEXT&()
```

Границы Ctags · строки 57487–57490

```
57489 Возвращает *reinterpret_cast<VkDrawIndirectCountIndirectCommandEXT *>( this )
```

<a id="sym-1962194"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator VkDrawIndirectCountIndirectCommandEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57492 · function

```
VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator VkDrawIndirectCountIndirectCommandEXT const*() const
```

Границы Ctags · строки 57492–57495

```
57494 Возвращает reinterpret_cast<const VkDrawIndirectCountIndirectCommandEXT *>( this )
```

<a id="sym-1962195"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator VkDrawIndirectCountIndirectCommandEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57497 · function

```
VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator VkDrawIndirectCountIndirectCommandEXT*()
```

Границы Ctags · строки 57497–57500

```
57499 Возвращает reinterpret_cast<VkDrawIndirectCountIndirectCommandEXT *>( this )
```

<a id="sym-1962196"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57503 · function

```
std::tuple<DeviceAddress const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::reflect() const
```

Возвращает результат std::tie с аргументами  bufferAddress, stride, commandCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57503–57506

```
57505 Возвращает std::tie( bufferAddress, stride, commandCount )
```

<a id="sym-1962197"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57510 · prototype

```
auto VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator <=>(DrawIndirectCountIndirectCommandEXT const &) const
```

Явное объявление · строки 57510–57510

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962198"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57512 · function

```
bool VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator ==(DrawIndirectCountIndirectCommandEXT const & rhs) const
```

AST · строки 57512–57519

```
57514 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
57515   Возвращает this->reflect() == rhs.reflect()
57516   Ветка препроцессора — # else
57517     Возвращает ( bufferAddress == rhs.bufferAddress ) && ( stride == rhs.stride ) && ( commandCount == rhs.commandCount )
```

<a id="sym-1962199"></a>

## VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57521 · function

```
bool VULKAN_HPP_NAMESPACE::DrawIndirectCountIndirectCommandEXT::operator !=(DrawIndirectCountIndirectCommandEXT const & rhs) const
```

AST · строки 57521–57524

```
57523 Возвращает !operator==( rhs )
```

<a id="sym-1962200"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::DrawMeshTasksIndirectCommandEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57549 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::DrawMeshTasksIndirectCommandEXT(uint32_t groupCountX_={},uint32_t groupCountY_={},uint32_t groupCountZ_={} )
```

AST · строки 57549–57554

```
57550 Инициализирует — : groupCountX{ groupCountX_ } , groupCountY{ groupCountY_ } , groupCountZ{ groupCountZ_ }
57553 Пустое тело функции.
```

<a id="sym-1962201"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::DrawMeshTasksIndirectCommandEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57556 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::DrawMeshTasksIndirectCommandEXT(DrawMeshTasksIndirectCommandEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962202"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::DrawMeshTasksIndirectCommandEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57558 · function

```
VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::DrawMeshTasksIndirectCommandEXT(VkDrawMeshTasksIndirectCommandEXT const & rhs)
```

AST · строки 57558–57561

```
57559 Инициализирует — : DrawMeshTasksIndirectCommandEXT( *reinterpret_cast<DrawMeshTasksIndirectCommandEXT const *>( &rhs ) )
57560 Пустое тело функции.
```

<a id="sym-1962203"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57563 · prototype

```
DrawMeshTasksIndirectCommandEXT & VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator =(DrawMeshTasksIndirectCommandEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962204"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57566 · function

```
DrawMeshTasksIndirectCommandEXT & VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator =(VkDrawMeshTasksIndirectCommandEXT const & rhs)
```

Границы Ctags · строки 57566–57570

```
57568 Записывает в *this значение *reinterpret_cast<DrawMeshTasksIndirectCommandEXT const *>( &rhs )
57569 Возвращает *this
```

<a id="sym-1962205"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::setGroupCountX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57573 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawMeshTasksIndirectCommandEXT & VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::setGroupCountX(uint32_t groupCountX_)
```

Границы Ctags · строки 57573–57577

```
57575 Записывает в groupCountX значение groupCountX_
57576 Возвращает *this
```

<a id="sym-1962206"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::setGroupCountX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57579 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawMeshTasksIndirectCommandEXT && VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::setGroupCountX(uint32_t groupCountX_)
```

Границы Ctags · строки 57579–57583

```
57581 Записывает в groupCountX значение groupCountX_
57582 Возвращает std::move( *this )
```

<a id="sym-1962207"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::setGroupCountY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57585 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawMeshTasksIndirectCommandEXT & VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::setGroupCountY(uint32_t groupCountY_)
```

Границы Ctags · строки 57585–57589

```
57587 Записывает в groupCountY значение groupCountY_
57588 Возвращает *this
```

<a id="sym-1962208"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::setGroupCountY

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57591 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawMeshTasksIndirectCommandEXT && VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::setGroupCountY(uint32_t groupCountY_)
```

Границы Ctags · строки 57591–57595

```
57593 Записывает в groupCountY значение groupCountY_
57594 Возвращает std::move( *this )
```

<a id="sym-1962209"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::setGroupCountZ

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57597 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawMeshTasksIndirectCommandEXT & VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::setGroupCountZ(uint32_t groupCountZ_)
```

Границы Ctags · строки 57597–57601

```
57599 Записывает в groupCountZ значение groupCountZ_
57600 Возвращает *this
```

<a id="sym-1962210"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::setGroupCountZ

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57603 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawMeshTasksIndirectCommandEXT && VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::setGroupCountZ(uint32_t groupCountZ_)
```

Границы Ctags · строки 57603–57607

```
57605 Записывает в groupCountZ значение groupCountZ_
57606 Возвращает std::move( *this )
```

<a id="sym-1962211"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator VkDrawMeshTasksIndirectCommandEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57610 · function

```
VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator VkDrawMeshTasksIndirectCommandEXT const&() const
```

Границы Ctags · строки 57610–57613

```
57612 Возвращает *reinterpret_cast<const VkDrawMeshTasksIndirectCommandEXT *>( this )
```

<a id="sym-1962212"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator VkDrawMeshTasksIndirectCommandEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57615 · function

```
VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator VkDrawMeshTasksIndirectCommandEXT&()
```

Границы Ctags · строки 57615–57618

```
57617 Возвращает *reinterpret_cast<VkDrawMeshTasksIndirectCommandEXT *>( this )
```

<a id="sym-1962213"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator VkDrawMeshTasksIndirectCommandEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57620 · function

```
VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator VkDrawMeshTasksIndirectCommandEXT const*() const
```

Границы Ctags · строки 57620–57623

```
57622 Возвращает reinterpret_cast<const VkDrawMeshTasksIndirectCommandEXT *>( this )
```

<a id="sym-1962214"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator VkDrawMeshTasksIndirectCommandEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57625 · function

```
VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator VkDrawMeshTasksIndirectCommandEXT*()
```

Границы Ctags · строки 57625–57628

```
57627 Возвращает reinterpret_cast<VkDrawMeshTasksIndirectCommandEXT *>( this )
```

<a id="sym-1962215"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57631 · function

```
std::tuple<uint32_t const &,uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::reflect() const
```

Возвращает результат std::tie с аргументами  groupCountX, groupCountY, groupCountZ . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57631–57634

```
57633 Возвращает std::tie( groupCountX, groupCountY, groupCountZ )
```

<a id="sym-1962216"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57638 · prototype

```
auto VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator <=>(DrawMeshTasksIndirectCommandEXT const &) const
```

Явное объявление · строки 57638–57638

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962217"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57640 · function

```
bool VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator ==(DrawMeshTasksIndirectCommandEXT const & rhs) const
```

AST · строки 57640–57647

```
57642 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
57643   Возвращает this->reflect() == rhs.reflect()
57644   Ветка препроцессора — # else
57645     Возвращает ( groupCountX == rhs.groupCountX ) && ( groupCountY == rhs.groupCountY ) && ( groupCountZ == rhs.groupCountZ )
```

<a id="sym-1962218"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57649 · function

```
bool VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandEXT::operator !=(DrawMeshTasksIndirectCommandEXT const & rhs) const
```

AST · строки 57649–57652

```
57651 Возвращает !operator==( rhs )
```

<a id="sym-1962219"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::DrawMeshTasksIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57676 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::DrawMeshTasksIndirectCommandNV(uint32_t taskCount_={},uint32_t firstTask_={} )
```

Границы Ctags · строки 57676–57680

```
57679 Пустое тело функции.
```

<a id="sym-1962220"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::DrawMeshTasksIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57682 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::DrawMeshTasksIndirectCommandNV(DrawMeshTasksIndirectCommandNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962221"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::DrawMeshTasksIndirectCommandNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57684 · function

```
VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::DrawMeshTasksIndirectCommandNV(VkDrawMeshTasksIndirectCommandNV const & rhs)
```

AST · строки 57684–57687

```
57685 Инициализирует — : DrawMeshTasksIndirectCommandNV( *reinterpret_cast<DrawMeshTasksIndirectCommandNV const *>( &rhs ) )
57686 Пустое тело функции.
```

<a id="sym-1962222"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57689 · prototype

```
DrawMeshTasksIndirectCommandNV & VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator =(DrawMeshTasksIndirectCommandNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962223"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57692 · function

```
DrawMeshTasksIndirectCommandNV & VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator =(VkDrawMeshTasksIndirectCommandNV const & rhs)
```

Границы Ctags · строки 57692–57696

```
57694 Записывает в *this значение *reinterpret_cast<DrawMeshTasksIndirectCommandNV const *>( &rhs )
57695 Возвращает *this
```

<a id="sym-1962224"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::setTaskCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57699 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawMeshTasksIndirectCommandNV & VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::setTaskCount(uint32_t taskCount_)
```

Границы Ctags · строки 57699–57703

```
57701 Записывает в taskCount значение taskCount_
57702 Возвращает *this
```

<a id="sym-1962225"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::setTaskCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57705 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawMeshTasksIndirectCommandNV && VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::setTaskCount(uint32_t taskCount_)
```

Границы Ctags · строки 57705–57709

```
57707 Записывает в taskCount значение taskCount_
57708 Возвращает std::move( *this )
```

<a id="sym-1962226"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::setFirstTask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57711 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawMeshTasksIndirectCommandNV & VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::setFirstTask(uint32_t firstTask_)
```

Границы Ctags · строки 57711–57715

```
57713 Записывает в firstTask значение firstTask_
57714 Возвращает *this
```

<a id="sym-1962227"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::setFirstTask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57717 · function

```
VULKAN_HPP_CONSTEXPR_14 DrawMeshTasksIndirectCommandNV && VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::setFirstTask(uint32_t firstTask_)
```

Границы Ctags · строки 57717–57721

```
57719 Записывает в firstTask значение firstTask_
57720 Возвращает std::move( *this )
```

<a id="sym-1962228"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator VkDrawMeshTasksIndirectCommandNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57724 · function

```
VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator VkDrawMeshTasksIndirectCommandNV const&() const
```

Границы Ctags · строки 57724–57727

```
57726 Возвращает *reinterpret_cast<const VkDrawMeshTasksIndirectCommandNV *>( this )
```

<a id="sym-1962229"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator VkDrawMeshTasksIndirectCommandNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57729 · function

```
VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator VkDrawMeshTasksIndirectCommandNV&()
```

Границы Ctags · строки 57729–57732

```
57731 Возвращает *reinterpret_cast<VkDrawMeshTasksIndirectCommandNV *>( this )
```

<a id="sym-1962230"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator VkDrawMeshTasksIndirectCommandNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57734 · function

```
VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator VkDrawMeshTasksIndirectCommandNV const*() const
```

Границы Ctags · строки 57734–57737

```
57736 Возвращает reinterpret_cast<const VkDrawMeshTasksIndirectCommandNV *>( this )
```

<a id="sym-1962231"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator VkDrawMeshTasksIndirectCommandNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57739 · function

```
VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator VkDrawMeshTasksIndirectCommandNV*()
```

Границы Ctags · строки 57739–57742

```
57741 Возвращает reinterpret_cast<VkDrawMeshTasksIndirectCommandNV *>( this )
```

<a id="sym-1962232"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57745 · function

```
std::tuple<uint32_t const &,uint32_t const &> VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::reflect() const
```

Возвращает результат std::tie с аргументами  taskCount, firstTask . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57745–57748

```
57747 Возвращает std::tie( taskCount, firstTask )
```

<a id="sym-1962233"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57752 · prototype

```
auto VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator <=>(DrawMeshTasksIndirectCommandNV const &) const
```

Явное объявление · строки 57752–57752

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962234"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57754 · function

```
bool VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator ==(DrawMeshTasksIndirectCommandNV const & rhs) const
```

AST · строки 57754–57761

```
57756 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
57757   Возвращает this->reflect() == rhs.reflect()
57758   Ветка препроцессора — # else
57759     Возвращает ( taskCount == rhs.taskCount ) && ( firstTask == rhs.firstTask )
```

<a id="sym-1962235"></a>

## VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57763 · function

```
bool VULKAN_HPP_NAMESPACE::DrawMeshTasksIndirectCommandNV::operator !=(DrawMeshTasksIndirectCommandNV const & rhs) const
```

AST · строки 57763–57766

```
57765 Возвращает !operator==( rhs )
```

<a id="sym-1962236"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::DrmFormatModifierProperties2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57789 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::DrmFormatModifierProperties2EXT(uint64_t drmFormatModifier_={},uint32_t drmFormatModifierPlaneCount_={},FormatFeatureFlags2 drmFormatModifierTilingFeatures_={} )
```

Границы Ctags · строки 57789–57796

```
57795 Пустое тело функции.
```

<a id="sym-1962237"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::DrmFormatModifierProperties2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57798 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::DrmFormatModifierProperties2EXT(DrmFormatModifierProperties2EXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962238"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::DrmFormatModifierProperties2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57800 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::DrmFormatModifierProperties2EXT(VkDrmFormatModifierProperties2EXT const & rhs)
```

AST · строки 57800–57803

```
57801 Инициализирует — : DrmFormatModifierProperties2EXT( *reinterpret_cast<DrmFormatModifierProperties2EXT const *>( &rhs ) )
57802 Пустое тело функции.
```

<a id="sym-1962239"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57805 · prototype

```
DrmFormatModifierProperties2EXT & VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator =(DrmFormatModifierProperties2EXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962240"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57808 · function

```
DrmFormatModifierProperties2EXT & VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator =(VkDrmFormatModifierProperties2EXT const & rhs)
```

Границы Ctags · строки 57808–57812

```
57810 Записывает в *this значение *reinterpret_cast<DrmFormatModifierProperties2EXT const *>( &rhs )
57811 Возвращает *this
```

<a id="sym-1962241"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator VkDrmFormatModifierProperties2EXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57814 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator VkDrmFormatModifierProperties2EXT const&() const
```

Границы Ctags · строки 57814–57817

```
57816 Возвращает *reinterpret_cast<const VkDrmFormatModifierProperties2EXT *>( this )
```

<a id="sym-1962242"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator VkDrmFormatModifierProperties2EXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57819 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator VkDrmFormatModifierProperties2EXT&()
```

Границы Ctags · строки 57819–57822

```
57821 Возвращает *reinterpret_cast<VkDrmFormatModifierProperties2EXT *>( this )
```

<a id="sym-1962243"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator VkDrmFormatModifierProperties2EXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57824 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator VkDrmFormatModifierProperties2EXT const*() const
```

Границы Ctags · строки 57824–57827

```
57826 Возвращает reinterpret_cast<const VkDrmFormatModifierProperties2EXT *>( this )
```

<a id="sym-1962244"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator VkDrmFormatModifierProperties2EXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57829 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator VkDrmFormatModifierProperties2EXT*()
```

Границы Ctags · строки 57829–57832

```
57831 Возвращает reinterpret_cast<VkDrmFormatModifierProperties2EXT *>( this )
```

<a id="sym-1962245"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57835 · function

```
std::tuple<uint64_t const &,uint32_t const &,FormatFeatureFlags2 const &> VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::reflect() const
```

Возвращает результат std::tie с аргументами  drmFormatModifier, drmFormatModifierPlaneCount, drmFormatModifierTilingFeatures . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57835–57838

```
57837 Возвращает std::tie( drmFormatModifier, drmFormatModifierPlaneCount, drmFormatModifierTilingFeatures )
```

<a id="sym-1962246"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57842 · prototype

```
auto VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator <=>(DrmFormatModifierProperties2EXT const &) const
```

Явное объявление · строки 57842–57842

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962247"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57844 · function

```
bool VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator ==(DrmFormatModifierProperties2EXT const & rhs) const
```

AST · строки 57844–57852

```
57846 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
57847   Возвращает this->reflect() == rhs.reflect()
57848   Ветка препроцессора — # else
57849     Возвращает ( drmFormatModifier == rhs.drmFormatModifier ) && ( drmFormatModifierPlaneCount == rhs.drmFormatModifierPlaneCount ) && ( drmFormatModifierTilingFeatures == rhs.drmFormatModifierTilingFeatures )
```

<a id="sym-1962248"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57854 · function

```
bool VULKAN_HPP_NAMESPACE::DrmFormatModifierProperties2EXT::operator !=(DrmFormatModifierProperties2EXT const & rhs) const
```

AST · строки 57854–57857

```
57856 Возвращает !operator==( rhs )
```

<a id="sym-1962249"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::DrmFormatModifierPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57881 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::DrmFormatModifierPropertiesEXT(uint64_t drmFormatModifier_={},uint32_t drmFormatModifierPlaneCount_={},FormatFeatureFlags drmFormatModifierTilingFeatures_={} )
```

Границы Ctags · строки 57881–57888

```
57887 Пустое тело функции.
```

<a id="sym-1962250"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::DrmFormatModifierPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57890 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::DrmFormatModifierPropertiesEXT(DrmFormatModifierPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962251"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::DrmFormatModifierPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57892 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::DrmFormatModifierPropertiesEXT(VkDrmFormatModifierPropertiesEXT const & rhs)
```

AST · строки 57892–57895

```
57893 Инициализирует — : DrmFormatModifierPropertiesEXT( *reinterpret_cast<DrmFormatModifierPropertiesEXT const *>( &rhs ) )
57894 Пустое тело функции.
```

<a id="sym-1962252"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57897 · prototype

```
DrmFormatModifierPropertiesEXT & VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator =(DrmFormatModifierPropertiesEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962253"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57900 · function

```
DrmFormatModifierPropertiesEXT & VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator =(VkDrmFormatModifierPropertiesEXT const & rhs)
```

Границы Ctags · строки 57900–57904

```
57902 Записывает в *this значение *reinterpret_cast<DrmFormatModifierPropertiesEXT const *>( &rhs )
57903 Возвращает *this
```

<a id="sym-1962254"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator VkDrmFormatModifierPropertiesEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57906 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator VkDrmFormatModifierPropertiesEXT const&() const
```

Границы Ctags · строки 57906–57909

```
57908 Возвращает *reinterpret_cast<const VkDrmFormatModifierPropertiesEXT *>( this )
```

<a id="sym-1962255"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator VkDrmFormatModifierPropertiesEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57911 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator VkDrmFormatModifierPropertiesEXT&()
```

Границы Ctags · строки 57911–57914

```
57913 Возвращает *reinterpret_cast<VkDrmFormatModifierPropertiesEXT *>( this )
```

<a id="sym-1962256"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator VkDrmFormatModifierPropertiesEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57916 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator VkDrmFormatModifierPropertiesEXT const*() const
```

Границы Ctags · строки 57916–57919

```
57918 Возвращает reinterpret_cast<const VkDrmFormatModifierPropertiesEXT *>( this )
```

<a id="sym-1962257"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator VkDrmFormatModifierPropertiesEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57921 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator VkDrmFormatModifierPropertiesEXT*()
```

Границы Ctags · строки 57921–57924

```
57923 Возвращает reinterpret_cast<VkDrmFormatModifierPropertiesEXT *>( this )
```

<a id="sym-1962258"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57927 · function

```
std::tuple<uint64_t const &,uint32_t const &,FormatFeatureFlags const &> VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::reflect() const
```

Возвращает результат std::tie с аргументами  drmFormatModifier, drmFormatModifierPlaneCount, drmFormatModifierTilingFeatures . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57927–57930

```
57929 Возвращает std::tie( drmFormatModifier, drmFormatModifierPlaneCount, drmFormatModifierTilingFeatures )
```

<a id="sym-1962259"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57934 · prototype

```
auto VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator <=>(DrmFormatModifierPropertiesEXT const &) const
```

Явное объявление · строки 57934–57934

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962260"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57936 · function

```
bool VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator ==(DrmFormatModifierPropertiesEXT const & rhs) const
```

AST · строки 57936–57944

```
57938 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
57939   Возвращает this->reflect() == rhs.reflect()
57940   Ветка препроцессора — # else
57941     Возвращает ( drmFormatModifier == rhs.drmFormatModifier ) && ( drmFormatModifierPlaneCount == rhs.drmFormatModifierPlaneCount ) && ( drmFormatModifierTilingFeatures == rhs.drmFormatModifierTilingFeatures )
```

<a id="sym-1962261"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57946 · function

```
bool VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesEXT::operator !=(DrmFormatModifierPropertiesEXT const & rhs) const
```

AST · строки 57946–57949

```
57948 Возвращает !operator==( rhs )
```

<a id="sym-1962262"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::DrmFormatModifierPropertiesList2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57976 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::DrmFormatModifierPropertiesList2EXT(uint32_t drmFormatModifierCount_={},DrmFormatModifierProperties2EXT * pDrmFormatModifierProperties_={},void * pNext_=nullptr)
```

Границы Ctags · строки 57976–57983

```
57982 Пустое тело функции.
```

<a id="sym-1962263"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::DrmFormatModifierPropertiesList2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57985 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::DrmFormatModifierPropertiesList2EXT(DrmFormatModifierPropertiesList2EXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962264"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::DrmFormatModifierPropertiesList2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57987 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::DrmFormatModifierPropertiesList2EXT(VkDrmFormatModifierPropertiesList2EXT const & rhs)
```

AST · строки 57987–57990

```
57988 Инициализирует — : DrmFormatModifierPropertiesList2EXT( *reinterpret_cast<DrmFormatModifierPropertiesList2EXT const *>( &rhs ) )
57989 Пустое тело функции.
```

<a id="sym-1962265"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57992 · prototype

```
DrmFormatModifierPropertiesList2EXT & VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator =(DrmFormatModifierPropertiesList2EXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962266"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 57995 · function

```
DrmFormatModifierPropertiesList2EXT & VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator =(VkDrmFormatModifierPropertiesList2EXT const & rhs)
```

Границы Ctags · строки 57995–57999

```
57997 Записывает в *this значение *reinterpret_cast<DrmFormatModifierPropertiesList2EXT const *>( &rhs )
57998 Возвращает *this
```

<a id="sym-1962267"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator VkDrmFormatModifierPropertiesList2EXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58001 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator VkDrmFormatModifierPropertiesList2EXT const&() const
```

Границы Ctags · строки 58001–58004

```
58003 Возвращает *reinterpret_cast<const VkDrmFormatModifierPropertiesList2EXT *>( this )
```

<a id="sym-1962268"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator VkDrmFormatModifierPropertiesList2EXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58006 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator VkDrmFormatModifierPropertiesList2EXT&()
```

Границы Ctags · строки 58006–58009

```
58008 Возвращает *reinterpret_cast<VkDrmFormatModifierPropertiesList2EXT *>( this )
```

<a id="sym-1962269"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator VkDrmFormatModifierPropertiesList2EXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58011 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator VkDrmFormatModifierPropertiesList2EXT const*() const
```

Границы Ctags · строки 58011–58014

```
58013 Возвращает reinterpret_cast<const VkDrmFormatModifierPropertiesList2EXT *>( this )
```

<a id="sym-1962270"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator VkDrmFormatModifierPropertiesList2EXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58016 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator VkDrmFormatModifierPropertiesList2EXT*()
```

Границы Ctags · строки 58016–58019

```
58018 Возвращает reinterpret_cast<VkDrmFormatModifierPropertiesList2EXT *>( this )
```

<a id="sym-1962271"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58022 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,DrmFormatModifierProperties2EXT * const &> VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, drmFormatModifierCount, pDrmFormatModifierProperties . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 58022–58025

```
58024 Возвращает std::tie( sType, pNext, drmFormatModifierCount, pDrmFormatModifierProperties )
```

<a id="sym-1962272"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58029 · prototype

```
auto VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator <=>(DrmFormatModifierPropertiesList2EXT const &) const
```

Явное объявление · строки 58029–58029

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962273"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58031 · function

```
bool VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator ==(DrmFormatModifierPropertiesList2EXT const & rhs) const
```

AST · строки 58031–58039

```
58033 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
58034   Возвращает this->reflect() == rhs.reflect()
58035   Ветка препроцессора — # else
58036     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( drmFormatModifierCount == rhs.drmFormatModifierCount ) && ( pDrmFormatModifierProperties == rhs.pDrmFormatModifierProperties )
```

<a id="sym-1962274"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58041 · function

```
bool VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesList2EXT::operator !=(DrmFormatModifierPropertiesList2EXT const & rhs) const
```

AST · строки 58041–58044

```
58043 Возвращает !operator==( rhs )
```

<a id="sym-1962275"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::DrmFormatModifierPropertiesListEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58078 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::DrmFormatModifierPropertiesListEXT(uint32_t drmFormatModifierCount_={},DrmFormatModifierPropertiesEXT * pDrmFormatModifierProperties_={},void * pNext_=nullptr)
```

Границы Ctags · строки 58078–58085

```
58084 Пустое тело функции.
```

<a id="sym-1962276"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::DrmFormatModifierPropertiesListEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58087 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::DrmFormatModifierPropertiesListEXT(DrmFormatModifierPropertiesListEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962277"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::DrmFormatModifierPropertiesListEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58089 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::DrmFormatModifierPropertiesListEXT(VkDrmFormatModifierPropertiesListEXT const & rhs)
```

AST · строки 58089–58092

```
58090 Инициализирует — : DrmFormatModifierPropertiesListEXT( *reinterpret_cast<DrmFormatModifierPropertiesListEXT const *>( &rhs ) )
58091 Пустое тело функции.
```

<a id="sym-1962278"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58094 · prototype

```
DrmFormatModifierPropertiesListEXT & VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator =(DrmFormatModifierPropertiesListEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962279"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58097 · function

```
DrmFormatModifierPropertiesListEXT & VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator =(VkDrmFormatModifierPropertiesListEXT const & rhs)
```

Границы Ctags · строки 58097–58101

```
58099 Записывает в *this значение *reinterpret_cast<DrmFormatModifierPropertiesListEXT const *>( &rhs )
58100 Возвращает *this
```

<a id="sym-1962280"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator VkDrmFormatModifierPropertiesListEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58103 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator VkDrmFormatModifierPropertiesListEXT const&() const
```

Границы Ctags · строки 58103–58106

```
58105 Возвращает *reinterpret_cast<const VkDrmFormatModifierPropertiesListEXT *>( this )
```

<a id="sym-1962281"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator VkDrmFormatModifierPropertiesListEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58108 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator VkDrmFormatModifierPropertiesListEXT&()
```

Границы Ctags · строки 58108–58111

```
58110 Возвращает *reinterpret_cast<VkDrmFormatModifierPropertiesListEXT *>( this )
```

<a id="sym-1962282"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator VkDrmFormatModifierPropertiesListEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58113 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator VkDrmFormatModifierPropertiesListEXT const*() const
```

Границы Ctags · строки 58113–58116

```
58115 Возвращает reinterpret_cast<const VkDrmFormatModifierPropertiesListEXT *>( this )
```

<a id="sym-1962283"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator VkDrmFormatModifierPropertiesListEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58118 · function

```
VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator VkDrmFormatModifierPropertiesListEXT*()
```

Границы Ctags · строки 58118–58121

```
58120 Возвращает reinterpret_cast<VkDrmFormatModifierPropertiesListEXT *>( this )
```

<a id="sym-1962284"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58124 · function

```
std::tuple<StructureType const &,void * const &,uint32_t const &,DrmFormatModifierPropertiesEXT * const &> VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, drmFormatModifierCount, pDrmFormatModifierProperties . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 58124–58127

```
58126 Возвращает std::tie( sType, pNext, drmFormatModifierCount, pDrmFormatModifierProperties )
```

<a id="sym-1962285"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58131 · prototype

```
auto VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator <=>(DrmFormatModifierPropertiesListEXT const &) const
```

Явное объявление · строки 58131–58131

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962286"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58133 · function

```
bool VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator ==(DrmFormatModifierPropertiesListEXT const & rhs) const
```

AST · строки 58133–58141

```
58135 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
58136   Возвращает this->reflect() == rhs.reflect()
58137   Ветка препроцессора — # else
58138     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( drmFormatModifierCount == rhs.drmFormatModifierCount ) && ( pDrmFormatModifierProperties == rhs.pDrmFormatModifierProperties )
```

<a id="sym-1962287"></a>

## VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58143 · function

```
bool VULKAN_HPP_NAMESPACE::DrmFormatModifierPropertiesListEXT::operator !=(DrmFormatModifierPropertiesListEXT const & rhs) const
```

AST · строки 58143–58146

```
58145 Возвращает !operator==( rhs )
```

<a id="sym-1962288"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::EventCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58179 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::EventCreateInfo::EventCreateInfo(EventCreateFlags flags_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 58179–58183

```
58182 Пустое тело функции.
```

<a id="sym-1962289"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::EventCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58185 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::EventCreateInfo::EventCreateInfo(EventCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962290"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::EventCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58187 · function

```
VULKAN_HPP_NAMESPACE::EventCreateInfo::EventCreateInfo(VkEventCreateInfo const & rhs)
```

AST · строки 58187–58187

```
58187 Инициализирует — : EventCreateInfo( *reinterpret_cast<EventCreateInfo const *>( &rhs ) )
58187 Пустое тело функции.
```

<a id="sym-1962291"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58189 · prototype

```
EventCreateInfo & VULKAN_HPP_NAMESPACE::EventCreateInfo::operator =(EventCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962292"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58192 · function

```
EventCreateInfo & VULKAN_HPP_NAMESPACE::EventCreateInfo::operator =(VkEventCreateInfo const & rhs)
```

Границы Ctags · строки 58192–58196

```
58194 Записывает в *this значение *reinterpret_cast<EventCreateInfo const *>( &rhs )
58195 Возвращает *this
```

<a id="sym-1962293"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58199 · function

```
VULKAN_HPP_CONSTEXPR_14 EventCreateInfo & VULKAN_HPP_NAMESPACE::EventCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 58199–58203

```
58201 Записывает в pNext значение pNext_
58202 Возвращает *this
```

<a id="sym-1962294"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58205 · function

```
VULKAN_HPP_CONSTEXPR_14 EventCreateInfo && VULKAN_HPP_NAMESPACE::EventCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 58205–58209

```
58207 Записывает в pNext значение pNext_
58208 Возвращает std::move( *this )
```

<a id="sym-1962295"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58211 · function

```
VULKAN_HPP_CONSTEXPR_14 EventCreateInfo & VULKAN_HPP_NAMESPACE::EventCreateInfo::setFlags(EventCreateFlags flags_)
```

Границы Ctags · строки 58211–58215

```
58213 Записывает в flags значение flags_
58214 Возвращает *this
```

<a id="sym-1962296"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58217 · function

```
VULKAN_HPP_CONSTEXPR_14 EventCreateInfo && VULKAN_HPP_NAMESPACE::EventCreateInfo::setFlags(EventCreateFlags flags_)
```

Границы Ctags · строки 58217–58221

```
58219 Записывает в flags значение flags_
58220 Возвращает std::move( *this )
```

<a id="sym-1962297"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::operator VkEventCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58224 · function

```
VULKAN_HPP_NAMESPACE::EventCreateInfo::operator VkEventCreateInfo const&() const
```

Границы Ctags · строки 58224–58227

```
58226 Возвращает *reinterpret_cast<const VkEventCreateInfo *>( this )
```

<a id="sym-1962298"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::operator VkEventCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58229 · function

```
VULKAN_HPP_NAMESPACE::EventCreateInfo::operator VkEventCreateInfo&()
```

Границы Ctags · строки 58229–58232

```
58231 Возвращает *reinterpret_cast<VkEventCreateInfo *>( this )
```

<a id="sym-1962299"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::operator VkEventCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58234 · function

```
VULKAN_HPP_NAMESPACE::EventCreateInfo::operator VkEventCreateInfo const*() const
```

Границы Ctags · строки 58234–58237

```
58236 Возвращает reinterpret_cast<const VkEventCreateInfo *>( this )
```

<a id="sym-1962300"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::operator VkEventCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58239 · function

```
VULKAN_HPP_NAMESPACE::EventCreateInfo::operator VkEventCreateInfo*()
```

Границы Ctags · строки 58239–58242

```
58241 Возвращает reinterpret_cast<VkEventCreateInfo *>( this )
```

<a id="sym-1962301"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58245 · function

```
std::tuple<StructureType const &,const void * const &,EventCreateFlags const &> VULKAN_HPP_NAMESPACE::EventCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 58245–58248

```
58247 Возвращает std::tie( sType, pNext, flags )
```

<a id="sym-1962302"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58252 · prototype

```
auto VULKAN_HPP_NAMESPACE::EventCreateInfo::operator <=>(EventCreateInfo const &) const
```

Явное объявление · строки 58252–58252

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962303"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58254 · function

```
bool VULKAN_HPP_NAMESPACE::EventCreateInfo::operator ==(EventCreateInfo const & rhs) const
```

AST · строки 58254–58261

```
58256 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
58257   Возвращает this->reflect() == rhs.reflect()
58258   Ветка препроцессора — # else
58259     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags )
```

<a id="sym-1962304"></a>

## VULKAN_HPP_NAMESPACE::EventCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58263 · function

```
bool VULKAN_HPP_NAMESPACE::EventCreateInfo::operator !=(EventCreateInfo const & rhs) const
```

AST · строки 58263–58266

```
58265 Возвращает !operator==( rhs )
```

<a id="sym-1962305"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::PipelineLibraryCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58299 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::PipelineLibraryCreateInfoKHR(uint32_t libraryCount_={},const Pipeline * pLibraries_={},const void * pNext_=nullptr)
```

AST · строки 58299–58304

```
58300 Инициализирует — : pNext{ pNext_ } , libraryCount{ libraryCount_ } , pLibraries{ pLibraries_ }
58303 Пустое тело функции.
```

<a id="sym-1962306"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::PipelineLibraryCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58306 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::PipelineLibraryCreateInfoKHR(PipelineLibraryCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962307"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::PipelineLibraryCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58308 · function

```
VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::PipelineLibraryCreateInfoKHR(VkPipelineLibraryCreateInfoKHR const & rhs)
```

AST · строки 58308–58311

```
58309 Инициализирует — : PipelineLibraryCreateInfoKHR( *reinterpret_cast<PipelineLibraryCreateInfoKHR const *>( &rhs ) )
58310 Пустое тело функции.
```

<a id="sym-1962308"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::PipelineLibraryCreateInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58314 · function

```
VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::PipelineLibraryCreateInfoKHR(ArrayProxyNoTemporaries<const Pipeline> const & libraries_,const void * pNext_=nullptr)
```

AST · строки 58314–58317

```
58315 Инициализирует — : pNext( pNext_ ), libraryCount( static_cast<uint32_t>( libraries_.size() ) ), pLibraries( libraries_.data() )
58316 Пустое тело функции.
```

<a id="sym-1962309"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58320 · prototype

```
PipelineLibraryCreateInfoKHR & VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator =(PipelineLibraryCreateInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962310"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58323 · function

```
PipelineLibraryCreateInfoKHR & VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator =(VkPipelineLibraryCreateInfoKHR const & rhs)
```

Границы Ctags · строки 58323–58327

```
58325 Записывает в *this значение *reinterpret_cast<PipelineLibraryCreateInfoKHR const *>( &rhs )
58326 Возвращает *this
```

<a id="sym-1962311"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58330 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineLibraryCreateInfoKHR & VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 58330–58334

```
58332 Записывает в pNext значение pNext_
58333 Возвращает *this
```

<a id="sym-1962312"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58336 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineLibraryCreateInfoKHR && VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 58336–58340

```
58338 Записывает в pNext значение pNext_
58339 Возвращает std::move( *this )
```

<a id="sym-1962313"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::setLibraryCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58342 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineLibraryCreateInfoKHR & VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::setLibraryCount(uint32_t libraryCount_)
```

Границы Ctags · строки 58342–58346

```
58344 Записывает в libraryCount значение libraryCount_
58345 Возвращает *this
```

<a id="sym-1962314"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::setLibraryCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58348 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineLibraryCreateInfoKHR && VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::setLibraryCount(uint32_t libraryCount_)
```

Границы Ctags · строки 58348–58352

```
58350 Записывает в libraryCount значение libraryCount_
58351 Возвращает std::move( *this )
```

<a id="sym-1962315"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::setPLibraries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58354 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineLibraryCreateInfoKHR & VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::setPLibraries(const Pipeline * pLibraries_)
```

Границы Ctags · строки 58354–58358

```
58356 Записывает в pLibraries значение pLibraries_
58357 Возвращает *this
```

<a id="sym-1962316"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::setPLibraries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58360 · function

```
VULKAN_HPP_CONSTEXPR_14 PipelineLibraryCreateInfoKHR && VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::setPLibraries(const Pipeline * pLibraries_)
```

Границы Ctags · строки 58360–58364

```
58362 Записывает в pLibraries значение pLibraries_
58363 Возвращает std::move( *this )
```

<a id="sym-1962317"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::setLibraries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58367 · function

```
PipelineLibraryCreateInfoKHR & VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::setLibraries(ArrayProxyNoTemporaries<const Pipeline> const & libraries_)
```

Границы Ctags · строки 58367–58372

```
58369 Записывает в libraryCount значение static_cast<uint32_t>( libraries_.size() )
58370 Записывает в pLibraries значение libraries_.data()
58371 Возвращает *this
```

<a id="sym-1962318"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator VkPipelineLibraryCreateInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58376 · function

```
VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator VkPipelineLibraryCreateInfoKHR const&() const
```

Границы Ctags · строки 58376–58379

```
58378 Возвращает *reinterpret_cast<const VkPipelineLibraryCreateInfoKHR *>( this )
```

<a id="sym-1962319"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator VkPipelineLibraryCreateInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58381 · function

```
VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator VkPipelineLibraryCreateInfoKHR&()
```

Границы Ctags · строки 58381–58384

```
58383 Возвращает *reinterpret_cast<VkPipelineLibraryCreateInfoKHR *>( this )
```

<a id="sym-1962320"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator VkPipelineLibraryCreateInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58386 · function

```
VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator VkPipelineLibraryCreateInfoKHR const*() const
```

Границы Ctags · строки 58386–58389

```
58388 Возвращает reinterpret_cast<const VkPipelineLibraryCreateInfoKHR *>( this )
```

<a id="sym-1962321"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator VkPipelineLibraryCreateInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58391 · function

```
VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator VkPipelineLibraryCreateInfoKHR*()
```

Границы Ctags · строки 58391–58394

```
58393 Возвращает reinterpret_cast<VkPipelineLibraryCreateInfoKHR *>( this )
```

<a id="sym-1962322"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58397 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &,const Pipeline * const &> VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, libraryCount, pLibraries . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 58397–58400

```
58399 Возвращает std::tie( sType, pNext, libraryCount, pLibraries )
```

<a id="sym-1962323"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58404 · prototype

```
auto VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator <=>(PipelineLibraryCreateInfoKHR const &) const
```

Явное объявление · строки 58404–58404

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962324"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58406 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator ==(PipelineLibraryCreateInfoKHR const & rhs) const
```

AST · строки 58406–58413

```
58408 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
58409   Возвращает this->reflect() == rhs.reflect()
58410   Ветка препроцессора — # else
58411     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( libraryCount == rhs.libraryCount ) && ( pLibraries == rhs.pLibraries )
```

<a id="sym-1962325"></a>

## VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58415 · function

```
bool VULKAN_HPP_NAMESPACE::PipelineLibraryCreateInfoKHR::operator !=(PipelineLibraryCreateInfoKHR const & rhs) const
```

AST · строки 58415–58418

```
58417 Возвращает !operator==( rhs )
```

<a id="sym-1962326"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::ExecutionGraphPipelineCreateInfoAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58453 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::ExecutionGraphPipelineCreateInfoAMDX(PipelineCreateFlags flags_={},uint32_t stageCount_={},const PipelineShaderStageCreateInfo * pStages_={},const PipelineLibraryCreateInfoKHR * pLibraryInfo_={},PipelineLayout layout_={},Pipeline basePipelineHandle_={},int32_t basePipelineIndex_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 58453–58470

```
58469 Пустое тело функции.
```

<a id="sym-1962327"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::ExecutionGraphPipelineCreateInfoAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58472 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::ExecutionGraphPipelineCreateInfoAMDX(ExecutionGraphPipelineCreateInfoAMDX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962328"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::ExecutionGraphPipelineCreateInfoAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58474 · function

```
VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::ExecutionGraphPipelineCreateInfoAMDX(VkExecutionGraphPipelineCreateInfoAMDX const & rhs)
```

AST · строки 58474–58477

```
58475 Инициализирует — : ExecutionGraphPipelineCreateInfoAMDX( *reinterpret_cast<ExecutionGraphPipelineCreateInfoAMDX const *>( &rhs ) )
58476 Пустое тело функции.
```

<a id="sym-1962329"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::ExecutionGraphPipelineCreateInfoAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58480 · function

```
VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::ExecutionGraphPipelineCreateInfoAMDX(PipelineCreateFlags flags_,ArrayProxyNoTemporaries<const PipelineShaderStageCreateInfo> const & stages_,const PipelineLibraryCreateInfoKHR * pLibraryInfo_={},PipelineLayout layout_={},Pipeline basePipelineHandle_={},int32_t basePipelineIndex_={},const void * pNext_=nullptr)
```

AST · строки 58480–58496

```
58487 Инициализирует — : pNext( pNext_ ) , flags( flags_ ) , stageCount( static_cast<uint32_t>( stages_.size() ) ) , pStages( stages_.data() ) , pLibraryInfo( pLibraryInfo_ ) , layout( layout_ ) , basePipelineHandle( basePipelineHandle_ ) , basePipelineIndex( basePipelineIndex_ )
58495 Пустое тело функции.
```

<a id="sym-1962330"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58499 · prototype

```
ExecutionGraphPipelineCreateInfoAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator =(ExecutionGraphPipelineCreateInfoAMDX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962331"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58502 · function

```
ExecutionGraphPipelineCreateInfoAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator =(VkExecutionGraphPipelineCreateInfoAMDX const & rhs)
```

Границы Ctags · строки 58502–58506

```
58504 Записывает в *this значение *reinterpret_cast<ExecutionGraphPipelineCreateInfoAMDX const *>( &rhs )
58505 Возвращает *this
```

<a id="sym-1962332"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58509 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineCreateInfoAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setPNext(const void * pNext_)
```

Границы Ctags · строки 58509–58513

```
58511 Записывает в pNext значение pNext_
58512 Возвращает *this
```

<a id="sym-1962333"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58515 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineCreateInfoAMDX && VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setPNext(const void * pNext_)
```

Границы Ctags · строки 58515–58519

```
58517 Записывает в pNext значение pNext_
58518 Возвращает std::move( *this )
```

<a id="sym-1962334"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58521 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineCreateInfoAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setFlags(PipelineCreateFlags flags_)
```

Границы Ctags · строки 58521–58525

```
58523 Записывает в flags значение flags_
58524 Возвращает *this
```

<a id="sym-1962335"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58527 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineCreateInfoAMDX && VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setFlags(PipelineCreateFlags flags_)
```

Границы Ctags · строки 58527–58531

```
58529 Записывает в flags значение flags_
58530 Возвращает std::move( *this )
```

<a id="sym-1962336"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setStageCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58533 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineCreateInfoAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setStageCount(uint32_t stageCount_)
```

Границы Ctags · строки 58533–58537

```
58535 Записывает в stageCount значение stageCount_
58536 Возвращает *this
```

<a id="sym-1962337"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setStageCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58539 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineCreateInfoAMDX && VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setStageCount(uint32_t stageCount_)
```

Границы Ctags · строки 58539–58543

```
58541 Записывает в stageCount значение stageCount_
58542 Возвращает std::move( *this )
```

<a id="sym-1962338"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setPStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58545 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineCreateInfoAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setPStages(const PipelineShaderStageCreateInfo * pStages_)
```

Границы Ctags · строки 58545–58549

```
58547 Записывает в pStages значение pStages_
58548 Возвращает *this
```

<a id="sym-1962339"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setPStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58551 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineCreateInfoAMDX && VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setPStages(const PipelineShaderStageCreateInfo * pStages_)
```

Границы Ctags · строки 58551–58555

```
58553 Записывает в pStages значение pStages_
58554 Возвращает std::move( *this )
```

<a id="sym-1962340"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setStages

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58558 · function

```
ExecutionGraphPipelineCreateInfoAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setStages(ArrayProxyNoTemporaries<const PipelineShaderStageCreateInfo> const & stages_)
```

Границы Ctags · строки 58558–58563

```
58560 Записывает в stageCount значение static_cast<uint32_t>( stages_.size() )
58561 Записывает в pStages значение stages_.data()
58562 Возвращает *this
```

<a id="sym-1962341"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setPLibraryInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58566 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineCreateInfoAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setPLibraryInfo(const PipelineLibraryCreateInfoKHR * pLibraryInfo_)
```

Границы Ctags · строки 58566–58570

```
58568 Записывает в pLibraryInfo значение pLibraryInfo_
58569 Возвращает *this
```

<a id="sym-1962342"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setPLibraryInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58572 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineCreateInfoAMDX && VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setPLibraryInfo(const PipelineLibraryCreateInfoKHR * pLibraryInfo_)
```

Границы Ctags · строки 58572–58576

```
58574 Записывает в pLibraryInfo значение pLibraryInfo_
58575 Возвращает std::move( *this )
```

<a id="sym-1962343"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58578 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineCreateInfoAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 58578–58582

```
58580 Записывает в layout значение layout_
58581 Возвращает *this
```

<a id="sym-1962344"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58584 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineCreateInfoAMDX && VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setLayout(PipelineLayout layout_)
```

Границы Ctags · строки 58584–58588

```
58586 Записывает в layout значение layout_
58587 Возвращает std::move( *this )
```

<a id="sym-1962345"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setBasePipelineHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58590 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineCreateInfoAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setBasePipelineHandle(Pipeline basePipelineHandle_)
```

Границы Ctags · строки 58590–58594

```
58592 Записывает в basePipelineHandle значение basePipelineHandle_
58593 Возвращает *this
```

<a id="sym-1962346"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setBasePipelineHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58596 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineCreateInfoAMDX && VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setBasePipelineHandle(Pipeline basePipelineHandle_)
```

Границы Ctags · строки 58596–58600

```
58598 Записывает в basePipelineHandle значение basePipelineHandle_
58599 Возвращает std::move( *this )
```

<a id="sym-1962347"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setBasePipelineIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58602 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineCreateInfoAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setBasePipelineIndex(int32_t basePipelineIndex_)
```

Границы Ctags · строки 58602–58606

```
58604 Записывает в basePipelineIndex значение basePipelineIndex_
58605 Возвращает *this
```

<a id="sym-1962348"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setBasePipelineIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58608 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineCreateInfoAMDX && VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::setBasePipelineIndex(int32_t basePipelineIndex_)
```

Границы Ctags · строки 58608–58612

```
58610 Записывает в basePipelineIndex значение basePipelineIndex_
58611 Возвращает std::move( *this )
```

<a id="sym-1962349"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator VkExecutionGraphPipelineCreateInfoAMDX const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58615 · function

```
VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator VkExecutionGraphPipelineCreateInfoAMDX const&() const
```

Границы Ctags · строки 58615–58618

```
58617 Возвращает *reinterpret_cast<const VkExecutionGraphPipelineCreateInfoAMDX *>( this )
```

<a id="sym-1962350"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator VkExecutionGraphPipelineCreateInfoAMDX&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58620 · function

```
VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator VkExecutionGraphPipelineCreateInfoAMDX&()
```

Границы Ctags · строки 58620–58623

```
58622 Возвращает *reinterpret_cast<VkExecutionGraphPipelineCreateInfoAMDX *>( this )
```

<a id="sym-1962351"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator VkExecutionGraphPipelineCreateInfoAMDX const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58625 · function

```
VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator VkExecutionGraphPipelineCreateInfoAMDX const*() const
```

Границы Ctags · строки 58625–58628

```
58627 Возвращает reinterpret_cast<const VkExecutionGraphPipelineCreateInfoAMDX *>( this )
```

<a id="sym-1962352"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator VkExecutionGraphPipelineCreateInfoAMDX*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58630 · function

```
VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator VkExecutionGraphPipelineCreateInfoAMDX*()
```

Границы Ctags · строки 58630–58633

```
58632 Возвращает reinterpret_cast<VkExecutionGraphPipelineCreateInfoAMDX *>( this )
```

<a id="sym-1962353"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58645 · function

```
VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, flags, stageCount, pStages, pLibraryInfo, layout, basePipelineHandle, basePipelineIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58645–58648

```
58647 Возвращает std::tie( sType, pNext, flags, stageCount, pStages, pLibraryInfo, layout, basePipelineHandle, basePipelineIndex )
```

<a id="sym-1962354"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58652 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator <=>(ExecutionGraphPipelineCreateInfoAMDX const &) const
```

Явное объявление · строки 58652–58652

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962355"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58654 · function

```
bool VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator ==(ExecutionGraphPipelineCreateInfoAMDX const & rhs) const
```

AST · строки 58654–58663

```
58656 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
58657   Возвращает this->reflect() == rhs.reflect()
58658   Ветка препроцессора — # else
58659     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( flags == rhs.flags ) && ( stageCount == rhs.stageCount ) && ( pStages == rhs.pStages ) && ( pLibraryInfo == rhs.pLibraryInfo ) && ( layout == rhs.layout ) && ( basePipelineHandle == rhs.basePipelineHandle ) && ( basePipelineIndex == rhs.basePipelineIndex )
```

<a id="sym-1962356"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58665 · function

```
bool VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineCreateInfoAMDX::operator !=(ExecutionGraphPipelineCreateInfoAMDX const & rhs) const
```

AST · строки 58665–58668

```
58667 Возвращает !operator==( rhs )
```

<a id="sym-1962357"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::ExecutionGraphPipelineScratchSizeAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58709 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::ExecutionGraphPipelineScratchSizeAMDX(DeviceSize minSize_={},DeviceSize maxSize_={},DeviceSize sizeGranularity_={},void * pNext_=nullptr)
```

Границы Ctags · строки 58709–58718

```
58717 Пустое тело функции.
```

<a id="sym-1962358"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::ExecutionGraphPipelineScratchSizeAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58720 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::ExecutionGraphPipelineScratchSizeAMDX(ExecutionGraphPipelineScratchSizeAMDX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962359"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::ExecutionGraphPipelineScratchSizeAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58722 · function

```
VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::ExecutionGraphPipelineScratchSizeAMDX(VkExecutionGraphPipelineScratchSizeAMDX const & rhs)
```

AST · строки 58722–58725

```
58723 Инициализирует — : ExecutionGraphPipelineScratchSizeAMDX( *reinterpret_cast<ExecutionGraphPipelineScratchSizeAMDX const *>( &rhs ) )
58724 Пустое тело функции.
```

<a id="sym-1962360"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58727 · prototype

```
ExecutionGraphPipelineScratchSizeAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator =(ExecutionGraphPipelineScratchSizeAMDX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962361"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58730 · function

```
ExecutionGraphPipelineScratchSizeAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator =(VkExecutionGraphPipelineScratchSizeAMDX const & rhs)
```

Границы Ctags · строки 58730–58734

```
58732 Записывает в *this значение *reinterpret_cast<ExecutionGraphPipelineScratchSizeAMDX const *>( &rhs )
58733 Возвращает *this
```

<a id="sym-1962362"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58737 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineScratchSizeAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::setPNext(void * pNext_)
```

Границы Ctags · строки 58737–58741

```
58739 Записывает в pNext значение pNext_
58740 Возвращает *this
```

<a id="sym-1962363"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58743 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineScratchSizeAMDX && VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::setPNext(void * pNext_)
```

Границы Ctags · строки 58743–58747

```
58745 Записывает в pNext значение pNext_
58746 Возвращает std::move( *this )
```

<a id="sym-1962364"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::setMinSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58749 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineScratchSizeAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::setMinSize(DeviceSize minSize_)
```

Границы Ctags · строки 58749–58753

```
58751 Записывает в minSize значение minSize_
58752 Возвращает *this
```

<a id="sym-1962365"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::setMinSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58755 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineScratchSizeAMDX && VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::setMinSize(DeviceSize minSize_)
```

Границы Ctags · строки 58755–58759

```
58757 Записывает в minSize значение minSize_
58758 Возвращает std::move( *this )
```

<a id="sym-1962366"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::setMaxSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58761 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineScratchSizeAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::setMaxSize(DeviceSize maxSize_)
```

Границы Ctags · строки 58761–58765

```
58763 Записывает в maxSize значение maxSize_
58764 Возвращает *this
```

<a id="sym-1962367"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::setMaxSize

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58767 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineScratchSizeAMDX && VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::setMaxSize(DeviceSize maxSize_)
```

Границы Ctags · строки 58767–58771

```
58769 Записывает в maxSize значение maxSize_
58770 Возвращает std::move( *this )
```

<a id="sym-1962368"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::setSizeGranularity

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58773 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineScratchSizeAMDX & VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::setSizeGranularity(DeviceSize sizeGranularity_)
```

Границы Ctags · строки 58773–58777

```
58775 Записывает в sizeGranularity значение sizeGranularity_
58776 Возвращает *this
```

<a id="sym-1962369"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::setSizeGranularity

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58779 · function

```
VULKAN_HPP_CONSTEXPR_14 ExecutionGraphPipelineScratchSizeAMDX && VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::setSizeGranularity(DeviceSize sizeGranularity_)
```

Границы Ctags · строки 58779–58783

```
58781 Записывает в sizeGranularity значение sizeGranularity_
58782 Возвращает std::move( *this )
```

<a id="sym-1962370"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator VkExecutionGraphPipelineScratchSizeAMDX const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58786 · function

```
VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator VkExecutionGraphPipelineScratchSizeAMDX const&() const
```

Границы Ctags · строки 58786–58789

```
58788 Возвращает *reinterpret_cast<const VkExecutionGraphPipelineScratchSizeAMDX *>( this )
```

<a id="sym-1962371"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator VkExecutionGraphPipelineScratchSizeAMDX&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58791 · function

```
VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator VkExecutionGraphPipelineScratchSizeAMDX&()
```

Границы Ctags · строки 58791–58794

```
58793 Возвращает *reinterpret_cast<VkExecutionGraphPipelineScratchSizeAMDX *>( this )
```

<a id="sym-1962372"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator VkExecutionGraphPipelineScratchSizeAMDX const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58796 · function

```
VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator VkExecutionGraphPipelineScratchSizeAMDX const*() const
```

Границы Ctags · строки 58796–58799

```
58798 Возвращает reinterpret_cast<const VkExecutionGraphPipelineScratchSizeAMDX *>( this )
```

<a id="sym-1962373"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator VkExecutionGraphPipelineScratchSizeAMDX*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58801 · function

```
VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator VkExecutionGraphPipelineScratchSizeAMDX*()
```

Границы Ctags · строки 58801–58804

```
58803 Возвращает reinterpret_cast<VkExecutionGraphPipelineScratchSizeAMDX *>( this )
```

<a id="sym-1962374"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58807 · function

```
std::tuple<StructureType const &,void * const &,DeviceSize const &,DeviceSize const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, minSize, maxSize, sizeGranularity . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 58807–58810

```
58809 Возвращает std::tie( sType, pNext, minSize, maxSize, sizeGranularity )
```

<a id="sym-1962375"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58814 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator <=>(ExecutionGraphPipelineScratchSizeAMDX const &) const
```

Явное объявление · строки 58814–58814

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962376"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58816 · function

```
bool VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator ==(ExecutionGraphPipelineScratchSizeAMDX const & rhs) const
```

AST · строки 58816–58824

```
58818 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
58819   Возвращает this->reflect() == rhs.reflect()
58820   Ветка препроцессора — # else
58821     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( minSize == rhs.minSize ) && ( maxSize == rhs.maxSize ) && ( sizeGranularity == rhs.sizeGranularity )
```

<a id="sym-1962377"></a>

## VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58826 · function

```
bool VULKAN_HPP_NAMESPACE::ExecutionGraphPipelineScratchSizeAMDX::operator !=(ExecutionGraphPipelineScratchSizeAMDX const & rhs) const
```

AST · строки 58826–58829

```
58828 Возвращает !operator==( rhs )
```

<a id="sym-1962378"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::ExportFenceCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58864 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::ExportFenceCreateInfo(ExternalFenceHandleTypeFlags handleTypes_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 58864–58868

```
58867 Пустое тело функции.
```

<a id="sym-1962379"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::ExportFenceCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58870 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::ExportFenceCreateInfo(ExportFenceCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962380"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::ExportFenceCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58872 · function

```
VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::ExportFenceCreateInfo(VkExportFenceCreateInfo const & rhs)
```

AST · строки 58872–58875

```
58873 Инициализирует — : ExportFenceCreateInfo( *reinterpret_cast<ExportFenceCreateInfo const *>( &rhs ) )
58874 Пустое тело функции.
```

<a id="sym-1962381"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58877 · prototype

```
ExportFenceCreateInfo & VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator =(ExportFenceCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962382"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58880 · function

```
ExportFenceCreateInfo & VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator =(VkExportFenceCreateInfo const & rhs)
```

Границы Ctags · строки 58880–58884

```
58882 Записывает в *this значение *reinterpret_cast<ExportFenceCreateInfo const *>( &rhs )
58883 Возвращает *this
```

<a id="sym-1962383"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58887 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportFenceCreateInfo & VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 58887–58891

```
58889 Записывает в pNext значение pNext_
58890 Возвращает *this
```

<a id="sym-1962384"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58893 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportFenceCreateInfo && VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 58893–58897

```
58895 Записывает в pNext значение pNext_
58896 Возвращает std::move( *this )
```

<a id="sym-1962385"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::setHandleTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58899 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportFenceCreateInfo & VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::setHandleTypes(ExternalFenceHandleTypeFlags handleTypes_)
```

Границы Ctags · строки 58899–58903

```
58901 Записывает в handleTypes значение handleTypes_
58902 Возвращает *this
```

<a id="sym-1962386"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::setHandleTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58905 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportFenceCreateInfo && VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::setHandleTypes(ExternalFenceHandleTypeFlags handleTypes_)
```

Границы Ctags · строки 58905–58909

```
58907 Записывает в handleTypes значение handleTypes_
58908 Возвращает std::move( *this )
```

<a id="sym-1962387"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator VkExportFenceCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58912 · function

```
VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator VkExportFenceCreateInfo const&() const
```

Границы Ctags · строки 58912–58915

```
58914 Возвращает *reinterpret_cast<const VkExportFenceCreateInfo *>( this )
```

<a id="sym-1962388"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator VkExportFenceCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58917 · function

```
VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator VkExportFenceCreateInfo&()
```

Границы Ctags · строки 58917–58920

```
58919 Возвращает *reinterpret_cast<VkExportFenceCreateInfo *>( this )
```

<a id="sym-1962389"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator VkExportFenceCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58922 · function

```
VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator VkExportFenceCreateInfo const*() const
```

Границы Ctags · строки 58922–58925

```
58924 Возвращает reinterpret_cast<const VkExportFenceCreateInfo *>( this )
```

<a id="sym-1962390"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator VkExportFenceCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58927 · function

```
VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator VkExportFenceCreateInfo*()
```

Границы Ctags · строки 58927–58930

```
58929 Возвращает reinterpret_cast<VkExportFenceCreateInfo *>( this )
```

<a id="sym-1962391"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58933 · function

```
std::tuple<StructureType const &,const void * const &,ExternalFenceHandleTypeFlags const &> VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, handleTypes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 58933–58936

```
58935 Возвращает std::tie( sType, pNext, handleTypes )
```

<a id="sym-1962392"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58940 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator <=>(ExportFenceCreateInfo const &) const
```

Явное объявление · строки 58940–58940

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962393"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58942 · function

```
bool VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator ==(ExportFenceCreateInfo const & rhs) const
```

AST · строки 58942–58949

```
58944 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
58945   Возвращает this->reflect() == rhs.reflect()
58946   Ветка препроцессора — # else
58947     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( handleTypes == rhs.handleTypes )
```

<a id="sym-1962394"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58951 · function

```
bool VULKAN_HPP_NAMESPACE::ExportFenceCreateInfo::operator !=(ExportFenceCreateInfo const & rhs) const
```

AST · строки 58951–58954

```
58953 Возвращает !operator==( rhs )
```

<a id="sym-1962395"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::ExportFenceWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 58990 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::ExportFenceWin32HandleInfoKHR(const SECURITY_ATTRIBUTES * pAttributes_={},DWORD dwAccess_={},LPCWSTR name_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 58990–58999

```
58998 Пустое тело функции.
```

<a id="sym-1962396"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::ExportFenceWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59001 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::ExportFenceWin32HandleInfoKHR(ExportFenceWin32HandleInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962397"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::ExportFenceWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59003 · function

```
VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::ExportFenceWin32HandleInfoKHR(VkExportFenceWin32HandleInfoKHR const & rhs)
```

AST · строки 59003–59006

```
59004 Инициализирует — : ExportFenceWin32HandleInfoKHR( *reinterpret_cast<ExportFenceWin32HandleInfoKHR const *>( &rhs ) )
59005 Пустое тело функции.
```

<a id="sym-1962398"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59008 · prototype

```
ExportFenceWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator =(ExportFenceWin32HandleInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962399"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59011 · function

```
ExportFenceWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator =(VkExportFenceWin32HandleInfoKHR const & rhs)
```

Границы Ctags · строки 59011–59015

```
59013 Записывает в *this значение *reinterpret_cast<ExportFenceWin32HandleInfoKHR const *>( &rhs )
59014 Возвращает *this
```

<a id="sym-1962400"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59018 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportFenceWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 59018–59022

```
59020 Записывает в pNext значение pNext_
59021 Возвращает *this
```

<a id="sym-1962401"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59024 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportFenceWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 59024–59028

```
59026 Записывает в pNext значение pNext_
59027 Возвращает std::move( *this )
```

<a id="sym-1962402"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::setPAttributes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59030 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportFenceWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::setPAttributes(const SECURITY_ATTRIBUTES * pAttributes_)
```

Границы Ctags · строки 59030–59034

```
59032 Записывает в pAttributes значение pAttributes_
59033 Возвращает *this
```

<a id="sym-1962403"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::setPAttributes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59036 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportFenceWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::setPAttributes(const SECURITY_ATTRIBUTES * pAttributes_)
```

Границы Ctags · строки 59036–59040

```
59038 Записывает в pAttributes значение pAttributes_
59039 Возвращает std::move( *this )
```

<a id="sym-1962404"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::setDwAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59042 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportFenceWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::setDwAccess(DWORD dwAccess_)
```

Границы Ctags · строки 59042–59046

```
59044 Записывает в dwAccess значение dwAccess_
59045 Возвращает *this
```

<a id="sym-1962405"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::setDwAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59048 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportFenceWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::setDwAccess(DWORD dwAccess_)
```

Границы Ctags · строки 59048–59052

```
59050 Записывает в dwAccess значение dwAccess_
59051 Возвращает std::move( *this )
```

<a id="sym-1962406"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::setName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59054 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportFenceWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::setName(LPCWSTR name_)
```

Границы Ctags · строки 59054–59058

```
59056 Записывает в name значение name_
59057 Возвращает *this
```

<a id="sym-1962407"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::setName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59060 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportFenceWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::setName(LPCWSTR name_)
```

Границы Ctags · строки 59060–59064

```
59062 Записывает в name значение name_
59063 Возвращает std::move( *this )
```

<a id="sym-1962408"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator VkExportFenceWin32HandleInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59067 · function

```
VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator VkExportFenceWin32HandleInfoKHR const&() const
```

Границы Ctags · строки 59067–59070

```
59069 Возвращает *reinterpret_cast<const VkExportFenceWin32HandleInfoKHR *>( this )
```

<a id="sym-1962409"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator VkExportFenceWin32HandleInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59072 · function

```
VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator VkExportFenceWin32HandleInfoKHR&()
```

Границы Ctags · строки 59072–59075

```
59074 Возвращает *reinterpret_cast<VkExportFenceWin32HandleInfoKHR *>( this )
```

<a id="sym-1962410"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator VkExportFenceWin32HandleInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59077 · function

```
VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator VkExportFenceWin32HandleInfoKHR const*() const
```

Границы Ctags · строки 59077–59080

```
59079 Возвращает reinterpret_cast<const VkExportFenceWin32HandleInfoKHR *>( this )
```

<a id="sym-1962411"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator VkExportFenceWin32HandleInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59082 · function

```
VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator VkExportFenceWin32HandleInfoKHR*()
```

Границы Ctags · строки 59082–59085

```
59084 Возвращает reinterpret_cast<VkExportFenceWin32HandleInfoKHR *>( this )
```

<a id="sym-1962412"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59089 · function

```
std::tuple<StructureType const &,const void * const &,const SECURITY_ATTRIBUTES * const &,DWORD const &,LPCWSTR const &> VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pAttributes, dwAccess, name . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59089–59092

```
59091 Возвращает std::tie( sType, pNext, pAttributes, dwAccess, name )
```

<a id="sym-1962413"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59096 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator <=>(ExportFenceWin32HandleInfoKHR const &) const
```

Явное объявление · строки 59096–59096

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962414"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59098 · function

```
bool VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator ==(ExportFenceWin32HandleInfoKHR const & rhs) const
```

AST · строки 59098–59105

```
59100 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
59101   Возвращает this->reflect() == rhs.reflect()
59102   Ветка препроцессора — # else
59103     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pAttributes == rhs.pAttributes ) && ( dwAccess == rhs.dwAccess ) && ( name == rhs.name )
```

<a id="sym-1962415"></a>

## VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59107 · function

```
bool VULKAN_HPP_NAMESPACE::ExportFenceWin32HandleInfoKHR::operator !=(ExportFenceWin32HandleInfoKHR const & rhs) const
```

AST · строки 59107–59110

```
59109 Возвращает !operator==( rhs )
```

<a id="sym-1962416"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::ExportMemoryAllocateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59145 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::ExportMemoryAllocateInfo(ExternalMemoryHandleTypeFlags handleTypes_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 59145–59149

```
59148 Пустое тело функции.
```

<a id="sym-1962417"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::ExportMemoryAllocateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59151 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::ExportMemoryAllocateInfo(ExportMemoryAllocateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962418"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::ExportMemoryAllocateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59153 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::ExportMemoryAllocateInfo(VkExportMemoryAllocateInfo const & rhs)
```

AST · строки 59153–59156

```
59154 Инициализирует — : ExportMemoryAllocateInfo( *reinterpret_cast<ExportMemoryAllocateInfo const *>( &rhs ) )
59155 Пустое тело функции.
```

<a id="sym-1962419"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59158 · prototype

```
ExportMemoryAllocateInfo & VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator =(ExportMemoryAllocateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962420"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59161 · function

```
ExportMemoryAllocateInfo & VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator =(VkExportMemoryAllocateInfo const & rhs)
```

Границы Ctags · строки 59161–59165

```
59163 Записывает в *this значение *reinterpret_cast<ExportMemoryAllocateInfo const *>( &rhs )
59164 Возвращает *this
```

<a id="sym-1962421"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59168 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryAllocateInfo & VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 59168–59172

```
59170 Записывает в pNext значение pNext_
59171 Возвращает *this
```

<a id="sym-1962422"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59174 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryAllocateInfo && VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 59174–59178

```
59176 Записывает в pNext значение pNext_
59177 Возвращает std::move( *this )
```

<a id="sym-1962423"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::setHandleTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59180 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryAllocateInfo & VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::setHandleTypes(ExternalMemoryHandleTypeFlags handleTypes_)
```

Границы Ctags · строки 59180–59184

```
59182 Записывает в handleTypes значение handleTypes_
59183 Возвращает *this
```

<a id="sym-1962424"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::setHandleTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59186 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryAllocateInfo && VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::setHandleTypes(ExternalMemoryHandleTypeFlags handleTypes_)
```

Границы Ctags · строки 59186–59190

```
59188 Записывает в handleTypes значение handleTypes_
59189 Возвращает std::move( *this )
```

<a id="sym-1962425"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator VkExportMemoryAllocateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59193 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator VkExportMemoryAllocateInfo const&() const
```

Границы Ctags · строки 59193–59196

```
59195 Возвращает *reinterpret_cast<const VkExportMemoryAllocateInfo *>( this )
```

<a id="sym-1962426"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator VkExportMemoryAllocateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59198 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator VkExportMemoryAllocateInfo&()
```

Границы Ctags · строки 59198–59201

```
59200 Возвращает *reinterpret_cast<VkExportMemoryAllocateInfo *>( this )
```

<a id="sym-1962427"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator VkExportMemoryAllocateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59203 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator VkExportMemoryAllocateInfo const*() const
```

Границы Ctags · строки 59203–59206

```
59205 Возвращает reinterpret_cast<const VkExportMemoryAllocateInfo *>( this )
```

<a id="sym-1962428"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator VkExportMemoryAllocateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59208 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator VkExportMemoryAllocateInfo*()
```

Границы Ctags · строки 59208–59211

```
59210 Возвращает reinterpret_cast<VkExportMemoryAllocateInfo *>( this )
```

<a id="sym-1962429"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59214 · function

```
std::tuple<StructureType const &,const void * const &,ExternalMemoryHandleTypeFlags const &> VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, handleTypes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59214–59217

```
59216 Возвращает std::tie( sType, pNext, handleTypes )
```

<a id="sym-1962430"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59221 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator <=>(ExportMemoryAllocateInfo const &) const
```

Явное объявление · строки 59221–59221

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962431"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59223 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator ==(ExportMemoryAllocateInfo const & rhs) const
```

AST · строки 59223–59230

```
59225 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
59226   Возвращает this->reflect() == rhs.reflect()
59227   Ветка препроцессора — # else
59228     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( handleTypes == rhs.handleTypes )
```

<a id="sym-1962432"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59232 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfo::operator !=(ExportMemoryAllocateInfo const & rhs) const
```

AST · строки 59232–59235

```
59234 Возвращает !operator==( rhs )
```

<a id="sym-1962433"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::ExportMemoryAllocateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59269 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::ExportMemoryAllocateInfoNV(ExternalMemoryHandleTypeFlagsNV handleTypes_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 59269–59273

```
59272 Пустое тело функции.
```

<a id="sym-1962434"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::ExportMemoryAllocateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59275 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::ExportMemoryAllocateInfoNV(ExportMemoryAllocateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962435"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::ExportMemoryAllocateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59277 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::ExportMemoryAllocateInfoNV(VkExportMemoryAllocateInfoNV const & rhs)
```

AST · строки 59277–59280

```
59278 Инициализирует — : ExportMemoryAllocateInfoNV( *reinterpret_cast<ExportMemoryAllocateInfoNV const *>( &rhs ) )
59279 Пустое тело функции.
```

<a id="sym-1962436"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59282 · prototype

```
ExportMemoryAllocateInfoNV & VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator =(ExportMemoryAllocateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962437"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59285 · function

```
ExportMemoryAllocateInfoNV & VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator =(VkExportMemoryAllocateInfoNV const & rhs)
```

Границы Ctags · строки 59285–59289

```
59287 Записывает в *this значение *reinterpret_cast<ExportMemoryAllocateInfoNV const *>( &rhs )
59288 Возвращает *this
```

<a id="sym-1962438"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59292 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryAllocateInfoNV & VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 59292–59296

```
59294 Записывает в pNext значение pNext_
59295 Возвращает *this
```

<a id="sym-1962439"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59298 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryAllocateInfoNV && VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 59298–59302

```
59300 Записывает в pNext значение pNext_
59301 Возвращает std::move( *this )
```

<a id="sym-1962440"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::setHandleTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59304 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryAllocateInfoNV & VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::setHandleTypes(ExternalMemoryHandleTypeFlagsNV handleTypes_)
```

Границы Ctags · строки 59304–59308

```
59306 Записывает в handleTypes значение handleTypes_
59307 Возвращает *this
```

<a id="sym-1962441"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::setHandleTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59310 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryAllocateInfoNV && VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::setHandleTypes(ExternalMemoryHandleTypeFlagsNV handleTypes_)
```

Границы Ctags · строки 59310–59314

```
59312 Записывает в handleTypes значение handleTypes_
59313 Возвращает std::move( *this )
```

<a id="sym-1962442"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator VkExportMemoryAllocateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59317 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator VkExportMemoryAllocateInfoNV const&() const
```

Границы Ctags · строки 59317–59320

```
59319 Возвращает *reinterpret_cast<const VkExportMemoryAllocateInfoNV *>( this )
```

<a id="sym-1962443"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator VkExportMemoryAllocateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59322 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator VkExportMemoryAllocateInfoNV&()
```

Границы Ctags · строки 59322–59325

```
59324 Возвращает *reinterpret_cast<VkExportMemoryAllocateInfoNV *>( this )
```

<a id="sym-1962444"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator VkExportMemoryAllocateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59327 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator VkExportMemoryAllocateInfoNV const*() const
```

Границы Ctags · строки 59327–59330

```
59329 Возвращает reinterpret_cast<const VkExportMemoryAllocateInfoNV *>( this )
```

<a id="sym-1962445"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator VkExportMemoryAllocateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59332 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator VkExportMemoryAllocateInfoNV*()
```

Границы Ctags · строки 59332–59335

```
59334 Возвращает reinterpret_cast<VkExportMemoryAllocateInfoNV *>( this )
```

<a id="sym-1962446"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59338 · function

```
std::tuple<StructureType const &,const void * const &,ExternalMemoryHandleTypeFlagsNV const &> VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, handleTypes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59338–59341

```
59340 Возвращает std::tie( sType, pNext, handleTypes )
```

<a id="sym-1962447"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59345 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator <=>(ExportMemoryAllocateInfoNV const &) const
```

Явное объявление · строки 59345–59345

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962448"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59347 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator ==(ExportMemoryAllocateInfoNV const & rhs) const
```

AST · строки 59347–59354

```
59349 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
59350   Возвращает this->reflect() == rhs.reflect()
59351   Ветка препроцессора — # else
59352     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( handleTypes == rhs.handleTypes )
```

<a id="sym-1962449"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59356 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMemoryAllocateInfoNV::operator !=(ExportMemoryAllocateInfoNV const & rhs) const
```

AST · строки 59356–59359

```
59358 Возвращает !operator==( rhs )
```

<a id="sym-1962450"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::ExportMemoryWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59393 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::ExportMemoryWin32HandleInfoKHR(const SECURITY_ATTRIBUTES * pAttributes_={},DWORD dwAccess_={},LPCWSTR name_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 59393–59402

```
59401 Пустое тело функции.
```

<a id="sym-1962451"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::ExportMemoryWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59404 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::ExportMemoryWin32HandleInfoKHR(ExportMemoryWin32HandleInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962452"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::ExportMemoryWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59406 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::ExportMemoryWin32HandleInfoKHR(VkExportMemoryWin32HandleInfoKHR const & rhs)
```

AST · строки 59406–59409

```
59407 Инициализирует — : ExportMemoryWin32HandleInfoKHR( *reinterpret_cast<ExportMemoryWin32HandleInfoKHR const *>( &rhs ) )
59408 Пустое тело функции.
```

<a id="sym-1962453"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59411 · prototype

```
ExportMemoryWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator =(ExportMemoryWin32HandleInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962454"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59414 · function

```
ExportMemoryWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator =(VkExportMemoryWin32HandleInfoKHR const & rhs)
```

Границы Ctags · строки 59414–59418

```
59416 Записывает в *this значение *reinterpret_cast<ExportMemoryWin32HandleInfoKHR const *>( &rhs )
59417 Возвращает *this
```

<a id="sym-1962455"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59421 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 59421–59425

```
59423 Записывает в pNext значение pNext_
59424 Возвращает *this
```

<a id="sym-1962456"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59427 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 59427–59431

```
59429 Записывает в pNext значение pNext_
59430 Возвращает std::move( *this )
```

<a id="sym-1962457"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::setPAttributes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59433 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::setPAttributes(const SECURITY_ATTRIBUTES * pAttributes_)
```

Границы Ctags · строки 59433–59437

```
59435 Записывает в pAttributes значение pAttributes_
59436 Возвращает *this
```

<a id="sym-1962458"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::setPAttributes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59439 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::setPAttributes(const SECURITY_ATTRIBUTES * pAttributes_)
```

Границы Ctags · строки 59439–59443

```
59441 Записывает в pAttributes значение pAttributes_
59442 Возвращает std::move( *this )
```

<a id="sym-1962459"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::setDwAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59445 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::setDwAccess(DWORD dwAccess_)
```

Границы Ctags · строки 59445–59449

```
59447 Записывает в dwAccess значение dwAccess_
59448 Возвращает *this
```

<a id="sym-1962460"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::setDwAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59451 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::setDwAccess(DWORD dwAccess_)
```

Границы Ctags · строки 59451–59455

```
59453 Записывает в dwAccess значение dwAccess_
59454 Возвращает std::move( *this )
```

<a id="sym-1962461"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::setName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59457 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::setName(LPCWSTR name_)
```

Границы Ctags · строки 59457–59461

```
59459 Записывает в name значение name_
59460 Возвращает *this
```

<a id="sym-1962462"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::setName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59463 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::setName(LPCWSTR name_)
```

Границы Ctags · строки 59463–59467

```
59465 Записывает в name значение name_
59466 Возвращает std::move( *this )
```

<a id="sym-1962463"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator VkExportMemoryWin32HandleInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59470 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator VkExportMemoryWin32HandleInfoKHR const&() const
```

Границы Ctags · строки 59470–59473

```
59472 Возвращает *reinterpret_cast<const VkExportMemoryWin32HandleInfoKHR *>( this )
```

<a id="sym-1962464"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator VkExportMemoryWin32HandleInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59475 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator VkExportMemoryWin32HandleInfoKHR&()
```

Границы Ctags · строки 59475–59478

```
59477 Возвращает *reinterpret_cast<VkExportMemoryWin32HandleInfoKHR *>( this )
```

<a id="sym-1962465"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator VkExportMemoryWin32HandleInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59480 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator VkExportMemoryWin32HandleInfoKHR const*() const
```

Границы Ctags · строки 59480–59483

```
59482 Возвращает reinterpret_cast<const VkExportMemoryWin32HandleInfoKHR *>( this )
```

<a id="sym-1962466"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator VkExportMemoryWin32HandleInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59485 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator VkExportMemoryWin32HandleInfoKHR*()
```

Границы Ctags · строки 59485–59488

```
59487 Возвращает reinterpret_cast<VkExportMemoryWin32HandleInfoKHR *>( this )
```

<a id="sym-1962467"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59492 · function

```
std::tuple<StructureType const &,const void * const &,const SECURITY_ATTRIBUTES * const &,DWORD const &,LPCWSTR const &> VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pAttributes, dwAccess, name . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59492–59495

```
59494 Возвращает std::tie( sType, pNext, pAttributes, dwAccess, name )
```

<a id="sym-1962468"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59499 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator <=>(ExportMemoryWin32HandleInfoKHR const &) const
```

Явное объявление · строки 59499–59499

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962469"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59501 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator ==(ExportMemoryWin32HandleInfoKHR const & rhs) const
```

AST · строки 59501–59508

```
59503 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
59504   Возвращает this->reflect() == rhs.reflect()
59505   Ветка препроцессора — # else
59506     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pAttributes == rhs.pAttributes ) && ( dwAccess == rhs.dwAccess ) && ( name == rhs.name )
```

<a id="sym-1962470"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59510 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoKHR::operator !=(ExportMemoryWin32HandleInfoKHR const & rhs) const
```

AST · строки 59510–59513

```
59512 Возвращает !operator==( rhs )
```

<a id="sym-1962471"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::ExportMemoryWin32HandleInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59551 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::ExportMemoryWin32HandleInfoNV(const SECURITY_ATTRIBUTES * pAttributes_={},DWORD dwAccess_={},const void * pNext_=nullptr)
```

AST · строки 59551–59556

```
59552 Инициализирует — : pNext{ pNext_ } , pAttributes{ pAttributes_ } , dwAccess{ dwAccess_ }
59555 Пустое тело функции.
```

<a id="sym-1962472"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::ExportMemoryWin32HandleInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59558 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::ExportMemoryWin32HandleInfoNV(ExportMemoryWin32HandleInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962473"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::ExportMemoryWin32HandleInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59560 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::ExportMemoryWin32HandleInfoNV(VkExportMemoryWin32HandleInfoNV const & rhs)
```

AST · строки 59560–59563

```
59561 Инициализирует — : ExportMemoryWin32HandleInfoNV( *reinterpret_cast<ExportMemoryWin32HandleInfoNV const *>( &rhs ) )
59562 Пустое тело функции.
```

<a id="sym-1962474"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59565 · prototype

```
ExportMemoryWin32HandleInfoNV & VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator =(ExportMemoryWin32HandleInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962475"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59568 · function

```
ExportMemoryWin32HandleInfoNV & VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator =(VkExportMemoryWin32HandleInfoNV const & rhs)
```

Границы Ctags · строки 59568–59572

```
59570 Записывает в *this значение *reinterpret_cast<ExportMemoryWin32HandleInfoNV const *>( &rhs )
59571 Возвращает *this
```

<a id="sym-1962476"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59575 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryWin32HandleInfoNV & VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 59575–59579

```
59577 Записывает в pNext значение pNext_
59578 Возвращает *this
```

<a id="sym-1962477"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59581 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryWin32HandleInfoNV && VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 59581–59585

```
59583 Записывает в pNext значение pNext_
59584 Возвращает std::move( *this )
```

<a id="sym-1962478"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::setPAttributes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59587 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryWin32HandleInfoNV & VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::setPAttributes(const SECURITY_ATTRIBUTES * pAttributes_)
```

Границы Ctags · строки 59587–59591

```
59589 Записывает в pAttributes значение pAttributes_
59590 Возвращает *this
```

<a id="sym-1962479"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::setPAttributes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59593 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryWin32HandleInfoNV && VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::setPAttributes(const SECURITY_ATTRIBUTES * pAttributes_)
```

Границы Ctags · строки 59593–59597

```
59595 Записывает в pAttributes значение pAttributes_
59596 Возвращает std::move( *this )
```

<a id="sym-1962480"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::setDwAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59599 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryWin32HandleInfoNV & VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::setDwAccess(DWORD dwAccess_)
```

Границы Ctags · строки 59599–59603

```
59601 Записывает в dwAccess значение dwAccess_
59602 Возвращает *this
```

<a id="sym-1962481"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::setDwAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59605 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMemoryWin32HandleInfoNV && VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::setDwAccess(DWORD dwAccess_)
```

Границы Ctags · строки 59605–59609

```
59607 Записывает в dwAccess значение dwAccess_
59608 Возвращает std::move( *this )
```

<a id="sym-1962482"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator VkExportMemoryWin32HandleInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59612 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator VkExportMemoryWin32HandleInfoNV const&() const
```

Границы Ctags · строки 59612–59615

```
59614 Возвращает *reinterpret_cast<const VkExportMemoryWin32HandleInfoNV *>( this )
```

<a id="sym-1962483"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator VkExportMemoryWin32HandleInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59617 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator VkExportMemoryWin32HandleInfoNV&()
```

Границы Ctags · строки 59617–59620

```
59619 Возвращает *reinterpret_cast<VkExportMemoryWin32HandleInfoNV *>( this )
```

<a id="sym-1962484"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator VkExportMemoryWin32HandleInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59622 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator VkExportMemoryWin32HandleInfoNV const*() const
```

Границы Ctags · строки 59622–59625

```
59624 Возвращает reinterpret_cast<const VkExportMemoryWin32HandleInfoNV *>( this )
```

<a id="sym-1962485"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator VkExportMemoryWin32HandleInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59627 · function

```
VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator VkExportMemoryWin32HandleInfoNV*()
```

Границы Ctags · строки 59627–59630

```
59629 Возвращает reinterpret_cast<VkExportMemoryWin32HandleInfoNV *>( this )
```

<a id="sym-1962486"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59633 · function

```
std::tuple<StructureType const &,const void * const &,const SECURITY_ATTRIBUTES * const &,DWORD const &> VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pAttributes, dwAccess . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59633–59636

```
59635 Возвращает std::tie( sType, pNext, pAttributes, dwAccess )
```

<a id="sym-1962487"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59640 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator <=>(ExportMemoryWin32HandleInfoNV const &) const
```

Явное объявление · строки 59640–59640

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962488"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59642 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator ==(ExportMemoryWin32HandleInfoNV const & rhs) const
```

AST · строки 59642–59649

```
59644 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
59645   Возвращает this->reflect() == rhs.reflect()
59646   Ветка препроцессора — # else
59647     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pAttributes == rhs.pAttributes ) && ( dwAccess == rhs.dwAccess )
```

<a id="sym-1962489"></a>

## VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59651 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMemoryWin32HandleInfoNV::operator !=(ExportMemoryWin32HandleInfoNV const & rhs) const
```

AST · строки 59651–59654

```
59653 Возвращает !operator==( rhs )
```

<a id="sym-1962490"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::ExportMetalBufferInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59689 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::ExportMetalBufferInfoEXT(DeviceMemory memory_={},MTLBuffer_id mtlBuffer_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 59689–59694

```
59693 Пустое тело функции.
```

<a id="sym-1962491"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::ExportMetalBufferInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59696 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::ExportMetalBufferInfoEXT(ExportMetalBufferInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962492"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::ExportMetalBufferInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59698 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::ExportMetalBufferInfoEXT(VkExportMetalBufferInfoEXT const & rhs)
```

AST · строки 59698–59701

```
59699 Инициализирует — : ExportMetalBufferInfoEXT( *reinterpret_cast<ExportMetalBufferInfoEXT const *>( &rhs ) )
59700 Пустое тело функции.
```

<a id="sym-1962493"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59703 · prototype

```
ExportMetalBufferInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator =(ExportMetalBufferInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962494"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59706 · function

```
ExportMetalBufferInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator =(VkExportMetalBufferInfoEXT const & rhs)
```

Границы Ctags · строки 59706–59710

```
59708 Записывает в *this значение *reinterpret_cast<ExportMetalBufferInfoEXT const *>( &rhs )
59709 Возвращает *this
```

<a id="sym-1962495"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59713 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalBufferInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 59713–59717

```
59715 Записывает в pNext значение pNext_
59716 Возвращает *this
```

<a id="sym-1962496"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59719 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalBufferInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 59719–59723

```
59721 Записывает в pNext значение pNext_
59722 Возвращает std::move( *this )
```

<a id="sym-1962497"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59725 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalBufferInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 59725–59729

```
59727 Записывает в memory значение memory_
59728 Возвращает *this
```

<a id="sym-1962498"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::setMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59731 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalBufferInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::setMemory(DeviceMemory memory_)
```

Границы Ctags · строки 59731–59735

```
59733 Записывает в memory значение memory_
59734 Возвращает std::move( *this )
```

<a id="sym-1962499"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::setMtlBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59737 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalBufferInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::setMtlBuffer(MTLBuffer_id mtlBuffer_)
```

Границы Ctags · строки 59737–59741

```
59739 Записывает в mtlBuffer значение mtlBuffer_
59740 Возвращает *this
```

<a id="sym-1962500"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::setMtlBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59743 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalBufferInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::setMtlBuffer(MTLBuffer_id mtlBuffer_)
```

Границы Ctags · строки 59743–59747

```
59745 Записывает в mtlBuffer значение mtlBuffer_
59746 Возвращает std::move( *this )
```

<a id="sym-1962501"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator VkExportMetalBufferInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59750 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator VkExportMetalBufferInfoEXT const&() const
```

Границы Ctags · строки 59750–59753

```
59752 Возвращает *reinterpret_cast<const VkExportMetalBufferInfoEXT *>( this )
```

<a id="sym-1962502"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator VkExportMetalBufferInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59755 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator VkExportMetalBufferInfoEXT&()
```

Границы Ctags · строки 59755–59758

```
59757 Возвращает *reinterpret_cast<VkExportMetalBufferInfoEXT *>( this )
```

<a id="sym-1962503"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator VkExportMetalBufferInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59760 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator VkExportMetalBufferInfoEXT const*() const
```

Границы Ctags · строки 59760–59763

```
59762 Возвращает reinterpret_cast<const VkExportMetalBufferInfoEXT *>( this )
```

<a id="sym-1962504"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator VkExportMetalBufferInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59765 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator VkExportMetalBufferInfoEXT*()
```

Границы Ctags · строки 59765–59768

```
59767 Возвращает reinterpret_cast<VkExportMetalBufferInfoEXT *>( this )
```

<a id="sym-1962505"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59771 · function

```
std::tuple<StructureType const &,const void * const &,DeviceMemory const &,MTLBuffer_id const &> VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, memory, mtlBuffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59771–59774

```
59773 Возвращает std::tie( sType, pNext, memory, mtlBuffer )
```

<a id="sym-1962506"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59778 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator <=>(ExportMetalBufferInfoEXT const &) const
```

Явное объявление · строки 59778–59778

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962507"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59780 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator ==(ExportMetalBufferInfoEXT const & rhs) const
```

AST · строки 59780–59787

```
59782 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
59783   Возвращает this->reflect() == rhs.reflect()
59784   Ветка препроцессора — # else
59785     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( memory == rhs.memory ) && ( mtlBuffer == rhs.mtlBuffer )
```

<a id="sym-1962508"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59789 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMetalBufferInfoEXT::operator !=(ExportMetalBufferInfoEXT const & rhs) const
```

AST · строки 59789–59792

```
59791 Возвращает !operator==( rhs )
```

<a id="sym-1962509"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::ExportMetalCommandQueueInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59829 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::ExportMetalCommandQueueInfoEXT(Queue queue_={},MTLCommandQueue_id mtlCommandQueue_={},const void * pNext_=nullptr)
```

AST · строки 59829–59834

```
59830 Инициализирует — : pNext{ pNext_ } , queue{ queue_ } , mtlCommandQueue{ mtlCommandQueue_ }
59833 Пустое тело функции.
```

<a id="sym-1962510"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::ExportMetalCommandQueueInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59836 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::ExportMetalCommandQueueInfoEXT(ExportMetalCommandQueueInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962511"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::ExportMetalCommandQueueInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59838 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::ExportMetalCommandQueueInfoEXT(VkExportMetalCommandQueueInfoEXT const & rhs)
```

AST · строки 59838–59841

```
59839 Инициализирует — : ExportMetalCommandQueueInfoEXT( *reinterpret_cast<ExportMetalCommandQueueInfoEXT const *>( &rhs ) )
59840 Пустое тело функции.
```

<a id="sym-1962512"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59843 · prototype

```
ExportMetalCommandQueueInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator =(ExportMetalCommandQueueInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962513"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59846 · function

```
ExportMetalCommandQueueInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator =(VkExportMetalCommandQueueInfoEXT const & rhs)
```

Границы Ctags · строки 59846–59850

```
59848 Записывает в *this значение *reinterpret_cast<ExportMetalCommandQueueInfoEXT const *>( &rhs )
59849 Возвращает *this
```

<a id="sym-1962514"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59853 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalCommandQueueInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 59853–59857

```
59855 Записывает в pNext значение pNext_
59856 Возвращает *this
```

<a id="sym-1962515"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59859 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalCommandQueueInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 59859–59863

```
59861 Записывает в pNext значение pNext_
59862 Возвращает std::move( *this )
```

<a id="sym-1962516"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::setQueue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59865 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalCommandQueueInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::setQueue(Queue queue_)
```

Границы Ctags · строки 59865–59869

```
59867 Записывает в queue значение queue_
59868 Возвращает *this
```

<a id="sym-1962517"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::setQueue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59871 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalCommandQueueInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::setQueue(Queue queue_)
```

Границы Ctags · строки 59871–59875

```
59873 Записывает в queue значение queue_
59874 Возвращает std::move( *this )
```

<a id="sym-1962518"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::setMtlCommandQueue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59877 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalCommandQueueInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::setMtlCommandQueue(MTLCommandQueue_id mtlCommandQueue_)
```

Границы Ctags · строки 59877–59881

```
59879 Записывает в mtlCommandQueue значение mtlCommandQueue_
59880 Возвращает *this
```

<a id="sym-1962519"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::setMtlCommandQueue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59883 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalCommandQueueInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::setMtlCommandQueue(MTLCommandQueue_id mtlCommandQueue_)
```

Границы Ctags · строки 59883–59887

```
59885 Записывает в mtlCommandQueue значение mtlCommandQueue_
59886 Возвращает std::move( *this )
```

<a id="sym-1962520"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator VkExportMetalCommandQueueInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59890 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator VkExportMetalCommandQueueInfoEXT const&() const
```

Границы Ctags · строки 59890–59893

```
59892 Возвращает *reinterpret_cast<const VkExportMetalCommandQueueInfoEXT *>( this )
```

<a id="sym-1962521"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator VkExportMetalCommandQueueInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59895 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator VkExportMetalCommandQueueInfoEXT&()
```

Границы Ctags · строки 59895–59898

```
59897 Возвращает *reinterpret_cast<VkExportMetalCommandQueueInfoEXT *>( this )
```

<a id="sym-1962522"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator VkExportMetalCommandQueueInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59900 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator VkExportMetalCommandQueueInfoEXT const*() const
```

Границы Ctags · строки 59900–59903

```
59902 Возвращает reinterpret_cast<const VkExportMetalCommandQueueInfoEXT *>( this )
```

<a id="sym-1962523"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator VkExportMetalCommandQueueInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59905 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator VkExportMetalCommandQueueInfoEXT*()
```

Границы Ctags · строки 59905–59908

```
59907 Возвращает reinterpret_cast<VkExportMetalCommandQueueInfoEXT *>( this )
```

<a id="sym-1962524"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59911 · function

```
std::tuple<StructureType const &,const void * const &,Queue const &,MTLCommandQueue_id const &> VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, queue, mtlCommandQueue . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59911–59914

```
59913 Возвращает std::tie( sType, pNext, queue, mtlCommandQueue )
```

<a id="sym-1962525"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59918 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator <=>(ExportMetalCommandQueueInfoEXT const &) const
```

Явное объявление · строки 59918–59918

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962526"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59920 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator ==(ExportMetalCommandQueueInfoEXT const & rhs) const
```

AST · строки 59920–59927

```
59922 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
59923   Возвращает this->reflect() == rhs.reflect()
59924   Ветка препроцессора — # else
59925     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( queue == rhs.queue ) && ( mtlCommandQueue == rhs.mtlCommandQueue )
```

<a id="sym-1962527"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59929 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMetalCommandQueueInfoEXT::operator !=(ExportMetalCommandQueueInfoEXT const & rhs) const
```

AST · строки 59929–59932

```
59931 Возвращает !operator==( rhs )
```

<a id="sym-1962528"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::ExportMetalDeviceInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59967 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::ExportMetalDeviceInfoEXT(MTLDevice_id mtlDevice_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 59967–59971

```
59970 Пустое тело функции.
```

<a id="sym-1962529"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::ExportMetalDeviceInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59973 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::ExportMetalDeviceInfoEXT(ExportMetalDeviceInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962530"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::ExportMetalDeviceInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59975 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::ExportMetalDeviceInfoEXT(VkExportMetalDeviceInfoEXT const & rhs)
```

AST · строки 59975–59978

```
59976 Инициализирует — : ExportMetalDeviceInfoEXT( *reinterpret_cast<ExportMetalDeviceInfoEXT const *>( &rhs ) )
59977 Пустое тело функции.
```

<a id="sym-1962531"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59980 · prototype

```
ExportMetalDeviceInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator =(ExportMetalDeviceInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962532"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59983 · function

```
ExportMetalDeviceInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator =(VkExportMetalDeviceInfoEXT const & rhs)
```

Границы Ctags · строки 59983–59987

```
59985 Записывает в *this значение *reinterpret_cast<ExportMetalDeviceInfoEXT const *>( &rhs )
59986 Возвращает *this
```

<a id="sym-1962533"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59990 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalDeviceInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 59990–59994

```
59992 Записывает в pNext значение pNext_
59993 Возвращает *this
```

<a id="sym-1962534"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 59996 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalDeviceInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 59996–60000

```
59998 Записывает в pNext значение pNext_
59999 Возвращает std::move( *this )
```

<a id="sym-1962535"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::setMtlDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60002 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalDeviceInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::setMtlDevice(MTLDevice_id mtlDevice_)
```

Границы Ctags · строки 60002–60006

```
60004 Записывает в mtlDevice значение mtlDevice_
60005 Возвращает *this
```

<a id="sym-1962536"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::setMtlDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60008 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalDeviceInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::setMtlDevice(MTLDevice_id mtlDevice_)
```

Границы Ctags · строки 60008–60012

```
60010 Записывает в mtlDevice значение mtlDevice_
60011 Возвращает std::move( *this )
```

<a id="sym-1962537"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator VkExportMetalDeviceInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60015 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator VkExportMetalDeviceInfoEXT const&() const
```

Границы Ctags · строки 60015–60018

```
60017 Возвращает *reinterpret_cast<const VkExportMetalDeviceInfoEXT *>( this )
```

<a id="sym-1962538"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator VkExportMetalDeviceInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60020 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator VkExportMetalDeviceInfoEXT&()
```

Границы Ctags · строки 60020–60023

```
60022 Возвращает *reinterpret_cast<VkExportMetalDeviceInfoEXT *>( this )
```

<a id="sym-1962539"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator VkExportMetalDeviceInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60025 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator VkExportMetalDeviceInfoEXT const*() const
```

Границы Ctags · строки 60025–60028

```
60027 Возвращает reinterpret_cast<const VkExportMetalDeviceInfoEXT *>( this )
```

<a id="sym-1962540"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator VkExportMetalDeviceInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60030 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator VkExportMetalDeviceInfoEXT*()
```

Границы Ctags · строки 60030–60033

```
60032 Возвращает reinterpret_cast<VkExportMetalDeviceInfoEXT *>( this )
```

<a id="sym-1962541"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60036 · function

```
std::tuple<StructureType const &,const void * const &,MTLDevice_id const &> VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, mtlDevice . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60036–60039

```
60038 Возвращает std::tie( sType, pNext, mtlDevice )
```

<a id="sym-1962542"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60043 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator <=>(ExportMetalDeviceInfoEXT const &) const
```

Явное объявление · строки 60043–60043

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962543"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60045 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator ==(ExportMetalDeviceInfoEXT const & rhs) const
```

AST · строки 60045–60052

```
60047 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
60048   Возвращает this->reflect() == rhs.reflect()
60049   Ветка препроцессора — # else
60050     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( mtlDevice == rhs.mtlDevice )
```

<a id="sym-1962544"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60054 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMetalDeviceInfoEXT::operator !=(ExportMetalDeviceInfoEXT const & rhs) const
```

AST · строки 60054–60057

```
60056 Возвращает !operator==( rhs )
```

<a id="sym-1962545"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::ExportMetalIOSurfaceInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60091 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::ExportMetalIOSurfaceInfoEXT(Image image_={},IOSurfaceRef ioSurface_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 60091–60096

```
60095 Пустое тело функции.
```

<a id="sym-1962546"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::ExportMetalIOSurfaceInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60098 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::ExportMetalIOSurfaceInfoEXT(ExportMetalIOSurfaceInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962547"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::ExportMetalIOSurfaceInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60100 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::ExportMetalIOSurfaceInfoEXT(VkExportMetalIOSurfaceInfoEXT const & rhs)
```

AST · строки 60100–60103

```
60101 Инициализирует — : ExportMetalIOSurfaceInfoEXT( *reinterpret_cast<ExportMetalIOSurfaceInfoEXT const *>( &rhs ) )
60102 Пустое тело функции.
```

<a id="sym-1962548"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60105 · prototype

```
ExportMetalIOSurfaceInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator =(ExportMetalIOSurfaceInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962549"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60108 · function

```
ExportMetalIOSurfaceInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator =(VkExportMetalIOSurfaceInfoEXT const & rhs)
```

Границы Ctags · строки 60108–60112

```
60110 Записывает в *this значение *reinterpret_cast<ExportMetalIOSurfaceInfoEXT const *>( &rhs )
60111 Возвращает *this
```

<a id="sym-1962550"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60115 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalIOSurfaceInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 60115–60119

```
60117 Записывает в pNext значение pNext_
60118 Возвращает *this
```

<a id="sym-1962551"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60121 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalIOSurfaceInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 60121–60125

```
60123 Записывает в pNext значение pNext_
60124 Возвращает std::move( *this )
```

<a id="sym-1962552"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::setImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60127 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalIOSurfaceInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::setImage(Image image_)
```

Границы Ctags · строки 60127–60131

```
60129 Записывает в image значение image_
60130 Возвращает *this
```

<a id="sym-1962553"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::setImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60133 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalIOSurfaceInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::setImage(Image image_)
```

Границы Ctags · строки 60133–60137

```
60135 Записывает в image значение image_
60136 Возвращает std::move( *this )
```

<a id="sym-1962554"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::setIoSurface

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60139 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalIOSurfaceInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::setIoSurface(IOSurfaceRef ioSurface_)
```

Границы Ctags · строки 60139–60143

```
60141 Записывает в ioSurface значение ioSurface_
60142 Возвращает *this
```

<a id="sym-1962555"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::setIoSurface

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60145 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalIOSurfaceInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::setIoSurface(IOSurfaceRef ioSurface_)
```

Границы Ctags · строки 60145–60149

```
60147 Записывает в ioSurface значение ioSurface_
60148 Возвращает std::move( *this )
```

<a id="sym-1962556"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator VkExportMetalIOSurfaceInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60152 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator VkExportMetalIOSurfaceInfoEXT const&() const
```

Границы Ctags · строки 60152–60155

```
60154 Возвращает *reinterpret_cast<const VkExportMetalIOSurfaceInfoEXT *>( this )
```

<a id="sym-1962557"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator VkExportMetalIOSurfaceInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60157 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator VkExportMetalIOSurfaceInfoEXT&()
```

Границы Ctags · строки 60157–60160

```
60159 Возвращает *reinterpret_cast<VkExportMetalIOSurfaceInfoEXT *>( this )
```

<a id="sym-1962558"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator VkExportMetalIOSurfaceInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60162 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator VkExportMetalIOSurfaceInfoEXT const*() const
```

Границы Ctags · строки 60162–60165

```
60164 Возвращает reinterpret_cast<const VkExportMetalIOSurfaceInfoEXT *>( this )
```

<a id="sym-1962559"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator VkExportMetalIOSurfaceInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60167 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator VkExportMetalIOSurfaceInfoEXT*()
```

Границы Ctags · строки 60167–60170

```
60169 Возвращает reinterpret_cast<VkExportMetalIOSurfaceInfoEXT *>( this )
```

<a id="sym-1962560"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60173 · function

```
std::tuple<StructureType const &,const void * const &,Image const &,IOSurfaceRef const &> VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, image, ioSurface . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60173–60176

```
60175 Возвращает std::tie( sType, pNext, image, ioSurface )
```

<a id="sym-1962561"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60180 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator <=>(ExportMetalIOSurfaceInfoEXT const &) const
```

Явное объявление · строки 60180–60180

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962562"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60182 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator ==(ExportMetalIOSurfaceInfoEXT const & rhs) const
```

AST · строки 60182–60189

```
60184 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
60185   Возвращает this->reflect() == rhs.reflect()
60186   Ветка препроцессора — # else
60187     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( image == rhs.image ) && ( ioSurface == rhs.ioSurface )
```

<a id="sym-1962563"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60191 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMetalIOSurfaceInfoEXT::operator !=(ExportMetalIOSurfaceInfoEXT const & rhs) const
```

AST · строки 60191–60194

```
60193 Возвращает !operator==( rhs )
```

<a id="sym-1962564"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::ExportMetalObjectCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60230 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::ExportMetalObjectCreateInfoEXT(ExportMetalObjectTypeFlagBitsEXT exportObjectType_=ExportMetalObjectTypeFlagBitsEXT::eMetalDevice,const void * pNext_=nullptr)
```

Границы Ctags · строки 60230–60235

```
60234 Пустое тело функции.
```

<a id="sym-1962565"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::ExportMetalObjectCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60237 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::ExportMetalObjectCreateInfoEXT(ExportMetalObjectCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962566"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::ExportMetalObjectCreateInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60239 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::ExportMetalObjectCreateInfoEXT(VkExportMetalObjectCreateInfoEXT const & rhs)
```

AST · строки 60239–60242

```
60240 Инициализирует — : ExportMetalObjectCreateInfoEXT( *reinterpret_cast<ExportMetalObjectCreateInfoEXT const *>( &rhs ) )
60241 Пустое тело функции.
```

<a id="sym-1962567"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60244 · prototype

```
ExportMetalObjectCreateInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator =(ExportMetalObjectCreateInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962568"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60247 · function

```
ExportMetalObjectCreateInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator =(VkExportMetalObjectCreateInfoEXT const & rhs)
```

Границы Ctags · строки 60247–60251

```
60249 Записывает в *this значение *reinterpret_cast<ExportMetalObjectCreateInfoEXT const *>( &rhs )
60250 Возвращает *this
```

<a id="sym-1962569"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60254 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalObjectCreateInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 60254–60258

```
60256 Записывает в pNext значение pNext_
60257 Возвращает *this
```

<a id="sym-1962570"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60260 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalObjectCreateInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 60260–60264

```
60262 Записывает в pNext значение pNext_
60263 Возвращает std::move( *this )
```

<a id="sym-1962571"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::setExportObjectType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60266 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalObjectCreateInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::setExportObjectType(ExportMetalObjectTypeFlagBitsEXT exportObjectType_)
```

Границы Ctags · строки 60266–60270

```
60268 Записывает в exportObjectType значение exportObjectType_
60269 Возвращает *this
```

<a id="sym-1962572"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::setExportObjectType

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60272 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalObjectCreateInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::setExportObjectType(ExportMetalObjectTypeFlagBitsEXT exportObjectType_)
```

Границы Ctags · строки 60272–60276

```
60274 Записывает в exportObjectType значение exportObjectType_
60275 Возвращает std::move( *this )
```

<a id="sym-1962573"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator VkExportMetalObjectCreateInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60279 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator VkExportMetalObjectCreateInfoEXT const&() const
```

Границы Ctags · строки 60279–60282

```
60281 Возвращает *reinterpret_cast<const VkExportMetalObjectCreateInfoEXT *>( this )
```

<a id="sym-1962574"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator VkExportMetalObjectCreateInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60284 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator VkExportMetalObjectCreateInfoEXT&()
```

Границы Ctags · строки 60284–60287

```
60286 Возвращает *reinterpret_cast<VkExportMetalObjectCreateInfoEXT *>( this )
```

<a id="sym-1962575"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator VkExportMetalObjectCreateInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60289 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator VkExportMetalObjectCreateInfoEXT const*() const
```

Границы Ctags · строки 60289–60292

```
60291 Возвращает reinterpret_cast<const VkExportMetalObjectCreateInfoEXT *>( this )
```

<a id="sym-1962576"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator VkExportMetalObjectCreateInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60294 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator VkExportMetalObjectCreateInfoEXT*()
```

Границы Ctags · строки 60294–60297

```
60296 Возвращает reinterpret_cast<VkExportMetalObjectCreateInfoEXT *>( this )
```

<a id="sym-1962577"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60300 · function

```
std::tuple<StructureType const &,const void * const &,ExportMetalObjectTypeFlagBitsEXT const &> VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, exportObjectType . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60300–60303

```
60302 Возвращает std::tie( sType, pNext, exportObjectType )
```

<a id="sym-1962578"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60307 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator <=>(ExportMetalObjectCreateInfoEXT const &) const
```

Явное объявление · строки 60307–60307

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962579"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60309 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator ==(ExportMetalObjectCreateInfoEXT const & rhs) const
```

AST · строки 60309–60316

```
60311 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
60312   Возвращает this->reflect() == rhs.reflect()
60313   Ветка препроцессора — # else
60314     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( exportObjectType == rhs.exportObjectType )
```

<a id="sym-1962580"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60318 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMetalObjectCreateInfoEXT::operator !=(ExportMetalObjectCreateInfoEXT const & rhs) const
```

AST · строки 60318–60321

```
60320 Возвращает !operator==( rhs )
```

<a id="sym-1962581"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::ExportMetalObjectsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60355 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::ExportMetalObjectsInfoEXT(const void * pNext_=nullptr)
```

Границы Ctags · строки 60355–60355

```
60355 Пустое тело функции.
```

<a id="sym-1962582"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::ExportMetalObjectsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60357 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::ExportMetalObjectsInfoEXT(ExportMetalObjectsInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962583"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::ExportMetalObjectsInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60359 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::ExportMetalObjectsInfoEXT(VkExportMetalObjectsInfoEXT const & rhs)
```

AST · строки 60359–60362

```
60360 Инициализирует — : ExportMetalObjectsInfoEXT( *reinterpret_cast<ExportMetalObjectsInfoEXT const *>( &rhs ) )
60361 Пустое тело функции.
```

<a id="sym-1962584"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60364 · prototype

```
ExportMetalObjectsInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator =(ExportMetalObjectsInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962585"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60367 · function

```
ExportMetalObjectsInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator =(VkExportMetalObjectsInfoEXT const & rhs)
```

Границы Ctags · строки 60367–60371

```
60369 Записывает в *this значение *reinterpret_cast<ExportMetalObjectsInfoEXT const *>( &rhs )
60370 Возвращает *this
```

<a id="sym-1962586"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60374 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalObjectsInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 60374–60378

```
60376 Записывает в pNext значение pNext_
60377 Возвращает *this
```

<a id="sym-1962587"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60380 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalObjectsInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 60380–60384

```
60382 Записывает в pNext значение pNext_
60383 Возвращает std::move( *this )
```

<a id="sym-1962588"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator VkExportMetalObjectsInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60387 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator VkExportMetalObjectsInfoEXT const&() const
```

Границы Ctags · строки 60387–60390

```
60389 Возвращает *reinterpret_cast<const VkExportMetalObjectsInfoEXT *>( this )
```

<a id="sym-1962589"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator VkExportMetalObjectsInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60392 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator VkExportMetalObjectsInfoEXT&()
```

Границы Ctags · строки 60392–60395

```
60394 Возвращает *reinterpret_cast<VkExportMetalObjectsInfoEXT *>( this )
```

<a id="sym-1962590"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator VkExportMetalObjectsInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60397 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator VkExportMetalObjectsInfoEXT const*() const
```

Границы Ctags · строки 60397–60400

```
60399 Возвращает reinterpret_cast<const VkExportMetalObjectsInfoEXT *>( this )
```

<a id="sym-1962591"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator VkExportMetalObjectsInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60402 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator VkExportMetalObjectsInfoEXT*()
```

Границы Ctags · строки 60402–60405

```
60404 Возвращает reinterpret_cast<VkExportMetalObjectsInfoEXT *>( this )
```

<a id="sym-1962592"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60408 · function

```
std::tuple<StructureType const &,const void * const &> VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60408–60411

```
60410 Возвращает std::tie( sType, pNext )
```

<a id="sym-1962593"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60415 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator <=>(ExportMetalObjectsInfoEXT const &) const
```

Явное объявление · строки 60415–60415

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962594"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60417 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator ==(ExportMetalObjectsInfoEXT const & rhs) const
```

AST · строки 60417–60424

```
60419 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
60420   Возвращает this->reflect() == rhs.reflect()
60421   Ветка препроцессора — # else
60422     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext )
```

<a id="sym-1962595"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60426 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMetalObjectsInfoEXT::operator !=(ExportMetalObjectsInfoEXT const & rhs) const
```

AST · строки 60426–60429

```
60428 Возвращает !operator==( rhs )
```

<a id="sym-1962596"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::ExportMetalSharedEventInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60463 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::ExportMetalSharedEventInfoEXT(Semaphore semaphore_={},Event event_={},MTLSharedEvent_id mtlSharedEvent_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 60463–60472

```
60471 Пустое тело функции.
```

<a id="sym-1962597"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::ExportMetalSharedEventInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60474 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::ExportMetalSharedEventInfoEXT(ExportMetalSharedEventInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962598"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::ExportMetalSharedEventInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60476 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::ExportMetalSharedEventInfoEXT(VkExportMetalSharedEventInfoEXT const & rhs)
```

AST · строки 60476–60479

```
60477 Инициализирует — : ExportMetalSharedEventInfoEXT( *reinterpret_cast<ExportMetalSharedEventInfoEXT const *>( &rhs ) )
60478 Пустое тело функции.
```

<a id="sym-1962599"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60481 · prototype

```
ExportMetalSharedEventInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator =(ExportMetalSharedEventInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962600"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60484 · function

```
ExportMetalSharedEventInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator =(VkExportMetalSharedEventInfoEXT const & rhs)
```

Границы Ctags · строки 60484–60488

```
60486 Записывает в *this значение *reinterpret_cast<ExportMetalSharedEventInfoEXT const *>( &rhs )
60487 Возвращает *this
```

<a id="sym-1962601"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60491 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalSharedEventInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 60491–60495

```
60493 Записывает в pNext значение pNext_
60494 Возвращает *this
```

<a id="sym-1962602"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60497 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalSharedEventInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 60497–60501

```
60499 Записывает в pNext значение pNext_
60500 Возвращает std::move( *this )
```

<a id="sym-1962603"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60503 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalSharedEventInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 60503–60507

```
60505 Записывает в semaphore значение semaphore_
60506 Возвращает *this
```

<a id="sym-1962604"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::setSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60509 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalSharedEventInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::setSemaphore(Semaphore semaphore_)
```

Границы Ctags · строки 60509–60513

```
60511 Записывает в semaphore значение semaphore_
60512 Возвращает std::move( *this )
```

<a id="sym-1962605"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::setEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60515 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalSharedEventInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::setEvent(Event event_)
```

Границы Ctags · строки 60515–60519

```
60517 Записывает в event значение event_
60518 Возвращает *this
```

<a id="sym-1962606"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::setEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60521 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalSharedEventInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::setEvent(Event event_)
```

Границы Ctags · строки 60521–60525

```
60523 Записывает в event значение event_
60524 Возвращает std::move( *this )
```

<a id="sym-1962607"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::setMtlSharedEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60527 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalSharedEventInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::setMtlSharedEvent(MTLSharedEvent_id mtlSharedEvent_)
```

Границы Ctags · строки 60527–60531

```
60529 Записывает в mtlSharedEvent значение mtlSharedEvent_
60530 Возвращает *this
```

<a id="sym-1962608"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::setMtlSharedEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60533 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalSharedEventInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::setMtlSharedEvent(MTLSharedEvent_id mtlSharedEvent_)
```

Границы Ctags · строки 60533–60537

```
60535 Записывает в mtlSharedEvent значение mtlSharedEvent_
60536 Возвращает std::move( *this )
```

<a id="sym-1962609"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator VkExportMetalSharedEventInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60540 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator VkExportMetalSharedEventInfoEXT const&() const
```

Границы Ctags · строки 60540–60543

```
60542 Возвращает *reinterpret_cast<const VkExportMetalSharedEventInfoEXT *>( this )
```

<a id="sym-1962610"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator VkExportMetalSharedEventInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60545 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator VkExportMetalSharedEventInfoEXT&()
```

Границы Ctags · строки 60545–60548

```
60547 Возвращает *reinterpret_cast<VkExportMetalSharedEventInfoEXT *>( this )
```

<a id="sym-1962611"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator VkExportMetalSharedEventInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60550 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator VkExportMetalSharedEventInfoEXT const*() const
```

Границы Ctags · строки 60550–60553

```
60552 Возвращает reinterpret_cast<const VkExportMetalSharedEventInfoEXT *>( this )
```

<a id="sym-1962612"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator VkExportMetalSharedEventInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60555 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator VkExportMetalSharedEventInfoEXT*()
```

Границы Ctags · строки 60555–60558

```
60557 Возвращает reinterpret_cast<VkExportMetalSharedEventInfoEXT *>( this )
```

<a id="sym-1962613"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60561 · function

```
std::tuple<StructureType const &,const void * const &,Semaphore const &,Event const &,MTLSharedEvent_id const &> VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, semaphore, event, mtlSharedEvent . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60561–60564

```
60563 Возвращает std::tie( sType, pNext, semaphore, event, mtlSharedEvent )
```

<a id="sym-1962614"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60568 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator <=>(ExportMetalSharedEventInfoEXT const &) const
```

Явное объявление · строки 60568–60568

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962615"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60570 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator ==(ExportMetalSharedEventInfoEXT const & rhs) const
```

AST · строки 60570–60578

```
60572 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
60573   Возвращает this->reflect() == rhs.reflect()
60574   Ветка препроцессора — # else
60575     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( semaphore == rhs.semaphore ) && ( event == rhs.event ) && ( mtlSharedEvent == rhs.mtlSharedEvent )
```

<a id="sym-1962616"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60580 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMetalSharedEventInfoEXT::operator !=(ExportMetalSharedEventInfoEXT const & rhs) const
```

AST · строки 60580–60583

```
60582 Возвращает !operator==( rhs )
```

<a id="sym-1962617"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::ExportMetalTextureInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60619 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::ExportMetalTextureInfoEXT(Image image_={},ImageView imageView_={},BufferView bufferView_={},ImageAspectFlagBits plane_=ImageAspectFlagBits::eColor,MTLTexture_id mtlTexture_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 60619–60632

```
60631 Пустое тело функции.
```

<a id="sym-1962618"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::ExportMetalTextureInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60634 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::ExportMetalTextureInfoEXT(ExportMetalTextureInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962619"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::ExportMetalTextureInfoEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60636 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::ExportMetalTextureInfoEXT(VkExportMetalTextureInfoEXT const & rhs)
```

AST · строки 60636–60639

```
60637 Инициализирует — : ExportMetalTextureInfoEXT( *reinterpret_cast<ExportMetalTextureInfoEXT const *>( &rhs ) )
60638 Пустое тело функции.
```

<a id="sym-1962620"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60641 · prototype

```
ExportMetalTextureInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator =(ExportMetalTextureInfoEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962621"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60644 · function

```
ExportMetalTextureInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator =(VkExportMetalTextureInfoEXT const & rhs)
```

Границы Ctags · строки 60644–60648

```
60646 Записывает в *this значение *reinterpret_cast<ExportMetalTextureInfoEXT const *>( &rhs )
60647 Возвращает *this
```

<a id="sym-1962622"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60651 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalTextureInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 60651–60655

```
60653 Записывает в pNext значение pNext_
60654 Возвращает *this
```

<a id="sym-1962623"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60657 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalTextureInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 60657–60661

```
60659 Записывает в pNext значение pNext_
60660 Возвращает std::move( *this )
```

<a id="sym-1962624"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60663 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalTextureInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setImage(Image image_)
```

Границы Ctags · строки 60663–60667

```
60665 Записывает в image значение image_
60666 Возвращает *this
```

<a id="sym-1962625"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60669 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalTextureInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setImage(Image image_)
```

Границы Ctags · строки 60669–60673

```
60671 Записывает в image значение image_
60672 Возвращает std::move( *this )
```

<a id="sym-1962626"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60675 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalTextureInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setImageView(ImageView imageView_)
```

Границы Ctags · строки 60675–60679

```
60677 Записывает в imageView значение imageView_
60678 Возвращает *this
```

<a id="sym-1962627"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60681 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalTextureInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setImageView(ImageView imageView_)
```

Границы Ctags · строки 60681–60685

```
60683 Записывает в imageView значение imageView_
60684 Возвращает std::move( *this )
```

<a id="sym-1962628"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setBufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60687 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalTextureInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setBufferView(BufferView bufferView_)
```

Границы Ctags · строки 60687–60691

```
60689 Записывает в bufferView значение bufferView_
60690 Возвращает *this
```

<a id="sym-1962629"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setBufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60693 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalTextureInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setBufferView(BufferView bufferView_)
```

Границы Ctags · строки 60693–60697

```
60695 Записывает в bufferView значение bufferView_
60696 Возвращает std::move( *this )
```

<a id="sym-1962630"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setPlane

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60699 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalTextureInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setPlane(ImageAspectFlagBits plane_)
```

Границы Ctags · строки 60699–60703

```
60701 Записывает в plane значение plane_
60702 Возвращает *this
```

<a id="sym-1962631"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setPlane

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60705 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalTextureInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setPlane(ImageAspectFlagBits plane_)
```

Границы Ctags · строки 60705–60709

```
60707 Записывает в plane значение plane_
60708 Возвращает std::move( *this )
```

<a id="sym-1962632"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setMtlTexture

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60711 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalTextureInfoEXT & VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setMtlTexture(MTLTexture_id mtlTexture_)
```

Границы Ctags · строки 60711–60715

```
60713 Записывает в mtlTexture значение mtlTexture_
60714 Возвращает *this
```

<a id="sym-1962633"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setMtlTexture

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60717 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportMetalTextureInfoEXT && VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::setMtlTexture(MTLTexture_id mtlTexture_)
```

Границы Ctags · строки 60717–60721

```
60719 Записывает в mtlTexture значение mtlTexture_
60720 Возвращает std::move( *this )
```

<a id="sym-1962634"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator VkExportMetalTextureInfoEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60724 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator VkExportMetalTextureInfoEXT const&() const
```

Границы Ctags · строки 60724–60727

```
60726 Возвращает *reinterpret_cast<const VkExportMetalTextureInfoEXT *>( this )
```

<a id="sym-1962635"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator VkExportMetalTextureInfoEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60729 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator VkExportMetalTextureInfoEXT&()
```

Границы Ctags · строки 60729–60732

```
60731 Возвращает *reinterpret_cast<VkExportMetalTextureInfoEXT *>( this )
```

<a id="sym-1962636"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator VkExportMetalTextureInfoEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60734 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator VkExportMetalTextureInfoEXT const*() const
```

Границы Ctags · строки 60734–60737

```
60736 Возвращает reinterpret_cast<const VkExportMetalTextureInfoEXT *>( this )
```

<a id="sym-1962637"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator VkExportMetalTextureInfoEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60739 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator VkExportMetalTextureInfoEXT*()
```

Границы Ctags · строки 60739–60742

```
60741 Возвращает reinterpret_cast<VkExportMetalTextureInfoEXT *>( this )
```

<a id="sym-1962638"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60752 · function

```
VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, image, imageView, bufferView, plane, mtlTexture . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60752–60755

```
60754 Возвращает std::tie( sType, pNext, image, imageView, bufferView, plane, mtlTexture )
```

<a id="sym-1962639"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60759 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator <=>(ExportMetalTextureInfoEXT const &) const
```

Явное объявление · строки 60759–60759

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962640"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60761 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator ==(ExportMetalTextureInfoEXT const & rhs) const
```

AST · строки 60761–60769

```
60763 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
60764   Возвращает this->reflect() == rhs.reflect()
60765   Ветка препроцессора — # else
60766     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( image == rhs.image ) && ( imageView == rhs.imageView ) && ( bufferView == rhs.bufferView ) && ( plane == rhs.plane ) && ( mtlTexture == rhs.mtlTexture )
```

<a id="sym-1962641"></a>

## VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60771 · function

```
bool VULKAN_HPP_NAMESPACE::ExportMetalTextureInfoEXT::operator !=(ExportMetalTextureInfoEXT const & rhs) const
```

AST · строки 60771–60774

```
60773 Возвращает !operator==( rhs )
```

<a id="sym-1962642"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::ExportSemaphoreCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60811 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::ExportSemaphoreCreateInfo(ExternalSemaphoreHandleTypeFlags handleTypes_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 60811–60815

```
60814 Пустое тело функции.
```

<a id="sym-1962643"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::ExportSemaphoreCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60817 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::ExportSemaphoreCreateInfo(ExportSemaphoreCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962644"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::ExportSemaphoreCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60819 · function

```
VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::ExportSemaphoreCreateInfo(VkExportSemaphoreCreateInfo const & rhs)
```

AST · строки 60819–60822

```
60820 Инициализирует — : ExportSemaphoreCreateInfo( *reinterpret_cast<ExportSemaphoreCreateInfo const *>( &rhs ) )
60821 Пустое тело функции.
```

<a id="sym-1962645"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60824 · prototype

```
ExportSemaphoreCreateInfo & VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator =(ExportSemaphoreCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962646"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60827 · function

```
ExportSemaphoreCreateInfo & VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator =(VkExportSemaphoreCreateInfo const & rhs)
```

Границы Ctags · строки 60827–60831

```
60829 Записывает в *this значение *reinterpret_cast<ExportSemaphoreCreateInfo const *>( &rhs )
60830 Возвращает *this
```

<a id="sym-1962647"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60834 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportSemaphoreCreateInfo & VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 60834–60838

```
60836 Записывает в pNext значение pNext_
60837 Возвращает *this
```

<a id="sym-1962648"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60840 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportSemaphoreCreateInfo && VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 60840–60844

```
60842 Записывает в pNext значение pNext_
60843 Возвращает std::move( *this )
```

<a id="sym-1962649"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::setHandleTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60846 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportSemaphoreCreateInfo & VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::setHandleTypes(ExternalSemaphoreHandleTypeFlags handleTypes_)
```

Границы Ctags · строки 60846–60850

```
60848 Записывает в handleTypes значение handleTypes_
60849 Возвращает *this
```

<a id="sym-1962650"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::setHandleTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60852 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportSemaphoreCreateInfo && VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::setHandleTypes(ExternalSemaphoreHandleTypeFlags handleTypes_)
```

Границы Ctags · строки 60852–60856

```
60854 Записывает в handleTypes значение handleTypes_
60855 Возвращает std::move( *this )
```

<a id="sym-1962651"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator VkExportSemaphoreCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60859 · function

```
VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator VkExportSemaphoreCreateInfo const&() const
```

Границы Ctags · строки 60859–60862

```
60861 Возвращает *reinterpret_cast<const VkExportSemaphoreCreateInfo *>( this )
```

<a id="sym-1962652"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator VkExportSemaphoreCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60864 · function

```
VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator VkExportSemaphoreCreateInfo&()
```

Границы Ctags · строки 60864–60867

```
60866 Возвращает *reinterpret_cast<VkExportSemaphoreCreateInfo *>( this )
```

<a id="sym-1962653"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator VkExportSemaphoreCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60869 · function

```
VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator VkExportSemaphoreCreateInfo const*() const
```

Границы Ctags · строки 60869–60872

```
60871 Возвращает reinterpret_cast<const VkExportSemaphoreCreateInfo *>( this )
```

<a id="sym-1962654"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator VkExportSemaphoreCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60874 · function

```
VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator VkExportSemaphoreCreateInfo*()
```

Границы Ctags · строки 60874–60877

```
60876 Возвращает reinterpret_cast<VkExportSemaphoreCreateInfo *>( this )
```

<a id="sym-1962655"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60880 · function

```
std::tuple<StructureType const &,const void * const &,ExternalSemaphoreHandleTypeFlags const &> VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, handleTypes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60880–60883

```
60882 Возвращает std::tie( sType, pNext, handleTypes )
```

<a id="sym-1962656"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60887 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator <=>(ExportSemaphoreCreateInfo const &) const
```

Явное объявление · строки 60887–60887

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962657"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60889 · function

```
bool VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator ==(ExportSemaphoreCreateInfo const & rhs) const
```

AST · строки 60889–60896

```
60891 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
60892   Возвращает this->reflect() == rhs.reflect()
60893   Ветка препроцессора — # else
60894     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( handleTypes == rhs.handleTypes )
```

<a id="sym-1962658"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60898 · function

```
bool VULKAN_HPP_NAMESPACE::ExportSemaphoreCreateInfo::operator !=(ExportSemaphoreCreateInfo const & rhs) const
```

AST · строки 60898–60901

```
60900 Возвращает !operator==( rhs )
```

<a id="sym-1962659"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::ExportSemaphoreWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60937 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::ExportSemaphoreWin32HandleInfoKHR(const SECURITY_ATTRIBUTES * pAttributes_={},DWORD dwAccess_={},LPCWSTR name_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 60937–60946

```
60945 Пустое тело функции.
```

<a id="sym-1962660"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::ExportSemaphoreWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60948 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::ExportSemaphoreWin32HandleInfoKHR(ExportSemaphoreWin32HandleInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962661"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::ExportSemaphoreWin32HandleInfoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60950 · function

```
VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::ExportSemaphoreWin32HandleInfoKHR(VkExportSemaphoreWin32HandleInfoKHR const & rhs)
```

AST · строки 60950–60953

```
60951 Инициализирует — : ExportSemaphoreWin32HandleInfoKHR( *reinterpret_cast<ExportSemaphoreWin32HandleInfoKHR const *>( &rhs ) )
60952 Пустое тело функции.
```

<a id="sym-1962662"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60955 · prototype

```
ExportSemaphoreWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator =(ExportSemaphoreWin32HandleInfoKHR const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962663"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60958 · function

```
ExportSemaphoreWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator =(VkExportSemaphoreWin32HandleInfoKHR const & rhs)
```

Границы Ctags · строки 60958–60962

```
60960 Записывает в *this значение *reinterpret_cast<ExportSemaphoreWin32HandleInfoKHR const *>( &rhs )
60961 Возвращает *this
```

<a id="sym-1962664"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60965 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportSemaphoreWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 60965–60969

```
60967 Записывает в pNext значение pNext_
60968 Возвращает *this
```

<a id="sym-1962665"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60971 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportSemaphoreWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::setPNext(const void * pNext_)
```

Границы Ctags · строки 60971–60975

```
60973 Записывает в pNext значение pNext_
60974 Возвращает std::move( *this )
```

<a id="sym-1962666"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::setPAttributes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60977 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportSemaphoreWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::setPAttributes(const SECURITY_ATTRIBUTES * pAttributes_)
```

Границы Ctags · строки 60977–60981

```
60979 Записывает в pAttributes значение pAttributes_
60980 Возвращает *this
```

<a id="sym-1962667"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::setPAttributes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60983 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportSemaphoreWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::setPAttributes(const SECURITY_ATTRIBUTES * pAttributes_)
```

Границы Ctags · строки 60983–60987

```
60985 Записывает в pAttributes значение pAttributes_
60986 Возвращает std::move( *this )
```

<a id="sym-1962668"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::setDwAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60989 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportSemaphoreWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::setDwAccess(DWORD dwAccess_)
```

Границы Ctags · строки 60989–60993

```
60991 Записывает в dwAccess значение dwAccess_
60992 Возвращает *this
```

<a id="sym-1962669"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::setDwAccess

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 60995 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportSemaphoreWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::setDwAccess(DWORD dwAccess_)
```

Границы Ctags · строки 60995–60999

```
60997 Записывает в dwAccess значение dwAccess_
60998 Возвращает std::move( *this )
```

<a id="sym-1962670"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::setName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61001 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportSemaphoreWin32HandleInfoKHR & VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::setName(LPCWSTR name_)
```

Границы Ctags · строки 61001–61005

```
61003 Записывает в name значение name_
61004 Возвращает *this
```

<a id="sym-1962671"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::setName

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61007 · function

```
VULKAN_HPP_CONSTEXPR_14 ExportSemaphoreWin32HandleInfoKHR && VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::setName(LPCWSTR name_)
```

Границы Ctags · строки 61007–61011

```
61009 Записывает в name значение name_
61010 Возвращает std::move( *this )
```

<a id="sym-1962672"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator VkExportSemaphoreWin32HandleInfoKHR const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61014 · function

```
VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator VkExportSemaphoreWin32HandleInfoKHR const&() const
```

Границы Ctags · строки 61014–61017

```
61016 Возвращает *reinterpret_cast<const VkExportSemaphoreWin32HandleInfoKHR *>( this )
```

<a id="sym-1962673"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator VkExportSemaphoreWin32HandleInfoKHR&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61019 · function

```
VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator VkExportSemaphoreWin32HandleInfoKHR&()
```

Границы Ctags · строки 61019–61022

```
61021 Возвращает *reinterpret_cast<VkExportSemaphoreWin32HandleInfoKHR *>( this )
```

<a id="sym-1962674"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator VkExportSemaphoreWin32HandleInfoKHR const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61024 · function

```
VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator VkExportSemaphoreWin32HandleInfoKHR const*() const
```

Границы Ctags · строки 61024–61027

```
61026 Возвращает reinterpret_cast<const VkExportSemaphoreWin32HandleInfoKHR *>( this )
```

<a id="sym-1962675"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator VkExportSemaphoreWin32HandleInfoKHR*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61029 · function

```
VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator VkExportSemaphoreWin32HandleInfoKHR*()
```

Границы Ctags · строки 61029–61032

```
61031 Возвращает reinterpret_cast<VkExportSemaphoreWin32HandleInfoKHR *>( this )
```

<a id="sym-1962676"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61036 · function

```
std::tuple<StructureType const &,const void * const &,const SECURITY_ATTRIBUTES * const &,DWORD const &,LPCWSTR const &> VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, pAttributes, dwAccess, name . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61036–61039

```
61038 Возвращает std::tie( sType, pNext, pAttributes, dwAccess, name )
```

<a id="sym-1962677"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61043 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator <=>(ExportSemaphoreWin32HandleInfoKHR const &) const
```

Явное объявление · строки 61043–61043

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962678"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61045 · function

```
bool VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator ==(ExportSemaphoreWin32HandleInfoKHR const & rhs) const
```

AST · строки 61045–61052

```
61047 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
61048   Возвращает this->reflect() == rhs.reflect()
61049   Ветка препроцессора — # else
61050     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( pAttributes == rhs.pAttributes ) && ( dwAccess == rhs.dwAccess ) && ( name == rhs.name )
```

<a id="sym-1962679"></a>

## VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61054 · function

```
bool VULKAN_HPP_NAMESPACE::ExportSemaphoreWin32HandleInfoKHR::operator !=(ExportSemaphoreWin32HandleInfoKHR const & rhs) const
```

AST · строки 61054–61057

```
61056 Возвращает !operator==( rhs )
```

<a id="sym-1962680"></a>

## VULKAN_HPP_NAMESPACE::ExtensionProperties::ExtensionProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61089 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ExtensionProperties::ExtensionProperties(std::array<char,VK_MAX_EXTENSION_NAME_SIZE> const & extensionName_={},uint32_t specVersion_={} )
```

Границы Ctags · строки 61089–61094

```
61093 Пустое тело функции.
```

<a id="sym-1962681"></a>

## VULKAN_HPP_NAMESPACE::ExtensionProperties::ExtensionProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61096 · prototype

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ExtensionProperties::ExtensionProperties(ExtensionProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962682"></a>

## VULKAN_HPP_NAMESPACE::ExtensionProperties::ExtensionProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61098 · function

```
VULKAN_HPP_NAMESPACE::ExtensionProperties::ExtensionProperties(VkExtensionProperties const & rhs)
```

AST · строки 61098–61100

```
61098 Инициализирует — : ExtensionProperties( *reinterpret_cast<ExtensionProperties const *>( &rhs ) )
61099 Пустое тело функции.
```

<a id="sym-1962683"></a>

## VULKAN_HPP_NAMESPACE::ExtensionProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61102 · prototype

```
ExtensionProperties & VULKAN_HPP_NAMESPACE::ExtensionProperties::operator =(ExtensionProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962684"></a>

## VULKAN_HPP_NAMESPACE::ExtensionProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61105 · function

```
ExtensionProperties & VULKAN_HPP_NAMESPACE::ExtensionProperties::operator =(VkExtensionProperties const & rhs)
```

Границы Ctags · строки 61105–61109

```
61107 Записывает в *this значение *reinterpret_cast<ExtensionProperties const *>( &rhs )
61108 Возвращает *this
```

<a id="sym-1962685"></a>

## VULKAN_HPP_NAMESPACE::ExtensionProperties::operator VkExtensionProperties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61111 · function

```
VULKAN_HPP_NAMESPACE::ExtensionProperties::operator VkExtensionProperties const&() const
```

Границы Ctags · строки 61111–61114

```
61113 Возвращает *reinterpret_cast<const VkExtensionProperties *>( this )
```

<a id="sym-1962686"></a>

## VULKAN_HPP_NAMESPACE::ExtensionProperties::operator VkExtensionProperties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61116 · function

```
VULKAN_HPP_NAMESPACE::ExtensionProperties::operator VkExtensionProperties&()
```

Границы Ctags · строки 61116–61119

```
61118 Возвращает *reinterpret_cast<VkExtensionProperties *>( this )
```

<a id="sym-1962687"></a>

## VULKAN_HPP_NAMESPACE::ExtensionProperties::operator VkExtensionProperties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61121 · function

```
VULKAN_HPP_NAMESPACE::ExtensionProperties::operator VkExtensionProperties const*() const
```

Границы Ctags · строки 61121–61124

```
61123 Возвращает reinterpret_cast<const VkExtensionProperties *>( this )
```

<a id="sym-1962688"></a>

## VULKAN_HPP_NAMESPACE::ExtensionProperties::operator VkExtensionProperties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61126 · function

```
VULKAN_HPP_NAMESPACE::ExtensionProperties::operator VkExtensionProperties*()
```

Границы Ctags · строки 61126–61129

```
61128 Возвращает reinterpret_cast<VkExtensionProperties *>( this )
```

<a id="sym-1962689"></a>

## VULKAN_HPP_NAMESPACE::ExtensionProperties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61132 · function

```
std::tuple<ArrayWrapper1D<char,VK_MAX_EXTENSION_NAME_SIZE> const &,uint32_t const &> VULKAN_HPP_NAMESPACE::ExtensionProperties::reflect() const
```

Возвращает результат std::tie с аргументами  extensionName, specVersion . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61132–61135

```
61134 Возвращает std::tie( extensionName, specVersion )
```

<a id="sym-1962690"></a>

## VULKAN_HPP_NAMESPACE::ExtensionProperties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61139 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::ExtensionProperties::operator <=>(ExtensionProperties const & rhs) const
```

AST · строки 61139–61147

```
61141 Если ( auto cmp = strcmp( extensionName, rhs.extensionName ); cmp != 0 )
61142   Возвращает ( cmp < 0 ) ? std::strong_ordering::less : std::strong_ordering::greater
61143 Если ( auto cmp = specVersion <=> rhs.specVersion; cmp != 0 )
61144   Возвращает cmp
61146 Возвращает std::strong_ordering::equivalent
```

<a id="sym-1962691"></a>

## VULKAN_HPP_NAMESPACE::ExtensionProperties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61150 · function

```
bool VULKAN_HPP_NAMESPACE::ExtensionProperties::operator ==(ExtensionProperties const & rhs) const
```

AST · строки 61150–61153

```
61152 Возвращает ( strcmp( extensionName, rhs.extensionName ) == 0 ) && ( specVersion == rhs.specVersion )
```

<a id="sym-1962692"></a>

## VULKAN_HPP_NAMESPACE::ExtensionProperties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61155 · function

```
bool VULKAN_HPP_NAMESPACE::ExtensionProperties::operator !=(ExtensionProperties const & rhs) const
```

AST · строки 61155–61158

```
61157 Возвращает !operator==( rhs )
```

<a id="sym-1962693"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::ExternalMemoryProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61179 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::ExternalMemoryProperties(ExternalMemoryFeatureFlags externalMemoryFeatures_={},ExternalMemoryHandleTypeFlags exportFromImportedHandleTypes_={},ExternalMemoryHandleTypeFlags compatibleHandleTypes_={} )
```

Границы Ctags · строки 61179–61186

```
61185 Пустое тело функции.
```

<a id="sym-1962694"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::ExternalMemoryProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61188 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::ExternalMemoryProperties(ExternalMemoryProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962695"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::ExternalMemoryProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61190 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::ExternalMemoryProperties(VkExternalMemoryProperties const & rhs)
```

AST · строки 61190–61193

```
61191 Инициализирует — : ExternalMemoryProperties( *reinterpret_cast<ExternalMemoryProperties const *>( &rhs ) )
61192 Пустое тело функции.
```

<a id="sym-1962696"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61195 · prototype

```
ExternalMemoryProperties & VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator =(ExternalMemoryProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962697"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61198 · function

```
ExternalMemoryProperties & VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator =(VkExternalMemoryProperties const & rhs)
```

Границы Ctags · строки 61198–61202

```
61200 Записывает в *this значение *reinterpret_cast<ExternalMemoryProperties const *>( &rhs )
61201 Возвращает *this
```

<a id="sym-1962698"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator VkExternalMemoryProperties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61204 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator VkExternalMemoryProperties const&() const
```

Границы Ctags · строки 61204–61207

```
61206 Возвращает *reinterpret_cast<const VkExternalMemoryProperties *>( this )
```

<a id="sym-1962699"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator VkExternalMemoryProperties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61209 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator VkExternalMemoryProperties&()
```

Границы Ctags · строки 61209–61212

```
61211 Возвращает *reinterpret_cast<VkExternalMemoryProperties *>( this )
```

<a id="sym-1962700"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator VkExternalMemoryProperties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61214 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator VkExternalMemoryProperties const*() const
```

Границы Ctags · строки 61214–61217

```
61216 Возвращает reinterpret_cast<const VkExternalMemoryProperties *>( this )
```

<a id="sym-1962701"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator VkExternalMemoryProperties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61219 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator VkExternalMemoryProperties*()
```

Границы Ctags · строки 61219–61222

```
61221 Возвращает reinterpret_cast<VkExternalMemoryProperties *>( this )
```

<a id="sym-1962702"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61226 · function

```
std::tuple<ExternalMemoryFeatureFlags const &,ExternalMemoryHandleTypeFlags const &,ExternalMemoryHandleTypeFlags const &> VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::reflect() const
```

Возвращает результат std::tie с аргументами  externalMemoryFeatures, exportFromImportedHandleTypes, compatibleHandleTypes . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61226–61229

```
61228 Возвращает std::tie( externalMemoryFeatures, exportFromImportedHandleTypes, compatibleHandleTypes )
```

<a id="sym-1962703"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61233 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator <=>(ExternalMemoryProperties const &) const
```

Явное объявление · строки 61233–61233

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962704"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61235 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator ==(ExternalMemoryProperties const & rhs) const
```

AST · строки 61235–61243

```
61237 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
61238   Возвращает this->reflect() == rhs.reflect()
61239   Ветка препроцессора — # else
61240     Возвращает ( externalMemoryFeatures == rhs.externalMemoryFeatures ) && ( exportFromImportedHandleTypes == rhs.exportFromImportedHandleTypes ) && ( compatibleHandleTypes == rhs.compatibleHandleTypes )
```

<a id="sym-1962705"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61245 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalMemoryProperties::operator !=(ExternalMemoryProperties const & rhs) const
```

AST · строки 61245–61248

```
61247 Возвращает !operator==( rhs )
```

<a id="sym-1962706"></a>

## VULKAN_HPP_NAMESPACE::ExternalBufferProperties::ExternalBufferProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61275 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalBufferProperties::ExternalBufferProperties(ExternalMemoryProperties externalMemoryProperties_={},void * pNext_=nullptr)
```

Границы Ctags · строки 61275–61279

```
61278 Пустое тело функции.
```

<a id="sym-1962707"></a>

## VULKAN_HPP_NAMESPACE::ExternalBufferProperties::ExternalBufferProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61281 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalBufferProperties::ExternalBufferProperties(ExternalBufferProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962708"></a>

## VULKAN_HPP_NAMESPACE::ExternalBufferProperties::ExternalBufferProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61283 · function

```
VULKAN_HPP_NAMESPACE::ExternalBufferProperties::ExternalBufferProperties(VkExternalBufferProperties const & rhs)
```

AST · строки 61283–61286

```
61284 Инициализирует — : ExternalBufferProperties( *reinterpret_cast<ExternalBufferProperties const *>( &rhs ) )
61285 Пустое тело функции.
```

<a id="sym-1962709"></a>

## VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61288 · prototype

```
ExternalBufferProperties & VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator =(ExternalBufferProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962710"></a>

## VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61291 · function

```
ExternalBufferProperties & VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator =(VkExternalBufferProperties const & rhs)
```

Границы Ctags · строки 61291–61295

```
61293 Записывает в *this значение *reinterpret_cast<ExternalBufferProperties const *>( &rhs )
61294 Возвращает *this
```

<a id="sym-1962711"></a>

## VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator VkExternalBufferProperties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61297 · function

```
VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator VkExternalBufferProperties const&() const
```

Границы Ctags · строки 61297–61300

```
61299 Возвращает *reinterpret_cast<const VkExternalBufferProperties *>( this )
```

<a id="sym-1962712"></a>

## VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator VkExternalBufferProperties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61302 · function

```
VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator VkExternalBufferProperties&()
```

Границы Ctags · строки 61302–61305

```
61304 Возвращает *reinterpret_cast<VkExternalBufferProperties *>( this )
```

<a id="sym-1962713"></a>

## VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator VkExternalBufferProperties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61307 · function

```
VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator VkExternalBufferProperties const*() const
```

Границы Ctags · строки 61307–61310

```
61309 Возвращает reinterpret_cast<const VkExternalBufferProperties *>( this )
```

<a id="sym-1962714"></a>

## VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator VkExternalBufferProperties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61312 · function

```
VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator VkExternalBufferProperties*()
```

Границы Ctags · строки 61312–61315

```
61314 Возвращает reinterpret_cast<VkExternalBufferProperties *>( this )
```

<a id="sym-1962715"></a>

## VULKAN_HPP_NAMESPACE::ExternalBufferProperties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61318 · function

```
std::tuple<StructureType const &,void * const &,ExternalMemoryProperties const &> VULKAN_HPP_NAMESPACE::ExternalBufferProperties::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, externalMemoryProperties . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61318–61321

```
61320 Возвращает std::tie( sType, pNext, externalMemoryProperties )
```

<a id="sym-1962716"></a>

## VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61325 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator <=>(ExternalBufferProperties const &) const
```

Явное объявление · строки 61325–61325

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962717"></a>

## VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61327 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator ==(ExternalBufferProperties const & rhs) const
```

AST · строки 61327–61334

```
61329 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
61330   Возвращает this->reflect() == rhs.reflect()
61331   Ветка препроцессора — # else
61332     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( externalMemoryProperties == rhs.externalMemoryProperties )
```

<a id="sym-1962718"></a>

## VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61336 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalBufferProperties::operator !=(ExternalBufferProperties const & rhs) const
```

AST · строки 61336–61339

```
61338 Возвращает !operator==( rhs )
```

<a id="sym-1962719"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::ExternalComputeQueueCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61374 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::ExternalComputeQueueCreateInfoNV(Queue preferredQueue_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 61374–61378

```
61377 Пустое тело функции.
```

<a id="sym-1962720"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::ExternalComputeQueueCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61380 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::ExternalComputeQueueCreateInfoNV(ExternalComputeQueueCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962721"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::ExternalComputeQueueCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61382 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::ExternalComputeQueueCreateInfoNV(VkExternalComputeQueueCreateInfoNV const & rhs)
```

AST · строки 61382–61385

```
61383 Инициализирует — : ExternalComputeQueueCreateInfoNV( *reinterpret_cast<ExternalComputeQueueCreateInfoNV const *>( &rhs ) )
61384 Пустое тело функции.
```

<a id="sym-1962722"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61387 · prototype

```
ExternalComputeQueueCreateInfoNV & VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator =(ExternalComputeQueueCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962723"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61390 · function

```
ExternalComputeQueueCreateInfoNV & VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator =(VkExternalComputeQueueCreateInfoNV const & rhs)
```

Границы Ctags · строки 61390–61394

```
61392 Записывает в *this значение *reinterpret_cast<ExternalComputeQueueCreateInfoNV const *>( &rhs )
61393 Возвращает *this
```

<a id="sym-1962724"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61397 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalComputeQueueCreateInfoNV & VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 61397–61401

```
61399 Записывает в pNext значение pNext_
61400 Возвращает *this
```

<a id="sym-1962725"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61403 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalComputeQueueCreateInfoNV && VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 61403–61407

```
61405 Записывает в pNext значение pNext_
61406 Возвращает std::move( *this )
```

<a id="sym-1962726"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::setPreferredQueue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61409 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalComputeQueueCreateInfoNV & VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::setPreferredQueue(Queue preferredQueue_)
```

Границы Ctags · строки 61409–61413

```
61411 Записывает в preferredQueue значение preferredQueue_
61412 Возвращает *this
```

<a id="sym-1962727"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::setPreferredQueue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61415 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalComputeQueueCreateInfoNV && VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::setPreferredQueue(Queue preferredQueue_)
```

Границы Ctags · строки 61415–61419

```
61417 Записывает в preferredQueue значение preferredQueue_
61418 Возвращает std::move( *this )
```

<a id="sym-1962728"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator VkExternalComputeQueueCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61422 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator VkExternalComputeQueueCreateInfoNV const&() const
```

Границы Ctags · строки 61422–61425

```
61424 Возвращает *reinterpret_cast<const VkExternalComputeQueueCreateInfoNV *>( this )
```

<a id="sym-1962729"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator VkExternalComputeQueueCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61427 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator VkExternalComputeQueueCreateInfoNV&()
```

Границы Ctags · строки 61427–61430

```
61429 Возвращает *reinterpret_cast<VkExternalComputeQueueCreateInfoNV *>( this )
```

<a id="sym-1962730"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator VkExternalComputeQueueCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61432 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator VkExternalComputeQueueCreateInfoNV const*() const
```

Границы Ctags · строки 61432–61435

```
61434 Возвращает reinterpret_cast<const VkExternalComputeQueueCreateInfoNV *>( this )
```

<a id="sym-1962731"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator VkExternalComputeQueueCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61437 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator VkExternalComputeQueueCreateInfoNV*()
```

Границы Ctags · строки 61437–61440

```
61439 Возвращает reinterpret_cast<VkExternalComputeQueueCreateInfoNV *>( this )
```

<a id="sym-1962732"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61443 · function

```
std::tuple<StructureType const &,const void * const &,Queue const &> VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, preferredQueue . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61443–61446

```
61445 Возвращает std::tie( sType, pNext, preferredQueue )
```

<a id="sym-1962733"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61450 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator <=>(ExternalComputeQueueCreateInfoNV const &) const
```

Явное объявление · строки 61450–61450

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962734"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61452 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator ==(ExternalComputeQueueCreateInfoNV const & rhs) const
```

AST · строки 61452–61459

```
61454 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
61455   Возвращает this->reflect() == rhs.reflect()
61456   Ветка препроцессора — # else
61457     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( preferredQueue == rhs.preferredQueue )
```

<a id="sym-1962735"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61461 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalComputeQueueCreateInfoNV::operator !=(ExternalComputeQueueCreateInfoNV const & rhs) const
```

AST · строки 61461–61464

```
61463 Возвращает !operator==( rhs )
```

<a id="sym-1962736"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::ExternalComputeQueueDataParamsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61497 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::ExternalComputeQueueDataParamsNV(uint32_t deviceIndex_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 61497–61501

```
61500 Пустое тело функции.
```

<a id="sym-1962737"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::ExternalComputeQueueDataParamsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61503 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::ExternalComputeQueueDataParamsNV(ExternalComputeQueueDataParamsNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962738"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::ExternalComputeQueueDataParamsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61505 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::ExternalComputeQueueDataParamsNV(VkExternalComputeQueueDataParamsNV const & rhs)
```

AST · строки 61505–61508

```
61506 Инициализирует — : ExternalComputeQueueDataParamsNV( *reinterpret_cast<ExternalComputeQueueDataParamsNV const *>( &rhs ) )
61507 Пустое тело функции.
```

<a id="sym-1962739"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61510 · prototype

```
ExternalComputeQueueDataParamsNV & VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator =(ExternalComputeQueueDataParamsNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962740"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61513 · function

```
ExternalComputeQueueDataParamsNV & VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator =(VkExternalComputeQueueDataParamsNV const & rhs)
```

Границы Ctags · строки 61513–61517

```
61515 Записывает в *this значение *reinterpret_cast<ExternalComputeQueueDataParamsNV const *>( &rhs )
61516 Возвращает *this
```

<a id="sym-1962741"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61520 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalComputeQueueDataParamsNV & VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 61520–61524

```
61522 Записывает в pNext значение pNext_
61523 Возвращает *this
```

<a id="sym-1962742"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61526 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalComputeQueueDataParamsNV && VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 61526–61530

```
61528 Записывает в pNext значение pNext_
61529 Возвращает std::move( *this )
```

<a id="sym-1962743"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::setDeviceIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61532 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalComputeQueueDataParamsNV & VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::setDeviceIndex(uint32_t deviceIndex_)
```

Границы Ctags · строки 61532–61536

```
61534 Записывает в deviceIndex значение deviceIndex_
61535 Возвращает *this
```

<a id="sym-1962744"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::setDeviceIndex

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61538 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalComputeQueueDataParamsNV && VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::setDeviceIndex(uint32_t deviceIndex_)
```

Границы Ctags · строки 61538–61542

```
61540 Записывает в deviceIndex значение deviceIndex_
61541 Возвращает std::move( *this )
```

<a id="sym-1962745"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator VkExternalComputeQueueDataParamsNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61545 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator VkExternalComputeQueueDataParamsNV const&() const
```

Границы Ctags · строки 61545–61548

```
61547 Возвращает *reinterpret_cast<const VkExternalComputeQueueDataParamsNV *>( this )
```

<a id="sym-1962746"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator VkExternalComputeQueueDataParamsNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61550 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator VkExternalComputeQueueDataParamsNV&()
```

Границы Ctags · строки 61550–61553

```
61552 Возвращает *reinterpret_cast<VkExternalComputeQueueDataParamsNV *>( this )
```

<a id="sym-1962747"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator VkExternalComputeQueueDataParamsNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61555 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator VkExternalComputeQueueDataParamsNV const*() const
```

Границы Ctags · строки 61555–61558

```
61557 Возвращает reinterpret_cast<const VkExternalComputeQueueDataParamsNV *>( this )
```

<a id="sym-1962748"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator VkExternalComputeQueueDataParamsNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61560 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator VkExternalComputeQueueDataParamsNV*()
```

Границы Ctags · строки 61560–61563

```
61562 Возвращает reinterpret_cast<VkExternalComputeQueueDataParamsNV *>( this )
```

<a id="sym-1962749"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61566 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, deviceIndex . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61566–61569

```
61568 Возвращает std::tie( sType, pNext, deviceIndex )
```

<a id="sym-1962750"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61573 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator <=>(ExternalComputeQueueDataParamsNV const &) const
```

Явное объявление · строки 61573–61573

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962751"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61575 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator ==(ExternalComputeQueueDataParamsNV const & rhs) const
```

AST · строки 61575–61582

```
61577 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
61578   Возвращает this->reflect() == rhs.reflect()
61579   Ветка препроцессора — # else
61580     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( deviceIndex == rhs.deviceIndex )
```

<a id="sym-1962752"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61584 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalComputeQueueDataParamsNV::operator !=(ExternalComputeQueueDataParamsNV const & rhs) const
```

AST · строки 61584–61587

```
61586 Возвращает !operator==( rhs )
```

<a id="sym-1962753"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::ExternalComputeQueueDeviceCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61620 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::ExternalComputeQueueDeviceCreateInfoNV(uint32_t reservedExternalQueues_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 61620–61624

```
61623 Пустое тело функции.
```

<a id="sym-1962754"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::ExternalComputeQueueDeviceCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61626 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::ExternalComputeQueueDeviceCreateInfoNV(ExternalComputeQueueDeviceCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962755"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::ExternalComputeQueueDeviceCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61628 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::ExternalComputeQueueDeviceCreateInfoNV(VkExternalComputeQueueDeviceCreateInfoNV const & rhs)
```

AST · строки 61628–61631

```
61629 Инициализирует — : ExternalComputeQueueDeviceCreateInfoNV( *reinterpret_cast<ExternalComputeQueueDeviceCreateInfoNV const *>( &rhs ) )
61630 Пустое тело функции.
```

<a id="sym-1962756"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61633 · prototype

```
ExternalComputeQueueDeviceCreateInfoNV & VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator =(ExternalComputeQueueDeviceCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962757"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61636 · function

```
ExternalComputeQueueDeviceCreateInfoNV & VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator =(VkExternalComputeQueueDeviceCreateInfoNV const & rhs)
```

Границы Ctags · строки 61636–61640

```
61638 Записывает в *this значение *reinterpret_cast<ExternalComputeQueueDeviceCreateInfoNV const *>( &rhs )
61639 Возвращает *this
```

<a id="sym-1962758"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61643 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalComputeQueueDeviceCreateInfoNV & VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 61643–61647

```
61645 Записывает в pNext значение pNext_
61646 Возвращает *this
```

<a id="sym-1962759"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61649 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalComputeQueueDeviceCreateInfoNV && VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 61649–61653

```
61651 Записывает в pNext значение pNext_
61652 Возвращает std::move( *this )
```

<a id="sym-1962760"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::setReservedExternalQueues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61655 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalComputeQueueDeviceCreateInfoNV & VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::setReservedExternalQueues(uint32_t reservedExternalQueues_)
```

Границы Ctags · строки 61655–61659

```
61657 Записывает в reservedExternalQueues значение reservedExternalQueues_
61658 Возвращает *this
```

<a id="sym-1962761"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::setReservedExternalQueues

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61661 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalComputeQueueDeviceCreateInfoNV && VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::setReservedExternalQueues(uint32_t reservedExternalQueues_)
```

Границы Ctags · строки 61661–61665

```
61663 Записывает в reservedExternalQueues значение reservedExternalQueues_
61664 Возвращает std::move( *this )
```

<a id="sym-1962762"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator VkExternalComputeQueueDeviceCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61668 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator VkExternalComputeQueueDeviceCreateInfoNV const&() const
```

Границы Ctags · строки 61668–61671

```
61670 Возвращает *reinterpret_cast<const VkExternalComputeQueueDeviceCreateInfoNV *>( this )
```

<a id="sym-1962763"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator VkExternalComputeQueueDeviceCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61673 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator VkExternalComputeQueueDeviceCreateInfoNV&()
```

Границы Ctags · строки 61673–61676

```
61675 Возвращает *reinterpret_cast<VkExternalComputeQueueDeviceCreateInfoNV *>( this )
```

<a id="sym-1962764"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator VkExternalComputeQueueDeviceCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61678 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator VkExternalComputeQueueDeviceCreateInfoNV const*() const
```

Границы Ctags · строки 61678–61681

```
61680 Возвращает reinterpret_cast<const VkExternalComputeQueueDeviceCreateInfoNV *>( this )
```

<a id="sym-1962765"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator VkExternalComputeQueueDeviceCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61683 · function

```
VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator VkExternalComputeQueueDeviceCreateInfoNV*()
```

Границы Ctags · строки 61683–61686

```
61685 Возвращает reinterpret_cast<VkExternalComputeQueueDeviceCreateInfoNV *>( this )
```

<a id="sym-1962766"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61689 · function

```
std::tuple<StructureType const &,const void * const &,uint32_t const &> VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, reservedExternalQueues . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61689–61692

```
61691 Возвращает std::tie( sType, pNext, reservedExternalQueues )
```

<a id="sym-1962767"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61696 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator <=>(ExternalComputeQueueDeviceCreateInfoNV const &) const
```

Явное объявление · строки 61696–61696

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962768"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61698 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator ==(ExternalComputeQueueDeviceCreateInfoNV const & rhs) const
```

AST · строки 61698–61705

```
61700 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
61701   Возвращает this->reflect() == rhs.reflect()
61702   Ветка препроцессора — # else
61703     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( reservedExternalQueues == rhs.reservedExternalQueues )
```

<a id="sym-1962769"></a>

## VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61707 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalComputeQueueDeviceCreateInfoNV::operator !=(ExternalComputeQueueDeviceCreateInfoNV const & rhs) const
```

AST · строки 61707–61710

```
61709 Возвращает !operator==( rhs )
```

<a id="sym-1962770"></a>

## VULKAN_HPP_NAMESPACE::ExternalFenceProperties::ExternalFenceProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61742 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalFenceProperties::ExternalFenceProperties(ExternalFenceHandleTypeFlags exportFromImportedHandleTypes_={},ExternalFenceHandleTypeFlags compatibleHandleTypes_={},ExternalFenceFeatureFlags externalFenceFeatures_={},void * pNext_=nullptr)
```

Границы Ctags · строки 61742–61751

```
61750 Пустое тело функции.
```

<a id="sym-1962771"></a>

## VULKAN_HPP_NAMESPACE::ExternalFenceProperties::ExternalFenceProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61753 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalFenceProperties::ExternalFenceProperties(ExternalFenceProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962772"></a>

## VULKAN_HPP_NAMESPACE::ExternalFenceProperties::ExternalFenceProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61755 · function

```
VULKAN_HPP_NAMESPACE::ExternalFenceProperties::ExternalFenceProperties(VkExternalFenceProperties const & rhs)
```

AST · строки 61755–61758

```
61756 Инициализирует — : ExternalFenceProperties( *reinterpret_cast<ExternalFenceProperties const *>( &rhs ) )
61757 Пустое тело функции.
```

<a id="sym-1962773"></a>

## VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61760 · prototype

```
ExternalFenceProperties & VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator =(ExternalFenceProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962774"></a>

## VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61763 · function

```
ExternalFenceProperties & VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator =(VkExternalFenceProperties const & rhs)
```

Границы Ctags · строки 61763–61767

```
61765 Записывает в *this значение *reinterpret_cast<ExternalFenceProperties const *>( &rhs )
61766 Возвращает *this
```

<a id="sym-1962775"></a>

## VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator VkExternalFenceProperties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61769 · function

```
VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator VkExternalFenceProperties const&() const
```

Границы Ctags · строки 61769–61772

```
61771 Возвращает *reinterpret_cast<const VkExternalFenceProperties *>( this )
```

<a id="sym-1962776"></a>

## VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator VkExternalFenceProperties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61774 · function

```
VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator VkExternalFenceProperties&()
```

Границы Ctags · строки 61774–61777

```
61776 Возвращает *reinterpret_cast<VkExternalFenceProperties *>( this )
```

<a id="sym-1962777"></a>

## VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator VkExternalFenceProperties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61779 · function

```
VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator VkExternalFenceProperties const*() const
```

Границы Ctags · строки 61779–61782

```
61781 Возвращает reinterpret_cast<const VkExternalFenceProperties *>( this )
```

<a id="sym-1962778"></a>

## VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator VkExternalFenceProperties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61784 · function

```
VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator VkExternalFenceProperties*()
```

Границы Ctags · строки 61784–61787

```
61786 Возвращает reinterpret_cast<VkExternalFenceProperties *>( this )
```

<a id="sym-1962779"></a>

## VULKAN_HPP_NAMESPACE::ExternalFenceProperties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61795 · function

```
std::tuple<StructureType const &,void * const &,ExternalFenceHandleTypeFlags const &,ExternalFenceHandleTypeFlags const &,ExternalFenceFeatureFlags const &> VULKAN_HPP_NAMESPACE::ExternalFenceProperties::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, exportFromImportedHandleTypes, compatibleHandleTypes, externalFenceFeatures . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61795–61798

```
61797 Возвращает std::tie( sType, pNext, exportFromImportedHandleTypes, compatibleHandleTypes, externalFenceFeatures )
```

<a id="sym-1962780"></a>

## VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61802 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator <=>(ExternalFenceProperties const &) const
```

Явное объявление · строки 61802–61802

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962781"></a>

## VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61804 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator ==(ExternalFenceProperties const & rhs) const
```

AST · строки 61804–61812

```
61806 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
61807   Возвращает this->reflect() == rhs.reflect()
61808   Ветка препроцессора — # else
61809     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( exportFromImportedHandleTypes == rhs.exportFromImportedHandleTypes ) && ( compatibleHandleTypes == rhs.compatibleHandleTypes ) && ( externalFenceFeatures == rhs.externalFenceFeatures )
```

<a id="sym-1962782"></a>

## VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61814 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalFenceProperties::operator !=(ExternalFenceProperties const & rhs) const
```

AST · строки 61814–61817

```
61816 Возвращает !operator==( rhs )
```

<a id="sym-1962783"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::ExternalFormatANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61854 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::ExternalFormatANDROID(uint64_t externalFormat_={},void * pNext_=nullptr)
```

Границы Ctags · строки 61854–61858

```
61857 Пустое тело функции.
```

<a id="sym-1962784"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::ExternalFormatANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61860 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::ExternalFormatANDROID(ExternalFormatANDROID const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962785"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::ExternalFormatANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61862 · function

```
VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::ExternalFormatANDROID(VkExternalFormatANDROID const & rhs)
```

AST · строки 61862–61865

```
61863 Инициализирует — : ExternalFormatANDROID( *reinterpret_cast<ExternalFormatANDROID const *>( &rhs ) )
61864 Пустое тело функции.
```

<a id="sym-1962786"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61867 · prototype

```
ExternalFormatANDROID & VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator =(ExternalFormatANDROID const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962787"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61870 · function

```
ExternalFormatANDROID & VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator =(VkExternalFormatANDROID const & rhs)
```

Границы Ctags · строки 61870–61874

```
61872 Записывает в *this значение *reinterpret_cast<ExternalFormatANDROID const *>( &rhs )
61873 Возвращает *this
```

<a id="sym-1962788"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61877 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalFormatANDROID & VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::setPNext(void * pNext_)
```

Границы Ctags · строки 61877–61881

```
61879 Записывает в pNext значение pNext_
61880 Возвращает *this
```

<a id="sym-1962789"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61883 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalFormatANDROID && VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::setPNext(void * pNext_)
```

Границы Ctags · строки 61883–61887

```
61885 Записывает в pNext значение pNext_
61886 Возвращает std::move( *this )
```

<a id="sym-1962790"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::setExternalFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61889 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalFormatANDROID & VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::setExternalFormat(uint64_t externalFormat_)
```

Границы Ctags · строки 61889–61893

```
61891 Записывает в externalFormat значение externalFormat_
61892 Возвращает *this
```

<a id="sym-1962791"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::setExternalFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61895 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalFormatANDROID && VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::setExternalFormat(uint64_t externalFormat_)
```

Границы Ctags · строки 61895–61899

```
61897 Записывает в externalFormat значение externalFormat_
61898 Возвращает std::move( *this )
```

<a id="sym-1962792"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator VkExternalFormatANDROID const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61902 · function

```
VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator VkExternalFormatANDROID const&() const
```

Границы Ctags · строки 61902–61905

```
61904 Возвращает *reinterpret_cast<const VkExternalFormatANDROID *>( this )
```

<a id="sym-1962793"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator VkExternalFormatANDROID&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61907 · function

```
VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator VkExternalFormatANDROID&()
```

Границы Ctags · строки 61907–61910

```
61909 Возвращает *reinterpret_cast<VkExternalFormatANDROID *>( this )
```

<a id="sym-1962794"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator VkExternalFormatANDROID const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61912 · function

```
VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator VkExternalFormatANDROID const*() const
```

Границы Ctags · строки 61912–61915

```
61914 Возвращает reinterpret_cast<const VkExternalFormatANDROID *>( this )
```

<a id="sym-1962795"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator VkExternalFormatANDROID*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61917 · function

```
VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator VkExternalFormatANDROID*()
```

Границы Ctags · строки 61917–61920

```
61919 Возвращает reinterpret_cast<VkExternalFormatANDROID *>( this )
```

<a id="sym-1962796"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61923 · function

```
std::tuple<StructureType const &,void * const &,uint64_t const &> VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, externalFormat . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61923–61926

```
61925 Возвращает std::tie( sType, pNext, externalFormat )
```

<a id="sym-1962797"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61930 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator <=>(ExternalFormatANDROID const &) const
```

Явное объявление · строки 61930–61930

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962798"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61932 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator ==(ExternalFormatANDROID const & rhs) const
```

AST · строки 61932–61939

```
61934 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
61935   Возвращает this->reflect() == rhs.reflect()
61936   Ветка препроцессора — # else
61937     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( externalFormat == rhs.externalFormat )
```

<a id="sym-1962799"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61941 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalFormatANDROID::operator !=(ExternalFormatANDROID const & rhs) const
```

AST · строки 61941–61944

```
61943 Возвращает !operator==( rhs )
```

<a id="sym-1962800"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::ExternalFormatOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61978 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::ExternalFormatOHOS(uint64_t externalFormat_={},void * pNext_=nullptr)
```

Границы Ctags · строки 61978–61982

```
61981 Пустое тело функции.
```

<a id="sym-1962801"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::ExternalFormatOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61984 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::ExternalFormatOHOS(ExternalFormatOHOS const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962802"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::ExternalFormatOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61986 · function

```
VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::ExternalFormatOHOS(VkExternalFormatOHOS const & rhs)
```

AST · строки 61986–61986

```
61986 Инициализирует — : ExternalFormatOHOS( *reinterpret_cast<ExternalFormatOHOS const *>( &rhs ) )
61986 Пустое тело функции.
```

<a id="sym-1962803"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61988 · prototype

```
ExternalFormatOHOS & VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator =(ExternalFormatOHOS const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962804"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61991 · function

```
ExternalFormatOHOS & VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator =(VkExternalFormatOHOS const & rhs)
```

Границы Ctags · строки 61991–61995

```
61993 Записывает в *this значение *reinterpret_cast<ExternalFormatOHOS const *>( &rhs )
61994 Возвращает *this
```

<a id="sym-1962805"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 61998 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalFormatOHOS & VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::setPNext(void * pNext_)
```

Границы Ctags · строки 61998–62002

```
62000 Записывает в pNext значение pNext_
62001 Возвращает *this
```

<a id="sym-1962806"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62004 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalFormatOHOS && VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::setPNext(void * pNext_)
```

Границы Ctags · строки 62004–62008

```
62006 Записывает в pNext значение pNext_
62007 Возвращает std::move( *this )
```

<a id="sym-1962807"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::setExternalFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62010 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalFormatOHOS & VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::setExternalFormat(uint64_t externalFormat_)
```

Границы Ctags · строки 62010–62014

```
62012 Записывает в externalFormat значение externalFormat_
62013 Возвращает *this
```

<a id="sym-1962808"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::setExternalFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62016 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalFormatOHOS && VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::setExternalFormat(uint64_t externalFormat_)
```

Границы Ctags · строки 62016–62020

```
62018 Записывает в externalFormat значение externalFormat_
62019 Возвращает std::move( *this )
```

<a id="sym-1962809"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator VkExternalFormatOHOS const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62023 · function

```
VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator VkExternalFormatOHOS const&() const
```

Границы Ctags · строки 62023–62026

```
62025 Возвращает *reinterpret_cast<const VkExternalFormatOHOS *>( this )
```

<a id="sym-1962810"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator VkExternalFormatOHOS&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62028 · function

```
VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator VkExternalFormatOHOS&()
```

Границы Ctags · строки 62028–62031

```
62030 Возвращает *reinterpret_cast<VkExternalFormatOHOS *>( this )
```

<a id="sym-1962811"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator VkExternalFormatOHOS const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62033 · function

```
VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator VkExternalFormatOHOS const*() const
```

Границы Ctags · строки 62033–62036

```
62035 Возвращает reinterpret_cast<const VkExternalFormatOHOS *>( this )
```

<a id="sym-1962812"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator VkExternalFormatOHOS*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62038 · function

```
VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator VkExternalFormatOHOS*()
```

Границы Ctags · строки 62038–62041

```
62040 Возвращает reinterpret_cast<VkExternalFormatOHOS *>( this )
```

<a id="sym-1962813"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62044 · function

```
std::tuple<StructureType const &,void * const &,uint64_t const &> VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, externalFormat . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62044–62047

```
62046 Возвращает std::tie( sType, pNext, externalFormat )
```

<a id="sym-1962814"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62051 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator <=>(ExternalFormatOHOS const &) const
```

Явное объявление · строки 62051–62051

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962815"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62053 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator ==(ExternalFormatOHOS const & rhs) const
```

AST · строки 62053–62060

```
62055 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
62056   Возвращает this->reflect() == rhs.reflect()
62057   Ветка препроцессора — # else
62058     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( externalFormat == rhs.externalFormat )
```

<a id="sym-1962816"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62062 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalFormatOHOS::operator !=(ExternalFormatOHOS const & rhs) const
```

AST · строки 62062–62065

```
62064 Возвращает !operator==( rhs )
```

<a id="sym-1962817"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::ExternalFormatQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62099 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalFormatQNX::ExternalFormatQNX(uint64_t externalFormat_={},void * pNext_=nullptr)
```

Границы Ctags · строки 62099–62103

```
62102 Пустое тело функции.
```

<a id="sym-1962818"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::ExternalFormatQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62105 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalFormatQNX::ExternalFormatQNX(ExternalFormatQNX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962819"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::ExternalFormatQNX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62107 · function

```
VULKAN_HPP_NAMESPACE::ExternalFormatQNX::ExternalFormatQNX(VkExternalFormatQNX const & rhs)
```

AST · строки 62107–62107

```
62107 Инициализирует — : ExternalFormatQNX( *reinterpret_cast<ExternalFormatQNX const *>( &rhs ) )
62107 Пустое тело функции.
```

<a id="sym-1962820"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62109 · prototype

```
ExternalFormatQNX & VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator =(ExternalFormatQNX const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962821"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62112 · function

```
ExternalFormatQNX & VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator =(VkExternalFormatQNX const & rhs)
```

Границы Ctags · строки 62112–62116

```
62114 Записывает в *this значение *reinterpret_cast<ExternalFormatQNX const *>( &rhs )
62115 Возвращает *this
```

<a id="sym-1962822"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62119 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalFormatQNX & VULKAN_HPP_NAMESPACE::ExternalFormatQNX::setPNext(void * pNext_)
```

Границы Ctags · строки 62119–62123

```
62121 Записывает в pNext значение pNext_
62122 Возвращает *this
```

<a id="sym-1962823"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62125 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalFormatQNX && VULKAN_HPP_NAMESPACE::ExternalFormatQNX::setPNext(void * pNext_)
```

Границы Ctags · строки 62125–62129

```
62127 Записывает в pNext значение pNext_
62128 Возвращает std::move( *this )
```

<a id="sym-1962824"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::setExternalFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62131 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalFormatQNX & VULKAN_HPP_NAMESPACE::ExternalFormatQNX::setExternalFormat(uint64_t externalFormat_)
```

Границы Ctags · строки 62131–62135

```
62133 Записывает в externalFormat значение externalFormat_
62134 Возвращает *this
```

<a id="sym-1962825"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::setExternalFormat

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62137 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalFormatQNX && VULKAN_HPP_NAMESPACE::ExternalFormatQNX::setExternalFormat(uint64_t externalFormat_)
```

Границы Ctags · строки 62137–62141

```
62139 Записывает в externalFormat значение externalFormat_
62140 Возвращает std::move( *this )
```

<a id="sym-1962826"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator VkExternalFormatQNX const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62144 · function

```
VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator VkExternalFormatQNX const&() const
```

Границы Ctags · строки 62144–62147

```
62146 Возвращает *reinterpret_cast<const VkExternalFormatQNX *>( this )
```

<a id="sym-1962827"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator VkExternalFormatQNX&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62149 · function

```
VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator VkExternalFormatQNX&()
```

Границы Ctags · строки 62149–62152

```
62151 Возвращает *reinterpret_cast<VkExternalFormatQNX *>( this )
```

<a id="sym-1962828"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator VkExternalFormatQNX const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62154 · function

```
VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator VkExternalFormatQNX const*() const
```

Границы Ctags · строки 62154–62157

```
62156 Возвращает reinterpret_cast<const VkExternalFormatQNX *>( this )
```

<a id="sym-1962829"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator VkExternalFormatQNX*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62159 · function

```
VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator VkExternalFormatQNX*()
```

Границы Ctags · строки 62159–62162

```
62161 Возвращает reinterpret_cast<VkExternalFormatQNX *>( this )
```

<a id="sym-1962830"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62165 · function

```
std::tuple<StructureType const &,void * const &,uint64_t const &> VULKAN_HPP_NAMESPACE::ExternalFormatQNX::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, externalFormat . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62165–62168

```
62167 Возвращает std::tie( sType, pNext, externalFormat )
```

<a id="sym-1962831"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62172 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator <=>(ExternalFormatQNX const &) const
```

Явное объявление · строки 62172–62172

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962832"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62174 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator ==(ExternalFormatQNX const & rhs) const
```

AST · строки 62174–62181

```
62176 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
62177   Возвращает this->reflect() == rhs.reflect()
62178   Ветка препроцессора — # else
62179     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( externalFormat == rhs.externalFormat )
```

<a id="sym-1962833"></a>

## VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62183 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalFormatQNX::operator !=(ExternalFormatQNX const & rhs) const
```

AST · строки 62183–62186

```
62185 Возвращает !operator==( rhs )
```

<a id="sym-1962834"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::ExternalImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62220 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::ExternalImageFormatProperties(ExternalMemoryProperties externalMemoryProperties_={},void * pNext_=nullptr)
```

Границы Ctags · строки 62220–62224

```
62223 Пустое тело функции.
```

<a id="sym-1962835"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::ExternalImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62226 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::ExternalImageFormatProperties(ExternalImageFormatProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962836"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::ExternalImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62228 · function

```
VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::ExternalImageFormatProperties(VkExternalImageFormatProperties const & rhs)
```

AST · строки 62228–62231

```
62229 Инициализирует — : ExternalImageFormatProperties( *reinterpret_cast<ExternalImageFormatProperties const *>( &rhs ) )
62230 Пустое тело функции.
```

<a id="sym-1962837"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62233 · prototype

```
ExternalImageFormatProperties & VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator =(ExternalImageFormatProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962838"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62236 · function

```
ExternalImageFormatProperties & VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator =(VkExternalImageFormatProperties const & rhs)
```

Границы Ctags · строки 62236–62240

```
62238 Записывает в *this значение *reinterpret_cast<ExternalImageFormatProperties const *>( &rhs )
62239 Возвращает *this
```

<a id="sym-1962839"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator VkExternalImageFormatProperties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62242 · function

```
VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator VkExternalImageFormatProperties const&() const
```

Границы Ctags · строки 62242–62245

```
62244 Возвращает *reinterpret_cast<const VkExternalImageFormatProperties *>( this )
```

<a id="sym-1962840"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator VkExternalImageFormatProperties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62247 · function

```
VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator VkExternalImageFormatProperties&()
```

Границы Ctags · строки 62247–62250

```
62249 Возвращает *reinterpret_cast<VkExternalImageFormatProperties *>( this )
```

<a id="sym-1962841"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator VkExternalImageFormatProperties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62252 · function

```
VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator VkExternalImageFormatProperties const*() const
```

Границы Ctags · строки 62252–62255

```
62254 Возвращает reinterpret_cast<const VkExternalImageFormatProperties *>( this )
```

<a id="sym-1962842"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator VkExternalImageFormatProperties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62257 · function

```
VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator VkExternalImageFormatProperties*()
```

Границы Ctags · строки 62257–62260

```
62259 Возвращает reinterpret_cast<VkExternalImageFormatProperties *>( this )
```

<a id="sym-1962843"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62263 · function

```
std::tuple<StructureType const &,void * const &,ExternalMemoryProperties const &> VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, externalMemoryProperties . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62263–62266

```
62265 Возвращает std::tie( sType, pNext, externalMemoryProperties )
```

<a id="sym-1962844"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62270 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator <=>(ExternalImageFormatProperties const &) const
```

Явное объявление · строки 62270–62270

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962845"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62272 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator ==(ExternalImageFormatProperties const & rhs) const
```

AST · строки 62272–62279

```
62274 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
62275   Возвращает this->reflect() == rhs.reflect()
62276   Ветка препроцессора — # else
62277     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( externalMemoryProperties == rhs.externalMemoryProperties )
```

<a id="sym-1962846"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62281 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalImageFormatProperties::operator !=(ExternalImageFormatProperties const & rhs) const
```

AST · строки 62281–62284

```
62283 Возвращает !operator==( rhs )
```

<a id="sym-1962847"></a>

## VULKAN_HPP_NAMESPACE::ImageFormatProperties::ImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62315 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImageFormatProperties::ImageFormatProperties(Extent3D maxExtent_={},uint32_t maxMipLevels_={},uint32_t maxArrayLayers_={},SampleCountFlags sampleCounts_={},DeviceSize maxResourceSize_={} )
```

Границы Ctags · строки 62315–62326

```
62325 Пустое тело функции.
```

<a id="sym-1962848"></a>

## VULKAN_HPP_NAMESPACE::ImageFormatProperties::ImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62328 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ImageFormatProperties::ImageFormatProperties(ImageFormatProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962849"></a>

## VULKAN_HPP_NAMESPACE::ImageFormatProperties::ImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62330 · function

```
VULKAN_HPP_NAMESPACE::ImageFormatProperties::ImageFormatProperties(VkImageFormatProperties const & rhs)
```

AST · строки 62330–62333

```
62331 Инициализирует — : ImageFormatProperties( *reinterpret_cast<ImageFormatProperties const *>( &rhs ) )
62332 Пустое тело функции.
```

<a id="sym-1962850"></a>

## VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62335 · prototype

```
ImageFormatProperties & VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator =(ImageFormatProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962851"></a>

## VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62338 · function

```
ImageFormatProperties & VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator =(VkImageFormatProperties const & rhs)
```

Границы Ctags · строки 62338–62342

```
62340 Записывает в *this значение *reinterpret_cast<ImageFormatProperties const *>( &rhs )
62341 Возвращает *this
```

<a id="sym-1962852"></a>

## VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator VkImageFormatProperties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62344 · function

```
VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator VkImageFormatProperties const&() const
```

Границы Ctags · строки 62344–62347

```
62346 Возвращает *reinterpret_cast<const VkImageFormatProperties *>( this )
```

<a id="sym-1962853"></a>

## VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator VkImageFormatProperties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62349 · function

```
VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator VkImageFormatProperties&()
```

Границы Ctags · строки 62349–62352

```
62351 Возвращает *reinterpret_cast<VkImageFormatProperties *>( this )
```

<a id="sym-1962854"></a>

## VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator VkImageFormatProperties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62354 · function

```
VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator VkImageFormatProperties const*() const
```

Границы Ctags · строки 62354–62357

```
62356 Возвращает reinterpret_cast<const VkImageFormatProperties *>( this )
```

<a id="sym-1962855"></a>

## VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator VkImageFormatProperties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62359 · function

```
VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator VkImageFormatProperties*()
```

Границы Ctags · строки 62359–62362

```
62361 Возвращает reinterpret_cast<VkImageFormatProperties *>( this )
```

<a id="sym-1962856"></a>

## VULKAN_HPP_NAMESPACE::ImageFormatProperties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62365 · function

```
std::tuple<Extent3D const &,uint32_t const &,uint32_t const &,SampleCountFlags const &,DeviceSize const &> VULKAN_HPP_NAMESPACE::ImageFormatProperties::reflect() const
```

Возвращает результат std::tie с аргументами  maxExtent, maxMipLevels, maxArrayLayers, sampleCounts, maxResourceSize . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62365–62368

```
62367 Возвращает std::tie( maxExtent, maxMipLevels, maxArrayLayers, sampleCounts, maxResourceSize )
```

<a id="sym-1962857"></a>

## VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62372 · prototype

```
auto VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator <=>(ImageFormatProperties const &) const
```

Явное объявление · строки 62372–62372

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962858"></a>

## VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62374 · function

```
bool VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator ==(ImageFormatProperties const & rhs) const
```

AST · строки 62374–62382

```
62376 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
62377   Возвращает this->reflect() == rhs.reflect()
62378   Ветка препроцессора — # else
62379     Возвращает ( maxExtent == rhs.maxExtent ) && ( maxMipLevels == rhs.maxMipLevels ) && ( maxArrayLayers == rhs.maxArrayLayers ) && ( sampleCounts == rhs.sampleCounts ) && ( maxResourceSize == rhs.maxResourceSize )
```

<a id="sym-1962859"></a>

## VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62384 · function

```
bool VULKAN_HPP_NAMESPACE::ImageFormatProperties::operator !=(ImageFormatProperties const & rhs) const
```

AST · строки 62384–62387

```
62386 Возвращает !operator==( rhs )
```

<a id="sym-1962860"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::ExternalImageFormatPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62413 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::ExternalImageFormatPropertiesNV(ImageFormatProperties imageFormatProperties_={},ExternalMemoryFeatureFlagsNV externalMemoryFeatures_={},ExternalMemoryHandleTypeFlagsNV exportFromImportedHandleTypes_={},ExternalMemoryHandleTypeFlagsNV compatibleHandleTypes_={} )
```

Границы Ctags · строки 62413–62422

```
62421 Пустое тело функции.
```

<a id="sym-1962861"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::ExternalImageFormatPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62424 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::ExternalImageFormatPropertiesNV(ExternalImageFormatPropertiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962862"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::ExternalImageFormatPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62426 · function

```
VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::ExternalImageFormatPropertiesNV(VkExternalImageFormatPropertiesNV const & rhs)
```

AST · строки 62426–62429

```
62427 Инициализирует — : ExternalImageFormatPropertiesNV( *reinterpret_cast<ExternalImageFormatPropertiesNV const *>( &rhs ) )
62428 Пустое тело функции.
```

<a id="sym-1962863"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62431 · prototype

```
ExternalImageFormatPropertiesNV & VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator =(ExternalImageFormatPropertiesNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962864"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62434 · function

```
ExternalImageFormatPropertiesNV & VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator =(VkExternalImageFormatPropertiesNV const & rhs)
```

Границы Ctags · строки 62434–62438

```
62436 Записывает в *this значение *reinterpret_cast<ExternalImageFormatPropertiesNV const *>( &rhs )
62437 Возвращает *this
```

<a id="sym-1962865"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator VkExternalImageFormatPropertiesNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62440 · function

```
VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator VkExternalImageFormatPropertiesNV const&() const
```

Границы Ctags · строки 62440–62443

```
62442 Возвращает *reinterpret_cast<const VkExternalImageFormatPropertiesNV *>( this )
```

<a id="sym-1962866"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator VkExternalImageFormatPropertiesNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62445 · function

```
VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator VkExternalImageFormatPropertiesNV&()
```

Границы Ctags · строки 62445–62448

```
62447 Возвращает *reinterpret_cast<VkExternalImageFormatPropertiesNV *>( this )
```

<a id="sym-1962867"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator VkExternalImageFormatPropertiesNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62450 · function

```
VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator VkExternalImageFormatPropertiesNV const*() const
```

Границы Ctags · строки 62450–62453

```
62452 Возвращает reinterpret_cast<const VkExternalImageFormatPropertiesNV *>( this )
```

<a id="sym-1962868"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator VkExternalImageFormatPropertiesNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62455 · function

```
VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator VkExternalImageFormatPropertiesNV*()
```

Границы Ctags · строки 62455–62458

```
62457 Возвращает reinterpret_cast<VkExternalImageFormatPropertiesNV *>( this )
```

<a id="sym-1962869"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62465 · function

```
std::tuple<ImageFormatProperties const &,ExternalMemoryFeatureFlagsNV const &,ExternalMemoryHandleTypeFlagsNV const &,ExternalMemoryHandleTypeFlagsNV const &> VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::reflect() const
```

Возвращает результат std::tie с аргументами  imageFormatProperties, externalMemoryFeatures, exportFromImportedHandleTypes, compatibleHandleTypes . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62465–62468

```
62467 Возвращает std::tie( imageFormatProperties, externalMemoryFeatures, exportFromImportedHandleTypes, compatibleHandleTypes )
```

<a id="sym-1962870"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62472 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator <=>(ExternalImageFormatPropertiesNV const &) const
```

Явное объявление · строки 62472–62472

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962871"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62474 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator ==(ExternalImageFormatPropertiesNV const & rhs) const
```

AST · строки 62474–62482

```
62476 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
62477   Возвращает this->reflect() == rhs.reflect()
62478   Ветка препроцессора — # else
62479     Возвращает ( imageFormatProperties == rhs.imageFormatProperties ) && ( externalMemoryFeatures == rhs.externalMemoryFeatures ) && ( exportFromImportedHandleTypes == rhs.exportFromImportedHandleTypes ) && ( compatibleHandleTypes == rhs.compatibleHandleTypes )
```

<a id="sym-1962872"></a>

## VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62484 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalImageFormatPropertiesNV::operator !=(ExternalImageFormatPropertiesNV const & rhs) const
```

AST · строки 62484–62487

```
62486 Возвращает !operator==( rhs )
```

<a id="sym-1962873"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::ExternalMemoryAcquireUnmodifiedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62515 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::ExternalMemoryAcquireUnmodifiedEXT(Bool32 acquireUnmodifiedMemory_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 62515–62519

```
62518 Пустое тело функции.
```

<a id="sym-1962874"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::ExternalMemoryAcquireUnmodifiedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62521 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::ExternalMemoryAcquireUnmodifiedEXT(ExternalMemoryAcquireUnmodifiedEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962875"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::ExternalMemoryAcquireUnmodifiedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62523 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::ExternalMemoryAcquireUnmodifiedEXT(VkExternalMemoryAcquireUnmodifiedEXT const & rhs)
```

AST · строки 62523–62526

```
62524 Инициализирует — : ExternalMemoryAcquireUnmodifiedEXT( *reinterpret_cast<ExternalMemoryAcquireUnmodifiedEXT const *>( &rhs ) )
62525 Пустое тело функции.
```

<a id="sym-1962876"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62528 · prototype

```
ExternalMemoryAcquireUnmodifiedEXT & VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator =(ExternalMemoryAcquireUnmodifiedEXT const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962877"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62531 · function

```
ExternalMemoryAcquireUnmodifiedEXT & VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator =(VkExternalMemoryAcquireUnmodifiedEXT const & rhs)
```

Границы Ctags · строки 62531–62535

```
62533 Записывает в *this значение *reinterpret_cast<ExternalMemoryAcquireUnmodifiedEXT const *>( &rhs )
62534 Возвращает *this
```

<a id="sym-1962878"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62538 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryAcquireUnmodifiedEXT & VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 62538–62542

```
62540 Записывает в pNext значение pNext_
62541 Возвращает *this
```

<a id="sym-1962879"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62544 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryAcquireUnmodifiedEXT && VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::setPNext(const void * pNext_)
```

Границы Ctags · строки 62544–62548

```
62546 Записывает в pNext значение pNext_
62547 Возвращает std::move( *this )
```

<a id="sym-1962880"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::setAcquireUnmodifiedMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62550 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryAcquireUnmodifiedEXT & VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::setAcquireUnmodifiedMemory(Bool32 acquireUnmodifiedMemory_)
```

Границы Ctags · строки 62550–62554

```
62552 Записывает в acquireUnmodifiedMemory значение acquireUnmodifiedMemory_
62553 Возвращает *this
```

<a id="sym-1962881"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::setAcquireUnmodifiedMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62556 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryAcquireUnmodifiedEXT && VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::setAcquireUnmodifiedMemory(Bool32 acquireUnmodifiedMemory_)
```

Границы Ctags · строки 62556–62560

```
62558 Записывает в acquireUnmodifiedMemory значение acquireUnmodifiedMemory_
62559 Возвращает std::move( *this )
```

<a id="sym-1962882"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator VkExternalMemoryAcquireUnmodifiedEXT const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62563 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator VkExternalMemoryAcquireUnmodifiedEXT const&() const
```

Границы Ctags · строки 62563–62566

```
62565 Возвращает *reinterpret_cast<const VkExternalMemoryAcquireUnmodifiedEXT *>( this )
```

<a id="sym-1962883"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator VkExternalMemoryAcquireUnmodifiedEXT&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62568 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator VkExternalMemoryAcquireUnmodifiedEXT&()
```

Границы Ctags · строки 62568–62571

```
62570 Возвращает *reinterpret_cast<VkExternalMemoryAcquireUnmodifiedEXT *>( this )
```

<a id="sym-1962884"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator VkExternalMemoryAcquireUnmodifiedEXT const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62573 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator VkExternalMemoryAcquireUnmodifiedEXT const*() const
```

Границы Ctags · строки 62573–62576

```
62575 Возвращает reinterpret_cast<const VkExternalMemoryAcquireUnmodifiedEXT *>( this )
```

<a id="sym-1962885"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator VkExternalMemoryAcquireUnmodifiedEXT*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62578 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator VkExternalMemoryAcquireUnmodifiedEXT*()
```

Границы Ctags · строки 62578–62581

```
62580 Возвращает reinterpret_cast<VkExternalMemoryAcquireUnmodifiedEXT *>( this )
```

<a id="sym-1962886"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62584 · function

```
std::tuple<StructureType const &,const void * const &,Bool32 const &> VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, acquireUnmodifiedMemory . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62584–62587

```
62586 Возвращает std::tie( sType, pNext, acquireUnmodifiedMemory )
```

<a id="sym-1962887"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62591 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator <=>(ExternalMemoryAcquireUnmodifiedEXT const &) const
```

Явное объявление · строки 62591–62591

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962888"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62593 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator ==(ExternalMemoryAcquireUnmodifiedEXT const & rhs) const
```

AST · строки 62593–62600

```
62595 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
62596   Возвращает this->reflect() == rhs.reflect()
62597   Ветка препроцессора — # else
62598     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( acquireUnmodifiedMemory == rhs.acquireUnmodifiedMemory )
```

<a id="sym-1962889"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62602 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalMemoryAcquireUnmodifiedEXT::operator !=(ExternalMemoryAcquireUnmodifiedEXT const & rhs) const
```

AST · строки 62602–62605

```
62604 Возвращает !operator==( rhs )
```

<a id="sym-1962890"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::ExternalMemoryBufferCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62638 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::ExternalMemoryBufferCreateInfo(ExternalMemoryHandleTypeFlags handleTypes_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 62638–62642

```
62641 Пустое тело функции.
```

<a id="sym-1962891"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::ExternalMemoryBufferCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62644 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::ExternalMemoryBufferCreateInfo(ExternalMemoryBufferCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962892"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::ExternalMemoryBufferCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62646 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::ExternalMemoryBufferCreateInfo(VkExternalMemoryBufferCreateInfo const & rhs)
```

AST · строки 62646–62649

```
62647 Инициализирует — : ExternalMemoryBufferCreateInfo( *reinterpret_cast<ExternalMemoryBufferCreateInfo const *>( &rhs ) )
62648 Пустое тело функции.
```

<a id="sym-1962893"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62651 · prototype

```
ExternalMemoryBufferCreateInfo & VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator =(ExternalMemoryBufferCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962894"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62654 · function

```
ExternalMemoryBufferCreateInfo & VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator =(VkExternalMemoryBufferCreateInfo const & rhs)
```

Границы Ctags · строки 62654–62658

```
62656 Записывает в *this значение *reinterpret_cast<ExternalMemoryBufferCreateInfo const *>( &rhs )
62657 Возвращает *this
```

<a id="sym-1962895"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62661 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryBufferCreateInfo & VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 62661–62665

```
62663 Записывает в pNext значение pNext_
62664 Возвращает *this
```

<a id="sym-1962896"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62667 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryBufferCreateInfo && VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 62667–62671

```
62669 Записывает в pNext значение pNext_
62670 Возвращает std::move( *this )
```

<a id="sym-1962897"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::setHandleTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62673 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryBufferCreateInfo & VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::setHandleTypes(ExternalMemoryHandleTypeFlags handleTypes_)
```

Границы Ctags · строки 62673–62677

```
62675 Записывает в handleTypes значение handleTypes_
62676 Возвращает *this
```

<a id="sym-1962898"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::setHandleTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62679 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryBufferCreateInfo && VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::setHandleTypes(ExternalMemoryHandleTypeFlags handleTypes_)
```

Границы Ctags · строки 62679–62683

```
62681 Записывает в handleTypes значение handleTypes_
62682 Возвращает std::move( *this )
```

<a id="sym-1962899"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator VkExternalMemoryBufferCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62686 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator VkExternalMemoryBufferCreateInfo const&() const
```

Границы Ctags · строки 62686–62689

```
62688 Возвращает *reinterpret_cast<const VkExternalMemoryBufferCreateInfo *>( this )
```

<a id="sym-1962900"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator VkExternalMemoryBufferCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62691 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator VkExternalMemoryBufferCreateInfo&()
```

Границы Ctags · строки 62691–62694

```
62693 Возвращает *reinterpret_cast<VkExternalMemoryBufferCreateInfo *>( this )
```

<a id="sym-1962901"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator VkExternalMemoryBufferCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62696 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator VkExternalMemoryBufferCreateInfo const*() const
```

Границы Ctags · строки 62696–62699

```
62698 Возвращает reinterpret_cast<const VkExternalMemoryBufferCreateInfo *>( this )
```

<a id="sym-1962902"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator VkExternalMemoryBufferCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62701 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator VkExternalMemoryBufferCreateInfo*()
```

Границы Ctags · строки 62701–62704

```
62703 Возвращает reinterpret_cast<VkExternalMemoryBufferCreateInfo *>( this )
```

<a id="sym-1962903"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62707 · function

```
std::tuple<StructureType const &,const void * const &,ExternalMemoryHandleTypeFlags const &> VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, handleTypes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62707–62710

```
62709 Возвращает std::tie( sType, pNext, handleTypes )
```

<a id="sym-1962904"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62714 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator <=>(ExternalMemoryBufferCreateInfo const &) const
```

Явное объявление · строки 62714–62714

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962905"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62716 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator ==(ExternalMemoryBufferCreateInfo const & rhs) const
```

AST · строки 62716–62723

```
62718 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
62719   Возвращает this->reflect() == rhs.reflect()
62720   Ветка препроцессора — # else
62721     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( handleTypes == rhs.handleTypes )
```

<a id="sym-1962906"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62725 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalMemoryBufferCreateInfo::operator !=(ExternalMemoryBufferCreateInfo const & rhs) const
```

AST · строки 62725–62728

```
62727 Возвращает !operator==( rhs )
```

<a id="sym-1962907"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::ExternalMemoryImageCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62763 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::ExternalMemoryImageCreateInfo(ExternalMemoryHandleTypeFlags handleTypes_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 62763–62767

```
62766 Пустое тело функции.
```

<a id="sym-1962908"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::ExternalMemoryImageCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62769 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::ExternalMemoryImageCreateInfo(ExternalMemoryImageCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962909"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::ExternalMemoryImageCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62771 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::ExternalMemoryImageCreateInfo(VkExternalMemoryImageCreateInfo const & rhs)
```

AST · строки 62771–62774

```
62772 Инициализирует — : ExternalMemoryImageCreateInfo( *reinterpret_cast<ExternalMemoryImageCreateInfo const *>( &rhs ) )
62773 Пустое тело функции.
```

<a id="sym-1962910"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62776 · prototype

```
ExternalMemoryImageCreateInfo & VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator =(ExternalMemoryImageCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962911"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62779 · function

```
ExternalMemoryImageCreateInfo & VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator =(VkExternalMemoryImageCreateInfo const & rhs)
```

Границы Ctags · строки 62779–62783

```
62781 Записывает в *this значение *reinterpret_cast<ExternalMemoryImageCreateInfo const *>( &rhs )
62782 Возвращает *this
```

<a id="sym-1962912"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62786 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryImageCreateInfo & VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 62786–62790

```
62788 Записывает в pNext значение pNext_
62789 Возвращает *this
```

<a id="sym-1962913"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62792 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryImageCreateInfo && VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 62792–62796

```
62794 Записывает в pNext значение pNext_
62795 Возвращает std::move( *this )
```

<a id="sym-1962914"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::setHandleTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62798 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryImageCreateInfo & VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::setHandleTypes(ExternalMemoryHandleTypeFlags handleTypes_)
```

Границы Ctags · строки 62798–62802

```
62800 Записывает в handleTypes значение handleTypes_
62801 Возвращает *this
```

<a id="sym-1962915"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::setHandleTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62804 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryImageCreateInfo && VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::setHandleTypes(ExternalMemoryHandleTypeFlags handleTypes_)
```

Границы Ctags · строки 62804–62808

```
62806 Записывает в handleTypes значение handleTypes_
62807 Возвращает std::move( *this )
```

<a id="sym-1962916"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator VkExternalMemoryImageCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62811 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator VkExternalMemoryImageCreateInfo const&() const
```

Границы Ctags · строки 62811–62814

```
62813 Возвращает *reinterpret_cast<const VkExternalMemoryImageCreateInfo *>( this )
```

<a id="sym-1962917"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator VkExternalMemoryImageCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62816 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator VkExternalMemoryImageCreateInfo&()
```

Границы Ctags · строки 62816–62819

```
62818 Возвращает *reinterpret_cast<VkExternalMemoryImageCreateInfo *>( this )
```

<a id="sym-1962918"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator VkExternalMemoryImageCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62821 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator VkExternalMemoryImageCreateInfo const*() const
```

Границы Ctags · строки 62821–62824

```
62823 Возвращает reinterpret_cast<const VkExternalMemoryImageCreateInfo *>( this )
```

<a id="sym-1962919"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator VkExternalMemoryImageCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62826 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator VkExternalMemoryImageCreateInfo*()
```

Границы Ctags · строки 62826–62829

```
62828 Возвращает reinterpret_cast<VkExternalMemoryImageCreateInfo *>( this )
```

<a id="sym-1962920"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62832 · function

```
std::tuple<StructureType const &,const void * const &,ExternalMemoryHandleTypeFlags const &> VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, handleTypes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62832–62835

```
62834 Возвращает std::tie( sType, pNext, handleTypes )
```

<a id="sym-1962921"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62839 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator <=>(ExternalMemoryImageCreateInfo const &) const
```

Явное объявление · строки 62839–62839

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962922"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62841 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator ==(ExternalMemoryImageCreateInfo const & rhs) const
```

AST · строки 62841–62848

```
62843 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
62844   Возвращает this->reflect() == rhs.reflect()
62845   Ветка препроцессора — # else
62846     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( handleTypes == rhs.handleTypes )
```

<a id="sym-1962923"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62850 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfo::operator !=(ExternalMemoryImageCreateInfo const & rhs) const
```

AST · строки 62850–62853

```
62852 Возвращает !operator==( rhs )
```

<a id="sym-1962924"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::ExternalMemoryImageCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62888 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::ExternalMemoryImageCreateInfoNV(ExternalMemoryHandleTypeFlagsNV handleTypes_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 62888–62892

```
62891 Пустое тело функции.
```

<a id="sym-1962925"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::ExternalMemoryImageCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62894 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::ExternalMemoryImageCreateInfoNV(ExternalMemoryImageCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962926"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::ExternalMemoryImageCreateInfoNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62896 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::ExternalMemoryImageCreateInfoNV(VkExternalMemoryImageCreateInfoNV const & rhs)
```

AST · строки 62896–62899

```
62897 Инициализирует — : ExternalMemoryImageCreateInfoNV( *reinterpret_cast<ExternalMemoryImageCreateInfoNV const *>( &rhs ) )
62898 Пустое тело функции.
```

<a id="sym-1962927"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62901 · prototype

```
ExternalMemoryImageCreateInfoNV & VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator =(ExternalMemoryImageCreateInfoNV const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962928"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62904 · function

```
ExternalMemoryImageCreateInfoNV & VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator =(VkExternalMemoryImageCreateInfoNV const & rhs)
```

Границы Ctags · строки 62904–62908

```
62906 Записывает в *this значение *reinterpret_cast<ExternalMemoryImageCreateInfoNV const *>( &rhs )
62907 Возвращает *this
```

<a id="sym-1962929"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62911 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryImageCreateInfoNV & VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 62911–62915

```
62913 Записывает в pNext значение pNext_
62914 Возвращает *this
```

<a id="sym-1962930"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62917 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryImageCreateInfoNV && VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::setPNext(const void * pNext_)
```

Границы Ctags · строки 62917–62921

```
62919 Записывает в pNext значение pNext_
62920 Возвращает std::move( *this )
```

<a id="sym-1962931"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::setHandleTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62923 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryImageCreateInfoNV & VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::setHandleTypes(ExternalMemoryHandleTypeFlagsNV handleTypes_)
```

Границы Ctags · строки 62923–62927

```
62925 Записывает в handleTypes значение handleTypes_
62926 Возвращает *this
```

<a id="sym-1962932"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::setHandleTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62929 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryImageCreateInfoNV && VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::setHandleTypes(ExternalMemoryHandleTypeFlagsNV handleTypes_)
```

Границы Ctags · строки 62929–62933

```
62931 Записывает в handleTypes значение handleTypes_
62932 Возвращает std::move( *this )
```

<a id="sym-1962933"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator VkExternalMemoryImageCreateInfoNV const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62936 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator VkExternalMemoryImageCreateInfoNV const&() const
```

Границы Ctags · строки 62936–62939

```
62938 Возвращает *reinterpret_cast<const VkExternalMemoryImageCreateInfoNV *>( this )
```

<a id="sym-1962934"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator VkExternalMemoryImageCreateInfoNV&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62941 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator VkExternalMemoryImageCreateInfoNV&()
```

Границы Ctags · строки 62941–62944

```
62943 Возвращает *reinterpret_cast<VkExternalMemoryImageCreateInfoNV *>( this )
```

<a id="sym-1962935"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator VkExternalMemoryImageCreateInfoNV const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62946 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator VkExternalMemoryImageCreateInfoNV const*() const
```

Границы Ctags · строки 62946–62949

```
62948 Возвращает reinterpret_cast<const VkExternalMemoryImageCreateInfoNV *>( this )
```

<a id="sym-1962936"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator VkExternalMemoryImageCreateInfoNV*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62951 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator VkExternalMemoryImageCreateInfoNV*()
```

Границы Ctags · строки 62951–62954

```
62953 Возвращает reinterpret_cast<VkExternalMemoryImageCreateInfoNV *>( this )
```

<a id="sym-1962937"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62957 · function

```
std::tuple<StructureType const &,const void * const &,ExternalMemoryHandleTypeFlagsNV const &> VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, handleTypes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62957–62960

```
62959 Возвращает std::tie( sType, pNext, handleTypes )
```

<a id="sym-1962938"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62964 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator <=>(ExternalMemoryImageCreateInfoNV const &) const
```

Явное объявление · строки 62964–62964

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962939"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62966 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator ==(ExternalMemoryImageCreateInfoNV const & rhs) const
```

AST · строки 62966–62973

```
62968 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
62969   Возвращает this->reflect() == rhs.reflect()
62970   Ветка препроцессора — # else
62971     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( handleTypes == rhs.handleTypes )
```

<a id="sym-1962940"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 62975 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalMemoryImageCreateInfoNV::operator !=(ExternalMemoryImageCreateInfoNV const & rhs) const
```

AST · строки 62975–62978

```
62977 Возвращает !operator==( rhs )
```

<a id="sym-1962941"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::ExternalMemoryTensorCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63011 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::ExternalMemoryTensorCreateInfoARM(ExternalMemoryHandleTypeFlags handleTypes_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 63011–63015

```
63014 Пустое тело функции.
```

<a id="sym-1962942"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::ExternalMemoryTensorCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63017 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::ExternalMemoryTensorCreateInfoARM(ExternalMemoryTensorCreateInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962943"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::ExternalMemoryTensorCreateInfoARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63019 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::ExternalMemoryTensorCreateInfoARM(VkExternalMemoryTensorCreateInfoARM const & rhs)
```

AST · строки 63019–63022

```
63020 Инициализирует — : ExternalMemoryTensorCreateInfoARM( *reinterpret_cast<ExternalMemoryTensorCreateInfoARM const *>( &rhs ) )
63021 Пустое тело функции.
```

<a id="sym-1962944"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63024 · prototype

```
ExternalMemoryTensorCreateInfoARM & VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator =(ExternalMemoryTensorCreateInfoARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962945"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63027 · function

```
ExternalMemoryTensorCreateInfoARM & VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator =(VkExternalMemoryTensorCreateInfoARM const & rhs)
```

Границы Ctags · строки 63027–63031

```
63029 Записывает в *this значение *reinterpret_cast<ExternalMemoryTensorCreateInfoARM const *>( &rhs )
63030 Возвращает *this
```

<a id="sym-1962946"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63034 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryTensorCreateInfoARM & VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 63034–63038

```
63036 Записывает в pNext значение pNext_
63037 Возвращает *this
```

<a id="sym-1962947"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63040 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryTensorCreateInfoARM && VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 63040–63044

```
63042 Записывает в pNext значение pNext_
63043 Возвращает std::move( *this )
```

<a id="sym-1962948"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::setHandleTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63046 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryTensorCreateInfoARM & VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::setHandleTypes(ExternalMemoryHandleTypeFlags handleTypes_)
```

Границы Ctags · строки 63046–63050

```
63048 Записывает в handleTypes значение handleTypes_
63049 Возвращает *this
```

<a id="sym-1962949"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::setHandleTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63052 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalMemoryTensorCreateInfoARM && VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::setHandleTypes(ExternalMemoryHandleTypeFlags handleTypes_)
```

Границы Ctags · строки 63052–63056

```
63054 Записывает в handleTypes значение handleTypes_
63055 Возвращает std::move( *this )
```

<a id="sym-1962950"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator VkExternalMemoryTensorCreateInfoARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63059 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator VkExternalMemoryTensorCreateInfoARM const&() const
```

Границы Ctags · строки 63059–63062

```
63061 Возвращает *reinterpret_cast<const VkExternalMemoryTensorCreateInfoARM *>( this )
```

<a id="sym-1962951"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator VkExternalMemoryTensorCreateInfoARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63064 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator VkExternalMemoryTensorCreateInfoARM&()
```

Границы Ctags · строки 63064–63067

```
63066 Возвращает *reinterpret_cast<VkExternalMemoryTensorCreateInfoARM *>( this )
```

<a id="sym-1962952"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator VkExternalMemoryTensorCreateInfoARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63069 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator VkExternalMemoryTensorCreateInfoARM const*() const
```

Границы Ctags · строки 63069–63072

```
63071 Возвращает reinterpret_cast<const VkExternalMemoryTensorCreateInfoARM *>( this )
```

<a id="sym-1962953"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator VkExternalMemoryTensorCreateInfoARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63074 · function

```
VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator VkExternalMemoryTensorCreateInfoARM*()
```

Границы Ctags · строки 63074–63077

```
63076 Возвращает reinterpret_cast<VkExternalMemoryTensorCreateInfoARM *>( this )
```

<a id="sym-1962954"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63080 · function

```
std::tuple<StructureType const &,const void * const &,ExternalMemoryHandleTypeFlags const &> VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, handleTypes . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63080–63083

```
63082 Возвращает std::tie( sType, pNext, handleTypes )
```

<a id="sym-1962955"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63087 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator <=>(ExternalMemoryTensorCreateInfoARM const &) const
```

Явное объявление · строки 63087–63087

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962956"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63089 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator ==(ExternalMemoryTensorCreateInfoARM const & rhs) const
```

AST · строки 63089–63096

```
63091 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
63092   Возвращает this->reflect() == rhs.reflect()
63093   Ветка препроцессора — # else
63094     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( handleTypes == rhs.handleTypes )
```

<a id="sym-1962957"></a>

## VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63098 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalMemoryTensorCreateInfoARM::operator !=(ExternalMemoryTensorCreateInfoARM const & rhs) const
```

AST · строки 63098–63101

```
63100 Возвращает !operator==( rhs )
```

<a id="sym-1962958"></a>

## VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::ExternalSemaphoreProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63133 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::ExternalSemaphoreProperties(ExternalSemaphoreHandleTypeFlags exportFromImportedHandleTypes_={},ExternalSemaphoreHandleTypeFlags compatibleHandleTypes_={},ExternalSemaphoreFeatureFlags externalSemaphoreFeatures_={},void * pNext_=nullptr)
```

Границы Ctags · строки 63133–63142

```
63141 Пустое тело функции.
```

<a id="sym-1962959"></a>

## VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::ExternalSemaphoreProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63144 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::ExternalSemaphoreProperties(ExternalSemaphoreProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962960"></a>

## VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::ExternalSemaphoreProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63146 · function

```
VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::ExternalSemaphoreProperties(VkExternalSemaphoreProperties const & rhs)
```

AST · строки 63146–63149

```
63147 Инициализирует — : ExternalSemaphoreProperties( *reinterpret_cast<ExternalSemaphoreProperties const *>( &rhs ) )
63148 Пустое тело функции.
```

<a id="sym-1962961"></a>

## VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63151 · prototype

```
ExternalSemaphoreProperties & VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator =(ExternalSemaphoreProperties const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962962"></a>

## VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63154 · function

```
ExternalSemaphoreProperties & VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator =(VkExternalSemaphoreProperties const & rhs)
```

Границы Ctags · строки 63154–63158

```
63156 Записывает в *this значение *reinterpret_cast<ExternalSemaphoreProperties const *>( &rhs )
63157 Возвращает *this
```

<a id="sym-1962963"></a>

## VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator VkExternalSemaphoreProperties const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63160 · function

```
VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator VkExternalSemaphoreProperties const&() const
```

Границы Ctags · строки 63160–63163

```
63162 Возвращает *reinterpret_cast<const VkExternalSemaphoreProperties *>( this )
```

<a id="sym-1962964"></a>

## VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator VkExternalSemaphoreProperties&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63165 · function

```
VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator VkExternalSemaphoreProperties&()
```

Границы Ctags · строки 63165–63168

```
63167 Возвращает *reinterpret_cast<VkExternalSemaphoreProperties *>( this )
```

<a id="sym-1962965"></a>

## VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator VkExternalSemaphoreProperties const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63170 · function

```
VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator VkExternalSemaphoreProperties const*() const
```

Границы Ctags · строки 63170–63173

```
63172 Возвращает reinterpret_cast<const VkExternalSemaphoreProperties *>( this )
```

<a id="sym-1962966"></a>

## VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator VkExternalSemaphoreProperties*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63175 · function

```
VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator VkExternalSemaphoreProperties*()
```

Границы Ctags · строки 63175–63178

```
63177 Возвращает reinterpret_cast<VkExternalSemaphoreProperties *>( this )
```

<a id="sym-1962967"></a>

## VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63186 · function

```
std::tuple<StructureType const &,void * const &,ExternalSemaphoreHandleTypeFlags const &,ExternalSemaphoreHandleTypeFlags const &,ExternalSemaphoreFeatureFlags const &> VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, exportFromImportedHandleTypes, compatibleHandleTypes, externalSemaphoreFeatures . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63186–63189

```
63188 Возвращает std::tie( sType, pNext, exportFromImportedHandleTypes, compatibleHandleTypes, externalSemaphoreFeatures )
```

<a id="sym-1962968"></a>

## VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63193 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator <=>(ExternalSemaphoreProperties const &) const
```

Явное объявление · строки 63193–63193

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962969"></a>

## VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63195 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator ==(ExternalSemaphoreProperties const & rhs) const
```

AST · строки 63195–63203

```
63197 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
63198   Возвращает this->reflect() == rhs.reflect()
63199   Ветка препроцессора — # else
63200     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( exportFromImportedHandleTypes == rhs.exportFromImportedHandleTypes ) && ( compatibleHandleTypes == rhs.compatibleHandleTypes ) && ( externalSemaphoreFeatures == rhs.externalSemaphoreFeatures )
```

<a id="sym-1962970"></a>

## VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63205 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalSemaphoreProperties::operator !=(ExternalSemaphoreProperties const & rhs) const
```

AST · строки 63205–63208

```
63207 Возвращает !operator==( rhs )
```

<a id="sym-1962971"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::ExternalTensorPropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63244 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::ExternalTensorPropertiesARM(ExternalMemoryProperties externalMemoryProperties_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 63244–63249

```
63248 Пустое тело функции.
```

<a id="sym-1962972"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::ExternalTensorPropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63251 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::ExternalTensorPropertiesARM(ExternalTensorPropertiesARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962973"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::ExternalTensorPropertiesARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63253 · function

```
VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::ExternalTensorPropertiesARM(VkExternalTensorPropertiesARM const & rhs)
```

AST · строки 63253–63256

```
63254 Инициализирует — : ExternalTensorPropertiesARM( *reinterpret_cast<ExternalTensorPropertiesARM const *>( &rhs ) )
63255 Пустое тело функции.
```

<a id="sym-1962974"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63258 · prototype

```
ExternalTensorPropertiesARM & VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator =(ExternalTensorPropertiesARM const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962975"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63261 · function

```
ExternalTensorPropertiesARM & VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator =(VkExternalTensorPropertiesARM const & rhs)
```

Границы Ctags · строки 63261–63265

```
63263 Записывает в *this значение *reinterpret_cast<ExternalTensorPropertiesARM const *>( &rhs )
63264 Возвращает *this
```

<a id="sym-1962976"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63268 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalTensorPropertiesARM & VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 63268–63272

```
63270 Записывает в pNext значение pNext_
63271 Возвращает *this
```

<a id="sym-1962977"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63274 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalTensorPropertiesARM && VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::setPNext(const void * pNext_)
```

Границы Ctags · строки 63274–63278

```
63276 Записывает в pNext значение pNext_
63277 Возвращает std::move( *this )
```

<a id="sym-1962978"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::setExternalMemoryProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63280 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalTensorPropertiesARM & VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::setExternalMemoryProperties(ExternalMemoryProperties const & externalMemoryProperties_)
```

Границы Ctags · строки 63280–63285

```
63283 Записывает в externalMemoryProperties значение externalMemoryProperties_
63284 Возвращает *this
```

<a id="sym-1962979"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::setExternalMemoryProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63287 · function

```
VULKAN_HPP_CONSTEXPR_14 ExternalTensorPropertiesARM && VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::setExternalMemoryProperties(ExternalMemoryProperties const & externalMemoryProperties_)
```

Границы Ctags · строки 63287–63292

```
63290 Записывает в externalMemoryProperties значение externalMemoryProperties_
63291 Возвращает std::move( *this )
```

<a id="sym-1962980"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator VkExternalTensorPropertiesARM const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63295 · function

```
VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator VkExternalTensorPropertiesARM const&() const
```

Границы Ctags · строки 63295–63298

```
63297 Возвращает *reinterpret_cast<const VkExternalTensorPropertiesARM *>( this )
```

<a id="sym-1962981"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator VkExternalTensorPropertiesARM&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63300 · function

```
VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator VkExternalTensorPropertiesARM&()
```

Границы Ctags · строки 63300–63303

```
63302 Возвращает *reinterpret_cast<VkExternalTensorPropertiesARM *>( this )
```

<a id="sym-1962982"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator VkExternalTensorPropertiesARM const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63305 · function

```
VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator VkExternalTensorPropertiesARM const*() const
```

Границы Ctags · строки 63305–63308

```
63307 Возвращает reinterpret_cast<const VkExternalTensorPropertiesARM *>( this )
```

<a id="sym-1962983"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator VkExternalTensorPropertiesARM*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63310 · function

```
VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator VkExternalTensorPropertiesARM*()
```

Границы Ctags · строки 63310–63313

```
63312 Возвращает reinterpret_cast<VkExternalTensorPropertiesARM *>( this )
```

<a id="sym-1962984"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::reflect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63316 · function

```
std::tuple<StructureType const &,const void * const &,ExternalMemoryProperties const &> VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::reflect() const
```

Возвращает результат std::tie с аргументами  sType, pNext, externalMemoryProperties . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63316–63319

```
63318 Возвращает std::tie( sType, pNext, externalMemoryProperties )
```

<a id="sym-1962985"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63323 · prototype

```
auto VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator <=>(ExternalTensorPropertiesARM const &) const
```

Явное объявление · строки 63323–63323

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1962986"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63325 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator ==(ExternalTensorPropertiesARM const & rhs) const
```

AST · строки 63325–63332

```
63327 Ветка препроцессора — # if defined( VULKAN_HPP_USE_REFLECT )
63328   Возвращает this->reflect() == rhs.reflect()
63329   Ветка препроцессора — # else
63330     Возвращает ( sType == rhs.sType ) && ( pNext == rhs.pNext ) && ( externalMemoryProperties == rhs.externalMemoryProperties )
```

<a id="sym-1962987"></a>

## VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63334 · function

```
bool VULKAN_HPP_NAMESPACE::ExternalTensorPropertiesARM::operator !=(ExternalTensorPropertiesARM const & rhs) const
```

AST · строки 63334–63337

```
63336 Возвращает !operator==( rhs )
```

<a id="sym-1962988"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::FenceCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63369 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FenceCreateInfo::FenceCreateInfo(FenceCreateFlags flags_={},const void * pNext_=nullptr)
```

Границы Ctags · строки 63369–63373

```
63372 Пустое тело функции.
```

<a id="sym-1962989"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::FenceCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63375 · prototype

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::FenceCreateInfo::FenceCreateInfo(FenceCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962990"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::FenceCreateInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63377 · function

```
VULKAN_HPP_NAMESPACE::FenceCreateInfo::FenceCreateInfo(VkFenceCreateInfo const & rhs)
```

AST · строки 63377–63377

```
63377 Инициализирует — : FenceCreateInfo( *reinterpret_cast<FenceCreateInfo const *>( &rhs ) )
63377 Пустое тело функции.
```

<a id="sym-1962991"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63379 · prototype

```
FenceCreateInfo & VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator =(FenceCreateInfo const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1962992"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63382 · function

```
FenceCreateInfo & VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator =(VkFenceCreateInfo const & rhs)
```

Границы Ctags · строки 63382–63386

```
63384 Записывает в *this значение *reinterpret_cast<FenceCreateInfo const *>( &rhs )
63385 Возвращает *this
```

<a id="sym-1962993"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63389 · function

```
VULKAN_HPP_CONSTEXPR_14 FenceCreateInfo & VULKAN_HPP_NAMESPACE::FenceCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 63389–63393

```
63391 Записывает в pNext значение pNext_
63392 Возвращает *this
```

<a id="sym-1962994"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::setPNext

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63395 · function

```
VULKAN_HPP_CONSTEXPR_14 FenceCreateInfo && VULKAN_HPP_NAMESPACE::FenceCreateInfo::setPNext(const void * pNext_)
```

Границы Ctags · строки 63395–63399

```
63397 Записывает в pNext значение pNext_
63398 Возвращает std::move( *this )
```

<a id="sym-1962995"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63401 · function

```
VULKAN_HPP_CONSTEXPR_14 FenceCreateInfo & VULKAN_HPP_NAMESPACE::FenceCreateInfo::setFlags(FenceCreateFlags flags_)
```

Границы Ctags · строки 63401–63405

```
63403 Записывает в flags значение flags_
63404 Возвращает *this
```

<a id="sym-1962996"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::setFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63407 · function

```
VULKAN_HPP_CONSTEXPR_14 FenceCreateInfo && VULKAN_HPP_NAMESPACE::FenceCreateInfo::setFlags(FenceCreateFlags flags_)
```

Границы Ctags · строки 63407–63411

```
63409 Записывает в flags значение flags_
63410 Возвращает std::move( *this )
```

<a id="sym-1962997"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator VkFenceCreateInfo const&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63414 · function

```
VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator VkFenceCreateInfo const&() const
```

Границы Ctags · строки 63414–63417

```
63416 Возвращает *reinterpret_cast<const VkFenceCreateInfo *>( this )
```

<a id="sym-1962998"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator VkFenceCreateInfo&

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63419 · function

```
VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator VkFenceCreateInfo&()
```

Границы Ctags · строки 63419–63422

```
63421 Возвращает *reinterpret_cast<VkFenceCreateInfo *>( this )
```

<a id="sym-1962999"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator VkFenceCreateInfo const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63424 · function

```
VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator VkFenceCreateInfo const*() const
```

Границы Ctags · строки 63424–63427

```
63426 Возвращает reinterpret_cast<const VkFenceCreateInfo *>( this )
```

<a id="sym-1963000"></a>

## VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator VkFenceCreateInfo*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_structs.hpp, строка 63429 · function

```
VULKAN_HPP_NAMESPACE::FenceCreateInfo::operator VkFenceCreateInfo*()
```

Границы Ctags · строки 63429–63432

```
63431 Возвращает reinterpret_cast<VkFenceCreateInfo *>( this )
```

